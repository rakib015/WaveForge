use super::biquad::{Biquad, BiquadKind};
use super::compressor::Compressor;
use super::deesser::DeEsser;
use super::denoise::AiDenoiser;
use super::gate::NoiseGate;
use super::limiter::LookaheadLimiter;
use super::loudness::LufsMeter;
use super::params::{
    db_to_lin, lin_to_db, DspParams, EqFilterType, TestRecorderMode, TestRecorderState,
    BLOCK_SIZE, SAMPLE_RATE,
};
use super::reverb::{EchoDelay, ReverbFx};
use super::spectrum::SpectrumAnalyzer;
use super::voice_focus::VoiceFocusPro;
use super::voice_fx::VoiceFxProcessor;

pub const MAX_RECORD_SECONDS: f32 = 10.0;
pub const MAX_RECORD_SAMPLES: usize = (MAX_RECORD_SECONDS * SAMPLE_RATE) as usize;

pub struct BlockTelemetry {
    pub input_rms_db: f32,
    pub input_peak_db: f32,
    pub output_rms_db: f32,
    pub output_peak_db: f32,
    pub vad_probability: f32,
    pub dereverb_gr_db: f32,
    pub auto_level_gain_db: f32,
    pub gate_open: bool,
    pub gate_gr_db: f32,
    pub deesser_gr_db: f32,
    pub comp_gr_db: f32,
    pub limiter_gr_db: f32,
    pub momentary_lufs: f32,
    pub short_term_lufs: f32,
    pub integrated_lufs: f32,
    pub clip_prevented: bool,
    pub raw_block: [f32; BLOCK_SIZE],
    pub recorder: TestRecorderState,
}

/// 10-second dual-track (raw + processed) in-memory A/B mic test recorder.
pub struct TestRecorder {
    raw: Vec<f32>,
    processed: Vec<f32>,
    write_pos: usize,
    read_pos: usize,
    mode: TestRecorderMode,
}

impl Default for TestRecorder {
    fn default() -> Self {
        Self::new()
    }
}

impl TestRecorder {
    pub fn new() -> Self {
        Self {
            raw: Vec::with_capacity(MAX_RECORD_SAMPLES),
            processed: Vec::with_capacity(MAX_RECORD_SAMPLES),
            write_pos: 0,
            read_pos: 0,
            mode: TestRecorderMode::Idle,
        }
    }

    pub fn start_recording(&mut self) {
        self.raw.clear();
        self.processed.clear();
        self.write_pos = 0;
        self.read_pos = 0;
        self.mode = TestRecorderMode::Recording;
    }

    pub fn stop(&mut self) {
        self.mode = TestRecorderMode::Idle;
        self.read_pos = 0;
    }

    pub fn play(&mut self, processed: bool) {
        if self.raw.is_empty() {
            self.mode = TestRecorderMode::Idle;
            return;
        }
        let target = if processed {
            TestRecorderMode::PlayingProcessed
        } else {
            TestRecorderMode::PlayingRaw
        };
        if self.mode == TestRecorderMode::Idle {
            self.read_pos = 0;
        }
        self.mode = target;
    }

    pub fn record_block(&mut self, raw_block: &[f32; BLOCK_SIZE], proc_block: &[f32; BLOCK_SIZE]) {
        if self.mode != TestRecorderMode::Recording {
            return;
        }
        let remaining = MAX_RECORD_SAMPLES.saturating_sub(self.write_pos);
        let to_copy = remaining.min(BLOCK_SIZE);
        self.raw.extend_from_slice(&raw_block[..to_copy]);
        self.processed.extend_from_slice(&proc_block[..to_copy]);
        self.write_pos += to_copy;

        if self.write_pos >= MAX_RECORD_SAMPLES {
            self.mode = TestRecorderMode::Idle;
            self.read_pos = 0;
        }
    }

    pub fn fill_playback(&mut self, out: &mut [f32; BLOCK_SIZE]) -> bool {
        let track = match self.mode {
            TestRecorderMode::PlayingProcessed => &self.processed,
            TestRecorderMode::PlayingRaw => &self.raw,
            _ => return false,
        };
        if track.is_empty() {
            self.mode = TestRecorderMode::Idle;
            return false;
        }

        for sample in out.iter_mut() {
            *sample = track[self.read_pos];
            self.read_pos += 1;
            if self.read_pos >= track.len() {
                self.read_pos = 0;
            }
        }
        true
    }

    pub fn state(&self) -> TestRecorderState {
        TestRecorderState {
            mode: self.mode,
            recorded_seconds: self.write_pos as f32 / SAMPLE_RATE,
            playback_seconds: self.read_pos as f32 / SAMPLE_RATE,
            max_seconds: MAX_RECORD_SECONDS,
            has_recording: !self.raw.is_empty(),
        }
    }
}

pub struct DspChain {
    hpf1: Biquad,
    hpf2: Biquad,
    denoiser: AiDenoiser,
    voice_focus: VoiceFocusPro,
    gate: NoiseGate,
    eq_bands: [Biquad; 5],
    deesser: DeEsser,
    compressor: Compressor,
    voice_fx: VoiceFxProcessor,
    reverb: ReverbFx,
    delay: EchoDelay,
    limiter: LookaheadLimiter,
    lufs: LufsMeter,
    pre_spectrum: SpectrumAnalyzer,
    post_spectrum: SpectrumAnalyzer,
    pub recorder: TestRecorder,

    // Click-free smoothing states
    bypass_mix: f32, // 0.0 = processed, 1.0 = dry bypass
    mute_gain: f32,  // 1.0 = unmuted, 0.0 = muted
    raw_copy: [f32; BLOCK_SIZE],
}

impl DspChain {
    pub fn new() -> Self {
        Self {
            hpf1: Biquad::default(),
            hpf2: Biquad::default(),
            denoiser: AiDenoiser::new(),
            voice_focus: VoiceFocusPro::new(),
            gate: NoiseGate::new(),
            eq_bands: Default::default(),
            deesser: DeEsser::new(),
            compressor: Compressor::new(),
            voice_fx: VoiceFxProcessor::new(),
            reverb: ReverbFx::new(),
            delay: EchoDelay::new(),
            limiter: LookaheadLimiter::new(),
            lufs: LufsMeter::new(),
            pre_spectrum: SpectrumAnalyzer::new(),
            post_spectrum: SpectrumAnalyzer::new(),
            recorder: TestRecorder::new(),
            bypass_mix: 0.0,
            mute_gain: 1.0,
            raw_copy: [0.0; BLOCK_SIZE],
        }
    }

    pub fn process_block(
        &mut self,
        samples: &mut [f32; BLOCK_SIZE],
        params: &DspParams,
    ) -> BlockTelemetry {
        let mut in_sum_sq = 0.0_f32;
        let mut in_peak = 0.0_f32;
        for i in 0..BLOCK_SIZE {
            let s = if samples[i].is_finite() { samples[i] } else { 0.0 };
            samples[i] = s;
            self.raw_copy[i] = s;
            let a = s.abs();
            in_sum_sq += s * s;
            if a > in_peak {
                in_peak = a;
            }
        }
        let input_rms_db = lin_to_db((in_sum_sq / BLOCK_SIZE as f32).sqrt());
        let input_peak_db = lin_to_db(in_peak);

        self.pre_spectrum.push_samples(&self.raw_copy);

        // 1. Input Gain & Polarity Invert
        let in_gain_lin =
            db_to_lin(params.input_gain_db) * if params.polarity_invert { -1.0 } else { 1.0 };
        for s in samples.iter_mut() {
            *s *= in_gain_lin;
        }

        // 2. High-Pass Filter (12 or 24 dB/oct Butterworth cascade)
        let sr = SAMPLE_RATE as f64;
        if params.hpf.enabled {
            self.hpf1
                .update_if_changed(BiquadKind::HighPass, sr, params.hpf.freq_hz, 0.7071, 0.0);
            if params.hpf.slope_db >= 24 {
                self.hpf2.update_if_changed(
                    BiquadKind::HighPass,
                    sr,
                    params.hpf.freq_hz,
                    0.7071,
                    0.0,
                );
                for s in samples.iter_mut() {
                    *s = self.hpf2.process(self.hpf1.process(*s));
                }
            } else {
                for s in samples.iter_mut() {
                    *s = self.hpf1.process(*s);
                }
            }
        }

        // 3. AI Noise Suppression (RNNoise)
        let vad_probability = self.denoiser.process_block(samples, &params.denoise);

        // 4. Voice Focus Pro (De-Reverb + Clarity/Warmth + VAD Auto-Leveler)
        let (dereverb_gr_db, auto_level_gain_db) =
            self.voice_focus
                .process_block(samples, &params.voice_focus, vad_probability);

        // 5. Noise Gate / Expander
        let (gate_open, gate_gr_db) = self.gate.process_block(samples, &params.gate);

        // 6. 5-Band Parametric EQ
        if params.eq_enabled {
            for (idx, band_params) in params.eq_bands.iter().enumerate() {
                if band_params.enabled && band_params.gain_db.abs() > 0.01 {
                    let kind = match band_params.filter_type {
                        EqFilterType::LowShelf => BiquadKind::LowShelf,
                        EqFilterType::Bell => BiquadKind::Bell,
                        EqFilterType::HighShelf => BiquadKind::HighShelf,
                    };
                    self.eq_bands[idx].update_if_changed(
                        kind,
                        sr,
                        band_params.freq_hz,
                        band_params.q,
                        band_params.gain_db,
                    );
                    for s in samples.iter_mut() {
                        *s = self.eq_bands[idx].process(*s);
                    }
                }
            }
        }

        // 7. Split-Band De-Esser
        let deesser_gr_db = self.deesser.process_block(samples, &params.deesser);

        // 8. Broadcast Compressor
        let comp_gr_db = self.compressor.process_block(samples, &params.compressor);

        // 9. Voice FX & Modulator (DemonicFX, Pitch Shifter, Radio, Robot, 8-Bit, Alien)
        self.voice_fx.process_block(samples, &params.voice_fx);

        // 10. ReverbFX & Echo Delay
        self.reverb.process_block(samples, &params.reverb);
        self.delay.process_block(samples, &params.delay);

        // 11. Output Makeup Gain
        let out_gain_lin = db_to_lin(params.output_gain_db);
        for s in samples.iter_mut() {
            *s *= out_gain_lin;
        }

        // 12. True-Peak Lookahead Anti-Clip Limiter ("ClipGuard")
        let (limiter_gr_db, clip_prevented) = self.limiter.process_block(samples, &params.limiter);

        // Record A/B tracks BEFORE global bypass/mute so test clip always captures real processed vs raw
        self.recorder.record_block(&self.raw_copy, samples);

        // 13. Click-free ~5ms ramped Bypass & Mute
        let target_bypass = if params.bypass { 1.0 } else { 0.0 };
        let target_mute = if params.mute { 0.0 } else { 1.0 };
        let ramp_step = 1.0 / (0.005 * SAMPLE_RATE);

        let mut out_sum_sq = 0.0_f32;
        let mut out_peak = 0.0_f32;
        for i in 0..BLOCK_SIZE {
            if (self.bypass_mix - target_bypass).abs() > ramp_step {
                self.bypass_mix += if target_bypass > self.bypass_mix {
                    ramp_step
                } else {
                    -ramp_step
                };
            } else {
                self.bypass_mix = target_bypass;
            }
            if (self.mute_gain - target_mute).abs() > ramp_step {
                self.mute_gain += if target_mute > self.mute_gain {
                    ramp_step
                } else {
                    -ramp_step
                };
            } else {
                self.mute_gain = target_mute;
            }

            let proc_s = if samples[i].is_finite() { samples[i] } else { 0.0 };
            let mixed = proc_s * (1.0 - self.bypass_mix) + self.raw_copy[i] * self.bypass_mix;
            let final_s = (mixed * self.mute_gain).clamp(-1.0, 1.0);
            samples[i] = final_s;

            let a = final_s.abs();
            out_sum_sq += final_s * final_s;
            if a > out_peak {
                out_peak = a;
            }
        }

        let output_rms_db = lin_to_db((out_sum_sq / BLOCK_SIZE as f32).sqrt());
        let output_peak_db = lin_to_db(out_peak);
        let (momentary_lufs, short_term_lufs, integrated_lufs) = self.lufs.process_block(samples);
        self.post_spectrum.push_samples(samples);

        BlockTelemetry {
            input_rms_db,
            input_peak_db,
            output_rms_db,
            output_peak_db,
            vad_probability,
            dereverb_gr_db,
            auto_level_gain_db,
            gate_open,
            gate_gr_db,
            deesser_gr_db,
            comp_gr_db,
            limiter_gr_db,
            momentary_lufs,
            short_term_lufs,
            integrated_lufs,
            clip_prevented,
            raw_block: self.raw_copy,
            recorder: self.recorder.state(),
        }
    }

    pub fn reset_lufs(&mut self) {
        self.lufs.reset();
    }

    pub fn compute_spectra(&mut self) -> (Vec<f32>, Vec<f32>) {
        (self.pre_spectrum.compute(), self.post_spectrum.compute())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::biquad::{BiquadCoeffs, BiquadKind};
    use crate::dsp::params::{
        factory_presets, DelayParams, ReverbParams, SoundboardConfig, VoiceFocusParams,
        VoiceFxParams,
    };
    use crate::dsp::soundboard::{decode_wav_to_48k_mono, encode_48k_mono_wav, SoundboardEngine};
    use std::f32::consts::PI;
    use std::time::Instant;

    fn sine_block(freq_hz: f32, amp: f32, phase: &mut f32) -> [f32; BLOCK_SIZE] {
        let mut out = [0.0; BLOCK_SIZE];
        let step = 2.0 * PI * freq_hz / SAMPLE_RATE;
        for s in out.iter_mut() {
            *s = phase.sin() * amp;
            *phase += step;
        }
        out
    }

    #[test]
    fn biquad_bell_and_hpf_accuracy() {
        let sr = SAMPLE_RATE as f64;
        let bell = BiquadCoeffs::design(BiquadKind::Bell, sr, 1000.0, 1.5, 6.0);
        let mag_1k = bell.magnitude_db(1000.0, sr);
        assert!((mag_1k - 6.0).abs() < 0.05, "expected +6dB at 1kHz, got {mag_1k}");

        let mag_low = bell.magnitude_db(60.0, sr);
        assert!(mag_low.abs() < 0.2, "expected ~0dB far below bell, got {mag_low}");

        let hpf = BiquadCoeffs::design(BiquadKind::HighPass, sr, 100.0, 0.7071, 0.0);
        let mag_100 = hpf.magnitude_db(100.0, sr);
        assert!((mag_100 + 3.01).abs() < 0.1, "expected -3dB at cutoff, got {mag_100}");
        let mag_25 = hpf.magnitude_db(25.0, sr);
        assert!(mag_25 < -22.0, "expected strong attenuation at 25Hz, got {mag_25}");
    }

    #[test]
    fn rnnoise_scaling_and_non_silence() {
        let mut denoiser = AiDenoiser::new();
        let params = crate::dsp::params::DenoiseParams {
            enabled: true,
            strength: 1.0,
        };
        let mut phase = 0.0;
        let mut energy = 0.0_f32;
        for _ in 0..10 {
            let mut block = sine_block(440.0, 0.2, &mut phase);
            let vad = denoiser.process_block(&mut block, &params);
            assert!((0.0..=1.0).contains(&vad));
            for s in block {
                assert!(s.is_finite());
                energy += s * s;
            }
        }
        assert!(energy > 0.01, "RNNoise should not collapse audio to silence");
    }

    #[test]
    fn noise_gate_opens_and_closes_with_floor() {
        let mut gate = NoiseGate::new();
        let params = crate::dsp::params::GateParams {
            enabled: true,
            threshold_db: -30.0,
            hysteresis_db: 4.0,
            range_db: -40.0,
            attack_ms: 2.0,
            hold_ms: 10.0,
            release_ms: 20.0,
        };
        let mut quiet = [0.001_f32; BLOCK_SIZE];
        let (open_q, gr_q) = gate.process_block(&mut quiet, &params);
        assert!(!open_q);
        for _ in 0..20 {
            let mut q = [0.001_f32; BLOCK_SIZE];
            gate.process_block(&mut q, &params);
        }
        let mut q_final = [0.001_f32; BLOCK_SIZE];
        let (_, gr_final) = gate.process_block(&mut q_final, &params);
        assert!(gr_final < -20.0 && gr_q <= 0.0, "expected strong gate floor, got {gr_final}");

        let mut loud_open = false;
        for _ in 0..10 {
            let mut loud = [0.3_f32; BLOCK_SIZE];
            let (open, _) = gate.process_block(&mut loud, &params);
            loud_open = open;
        }
        assert!(loud_open, "gate should open on loud signal");
    }

    #[test]
    fn deesser_attenuates_sibilance() {
        let mut deesser = DeEsser::new();
        let params = crate::dsp::params::DeEsserParams {
            enabled: true,
            freq_hz: 6800.0,
            threshold_db: -30.0,
            max_reduction_db: 12.0,
            listen_sibilance: false,
        };
        let mut phase = 0.0;
        let mut min_gr = 0.0_f32;
        for _ in 0..15 {
            let mut sib = sine_block(6800.0, 0.25, &mut phase);
            let gr = deesser.process_block(&mut sib, &params);
            if gr < min_gr {
                min_gr = gr;
            }
        }
        assert!(min_gr < -3.0, "expected de-esser attenuation on 6.8kHz, got {min_gr}");
    }

    #[test]
    fn compressor_reduces_gain_above_threshold() {
        let mut comp = Compressor::new();
        let params = crate::dsp::params::CompressorParams {
            enabled: true,
            threshold_db: -20.0,
            ratio: 4.0,
            knee_db: 4.0,
            attack_ms: 2.0,
            release_ms: 50.0,
            makeup_db: 0.0,
            auto_makeup: false,
        };
        let mut gr = 0.0_f32;
        for _ in 0..10 {
            let mut loud = [0.5_f32; BLOCK_SIZE];
            gr = comp.process_block(&mut loud, &params);
        }
        assert!(gr < -6.0, "expected compressor GR < -6 dB, got {gr}");
    }

    #[test]
    fn limiter_enforces_strict_ceiling() {
        let mut limiter = LookaheadLimiter::new();
        let ceiling_db = -1.5;
        let ceiling_lin = db_to_lin(ceiling_db);
        let params = crate::dsp::params::LimiterParams {
            enabled: true,
            ceiling_db,
            release_ms: 50.0,
        };
        let mut prevented = false;
        for _ in 0..5 {
            let mut hot = [2.5_f32; BLOCK_SIZE];
            let (_, clip) = limiter.process_block(&mut hot, &params);
            prevented |= clip;
            for s in hot {
                assert!(
                    s.abs() <= ceiling_lin + 1.0e-5,
                    "limiter leaked sample {s} > ceiling {ceiling_lin}"
                );
            }
        }
        assert!(prevented, "limiter should flag clip prevention on hot input");
    }

    #[test]
    fn voice_focus_dereverb_and_agc() {
        let mut vf = VoiceFocusPro::new();
        let params = VoiceFocusParams {
            enabled: true,
            dereverb_amount: 0.8,
            clarity: 0.4,
            warmth: 0.3,
            auto_level_enabled: true,
            auto_level_target_db: -16.0,
        };
        let mut phase = 0.0;
        // Loud speech burst to charge slow envelope
        for _ in 0..15 {
            let mut loud = sine_block(320.0, 0.25, &mut phase);
            let (_, _) = vf.process_block(&mut loud, &params, 0.9);
        }
        // Drop to quiet diffuse tail for 80ms -> de-reverb should smoothly attenuate
        let mut gr_db = 0.0_f32;
        for _ in 0..8 {
            let mut tail = sine_block(320.0, 0.015, &mut phase);
            let (g, _) = vf.process_block(&mut tail, &params, 0.1);
            gr_db = g;
        }
        assert!(gr_db < -1.0, "expected de-reverb tail attenuation, got {gr_db}");

        // Quiet speech with high VAD should raise AGC gain
        let mut last_agc = 0.0;
        for _ in 0..25 {
            let mut soft = sine_block(300.0, 0.03, &mut phase);
            let (_, agc) = vf.process_block(&mut soft, &params, 0.95);
            last_agc = agc;
        }
        assert!(last_agc > 0.5, "expected AGC boost on quiet speech, got {last_agc}");
    }

    #[test]
    fn voice_fx_demonic_and_radio_stable() {
        let mut fx = VoiceFxProcessor::new();
        let demonic = VoiceFxParams {
            enabled: true,
            preset: "demonic".to_string(),
            pitch_semitones: -4.5,
            sub_octave_mix: 0.65,
            drive: 0.5,
            ring_mod_hz: 65.0,
            ring_mod_mix: 0.18,
            bitcrush: 0.1,
            wobble_hz: 3.5,
            wobble_depth: 0.2,
            radio_filter: false,
            mix: 1.0,
        };
        let mut phase = 0.0;
        let mut energy = 0.0_f32;
        for _ in 0..12 {
            let mut block = sine_block(220.0, 0.3, &mut phase);
            fx.process_block(&mut block, &demonic);
            for s in block {
                assert!(s.is_finite());
                energy += s * s;
            }
        }
        assert!(energy > 0.05, "DemonicFX output should contain audible audio");

        let radio = VoiceFxParams {
            enabled: true,
            radio_filter: true,
            drive: 0.35,
            ..VoiceFxParams::default()
        };
        let mut sub = sine_block(80.0, 0.3, &mut phase);
        fx.process_block(&mut sub, &radio);
        let sub_rms = (sub.iter().map(|s| s * s).sum::<f32>() / BLOCK_SIZE as f32).sqrt();
        assert!(sub_rms < 0.15, "radio bandpass should attenuate 80Hz sub energy, got {sub_rms}");
    }

    #[test]
    fn reverb_and_delay_produce_tail_and_stay_bounded() {
        let mut rev = ReverbFx::new();
        let rev_p = ReverbParams {
            enabled: true,
            space: "hall".to_string(),
            room_size: 0.85,
            damping: 0.4,
            pre_delay_ms: 10.0,
            mix: 0.5,
        };
        let mut dly = EchoDelay::new();
        let dly_p = DelayParams {
            enabled: true,
            delay_ms: 50.0,
            feedback: 0.5,
            tone_hz: 3500.0,
            mix: 0.5,
        };
        let mut impulse = [0.0_f32; BLOCK_SIZE];
        impulse[0] = 0.8;
        rev.process_block(&mut impulse, &rev_p);
        dly.process_block(&mut impulse, &dly_p);

        let mut tail_energy = 0.0_f32;
        for _ in 0..30 {
            let mut silence = [0.0_f32; BLOCK_SIZE];
            rev.process_block(&mut silence, &rev_p);
            dly.process_block(&mut silence, &dly_p);
            for s in silence {
                assert!(s.is_finite() && s.abs() < 4.0, "unstable sample {s}");
                tail_energy += s * s;
            }
        }
        assert!(tail_energy > 1.0e-4, "expected audible reverb/delay tail, got {tail_energy}");
    }

    #[test]
    fn soundboard_synthesis_trigger_and_wav_roundtrip() {
        let mut sb = SoundboardEngine::new(SoundboardConfig::default(), &[]);
        let infos = sb.pad_infos();
        assert_eq!(infos.len(), 12);
        assert_eq!(infos.iter().filter(|p| p.has_audio).count(), 8);

        sb.trigger("airhorn");
        let mut out = [0.0_f32; BLOCK_SIZE];
        let active = sb.render_block(&mut out);
        assert_eq!(active, vec!["airhorn".to_string()]);
        let energy: f32 = out.iter().map(|s| s * s).sum();
        assert!(energy > 0.01, "Airhorn SFX should produce audible signal");

        sb.stop_all();
        let after = sb.render_block(&mut out);
        assert!(after.is_empty());

        // WAV encode/decode roundtrip
        let orig = vec![0.0_f32, 0.25, -0.5, 0.75, -0.25, 0.0];
        let wav = encode_48k_mono_wav(&orig);
        let decoded = decode_wav_to_48k_mono(&wav).expect("valid WAV roundtrip");
        assert_eq!(decoded.len(), orig.len());
        for (a, b) in orig.iter().zip(decoded.iter()) {
            assert!((a - b).abs() < 0.001);
        }
    }

    #[test]
    fn full_chain_all_paid_fx_realtime_and_no_nans() {
        let mut chain = DspChain::new();
        let mut params = factory_presets()[0].params.clone();
        params.voice_focus = VoiceFocusParams {
            enabled: true,
            dereverb_amount: 0.6,
            clarity: 0.35,
            warmth: 0.25,
            auto_level_enabled: true,
            auto_level_target_db: -18.0,
        };
        params.voice_fx = VoiceFxParams {
            enabled: true,
            preset: "demonic".to_string(),
            pitch_semitones: -4.0,
            sub_octave_mix: 0.5,
            drive: 0.4,
            ring_mod_hz: 80.0,
            ring_mod_mix: 0.2,
            bitcrush: 0.15,
            wobble_hz: 4.0,
            wobble_depth: 0.2,
            radio_filter: false,
            mix: 0.85,
        };
        params.reverb = ReverbParams {
            enabled: true,
            space: "hall".to_string(),
            room_size: 0.7,
            damping: 0.45,
            pre_delay_ms: 15.0,
            mix: 0.25,
        };
        params.delay = DelayParams {
            enabled: true,
            delay_ms: 200.0,
            feedback: 0.35,
            tone_hz: 3800.0,
            mix: 0.2,
        };

        let mut phase = 0.0;
        let start = Instant::now();
        for i in 0..100 {
            let mut block = sine_block(220.0 + (i as f32) * 5.0, 0.35, &mut phase);
            let tel = chain.process_block(&mut block, &params);
            assert!(tel.input_rms_db.is_finite());
            assert!(tel.output_rms_db.is_finite());
            assert!(tel.dereverb_gr_db.is_finite());
            assert!(tel.auto_level_gain_db.is_finite());
            for s in block {
                assert!(s.is_finite() && s.abs() <= 1.0);
            }
        }
        let elapsed = start.elapsed();
        assert!(
            elapsed.as_millis() < 900,
            "1s of full DSP (all paid FX on) took {:?} in debug build",
            elapsed
        );
    }

    #[test]
    fn lufs_meter_calibration_and_reset() {
        let mut meter = LufsMeter::new();
        let mut phase = 0.0;
        // 1 kHz sine at 0.5 amplitude (~ -6.02 dBFS peak, -9.03 dBFS RMS -> ~ -9.0 LUFS)
        let mut last_m = -70.0;
        for _ in 0..60 {
            let block = sine_block(1000.0, 0.5, &mut phase);
            let (m, _st, _i) = meter.process_block(&block);
            last_m = m;
        }
        assert!(
            (last_m + 9.0).abs() < 1.5,
            "expected ~-9 LUFS for 0.5amp 1kHz sine, got {last_m}"
        );
        meter.reset();
        assert_eq!(meter.integrated_lufs, -70.0);
    }

    #[test]
    fn calibration_wizard_computes_sane_tuning() {
        use crate::dsp::calibration::compute_calibrated_params;
        let base = factory_presets()[0].params.clone();
        // Noisy room (-48 dB floor) and quiet mic (-34 dB RMS, -18 dB peak)
        let tuned = compute_calibrated_params(&base, -48.0, -34.0, -18.0);
        assert!(tuned.input_gain_db > 8.0, "expected positive trim for quiet mic, got {}", tuned.input_gain_db);
        assert!(tuned.denoise.strength >= 0.75, "expected stronger denoise in noisy room");
        assert!(tuned.gate.enabled && tuned.gate.threshold_db >= -56.0 && tuned.gate.threshold_db <= -28.0);
    }

    #[test]
    fn music_deck_auto_ducking_attenuates_on_speech() {
        use crate::dsp::music_deck::{MusicDeck, MusicDeckConfig};
        let cfg = MusicDeckConfig {
            volume: 0.6,
            loop_enabled: true,
            route_to_mic: true,
            route_to_monitor: true,
            ducking_enabled: true,
            duck_depth_db: -15.0,
            duck_release_ms: 250.0,
        };
        let mut deck = MusicDeck::new(cfg, None);
        deck.play();
        let mut buf = [0.0_f32; BLOCK_SIZE];
        let st_open = deck.render_block(&mut buf, false);
        assert!(st_open.playing && st_open.duck_gr_db > -0.5);

        let mut ducked_gr = 0.0_f32;
        for _ in 0..25 {
            let st = deck.render_block(&mut buf, true);
            ducked_gr = st.duck_gr_db;
        }
        assert!(ducked_gr < -10.0, "expected music deck auto-ducking < -10 dB, got {ducked_gr}");
    }

    #[test]
    fn studio_wav_recorder_writes_valid_wav() {
        use crate::dsp::soundboard::decode_wav_to_48k_mono;
        use crate::dsp::wav_recorder::StudioWavRecorder;
        let tmp_dir = std::env::temp_dir().join("waveforge_test_rec");
        let mut rec = StudioWavRecorder::new(tmp_dir.clone());
        let name = rec.start(false).expect("start wav recording");
        let mut phase = 0.0;
        for _ in 0..10 {
            let b = sine_block(440.0, 0.3, &mut phase);
            rec.push_block(&b, &b);
        }
        rec.stop();
        let path = tmp_dir.join(name);
        let bytes = std::fs::read(&path).expect("read recorded wav");
        let decoded = decode_wav_to_48k_mono(&bytes).expect("valid recorded wav header & pcm");
        assert_eq!(decoded.len(), BLOCK_SIZE * 10);
        let _ = std::fs::remove_dir_all(&tmp_dir);
    }
}
