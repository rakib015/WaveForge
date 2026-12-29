use std::f32::consts::PI;

use super::biquad::{Biquad, BiquadKind};
use super::params::{VoiceFxParams, BLOCK_SIZE, SAMPLE_RATE};

const PITCH_BUF_SIZE: usize = 4096;
const PITCH_BUF_MASK: usize = PITCH_BUF_SIZE - 1;
const PITCH_WINDOW: f32 = 1200.0; // 25 ms Hann overlap-add window @ 48 kHz

/// Click-free dual-tap Hann-windowed granular pitch shifter.
pub struct PitchShifter {
    buf: Vec<f32>,
    write_pos: usize,
    phase: f32,
}

impl Default for PitchShifter {
    fn default() -> Self {
        Self::new()
    }
}

impl PitchShifter {
    pub fn new() -> Self {
        Self {
            buf: vec![0.0; PITCH_BUF_SIZE],
            write_pos: 0,
            phase: 0.0,
        }
    }

    #[inline]
    fn read_linear(&self, delay_samples: f32) -> f32 {
        let d = delay_samples.clamp(1.0, (PITCH_BUF_SIZE - 2) as f32);
        let read_pos = (self.write_pos as f32 - d + PITCH_BUF_SIZE as f32) % PITCH_BUF_SIZE as f32;
        let i0 = read_pos.floor() as usize & PITCH_BUF_MASK;
        let i1 = (i0 + 1) & PITCH_BUF_MASK;
        let frac = read_pos - read_pos.floor();
        self.buf[i0] * (1.0 - frac) + self.buf[i1] * frac
    }

    #[inline]
    pub fn process(&mut self, sample: f32, semitones: f32) -> f32 {
        self.buf[self.write_pos] = sample;
        let ratio = 2.0_f32.powf(semitones / 12.0);
        // Delay sweep speed: (1 - ratio) samples per sample
        let delta = (1.0 - ratio) / PITCH_WINDOW;

        let p0 = self.phase;
        let p1 = (p0 + 0.5).rem_euclid(1.0);

        let d0 = 4.0 + p0 * PITCH_WINDOW;
        let d1 = 4.0 + p1 * PITCH_WINDOW;

        // Raised-cosine Hann weights sum identically to 1.0 when offset by 0.5
        let w0 = 0.5 * (1.0 - (2.0 * PI * p0).cos());
        let w1 = 0.5 * (1.0 - (2.0 * PI * p1).cos());

        let out = self.read_linear(d0) * w0 + self.read_linear(d1) * w1;

        self.phase = (self.phase + delta).rem_euclid(1.0);
        self.write_pos = (self.write_pos + 1) & PITCH_BUF_MASK;
        out
    }
}

/// Real-time Voice Changer & Character Modulator
/// Replaces paid Elgato Marketplace plugins: DemonicFX ($14.99), Morphento ($34.99),
/// Just Pitch ($14.99), and tactical radio/character modifiers.
pub struct VoiceFxProcessor {
    main_shifter: PitchShifter,
    sub_shifter: PitchShifter,
    ring_phase: f32,
    wobble_phase: f32,
    crush_counter: u32,
    crush_hold: f32,
    radio_hp: Biquad,
    radio_lp: Biquad,
    radio_peak: Biquad,
    wet_smooth: f32,
}

impl Default for VoiceFxProcessor {
    fn default() -> Self {
        Self::new()
    }
}

impl VoiceFxProcessor {
    pub fn new() -> Self {
        Self {
            main_shifter: PitchShifter::new(),
            sub_shifter: PitchShifter::new(),
            ring_phase: 0.0,
            wobble_phase: 0.0,
            crush_counter: 0,
            crush_hold: 0.0,
            radio_hp: Biquad::default(),
            radio_lp: Biquad::default(),
            radio_peak: Biquad::default(),
            wet_smooth: 0.0,
        }
    }

    pub fn process_block(&mut self, samples: &mut [f32; BLOCK_SIZE], params: &VoiceFxParams) {
        let target_wet = if params.enabled {
            params.mix.clamp(0.0, 1.0)
        } else {
            0.0
        };

        // Fast skip if completely bypassed and smooth tail settled
        if target_wet < 0.001 && self.wet_smooth < 0.001 {
            self.wet_smooth = 0.0;
            return;
        }

        let sr = SAMPLE_RATE as f64;
        if params.radio_filter {
            self.radio_hp
                .update_if_changed(BiquadKind::HighPass, sr, 420.0, 0.7071, 0.0);
            self.radio_lp
                .update_if_changed(BiquadKind::LowPass, sr, 3200.0, 0.7071, 0.0);
            self.radio_peak
                .update_if_changed(BiquadKind::Bell, sr, 1450.0, 1.8, 5.5);
        }

        let ring_step = 2.0 * PI * params.ring_mod_hz.clamp(20.0, 400.0) / SAMPLE_RATE;
        let wobble_step = 2.0 * PI * params.wobble_hz.clamp(0.5, 16.0) / SAMPLE_RATE;
        let drive = params.drive.clamp(0.0, 1.0);
        let ring_mix = params.ring_mod_mix.clamp(0.0, 1.0);
        let sub_mix = params.sub_octave_mix.clamp(0.0, 1.0);
        let bitcrush = params.bitcrush.clamp(0.0, 1.0);
        let wobble_depth = params.wobble_depth.clamp(0.0, 1.0);

        let downsample_factor = (1.0 + bitcrush * 11.0).round() as u32;
        let quant_levels = (256.0 * (1.0 - bitcrush * 0.96)).max(6.0);
        let ramp = 1.0 / (0.008 * SAMPLE_RATE); // 8 ms crossfade

        for s in samples.iter_mut() {
            // Smooth wet crossfade
            if (self.wet_smooth - target_wet).abs() > ramp {
                self.wet_smooth += if target_wet > self.wet_smooth {
                    ramp
                } else {
                    -ramp
                };
            } else {
                self.wet_smooth = target_wet;
            }

            let dry = *s;

            // LFO wobble pitch modulation (adds alien/space vibrato)
            let wobble_st = (self.wobble_phase.sin()) * (wobble_depth * 3.5);
            self.wobble_phase = (self.wobble_phase + wobble_step).rem_euclid(2.0 * PI);

            let effective_pitch = (params.pitch_semitones + wobble_st).clamp(-12.0, 12.0);
            let mut wet = if effective_pitch.abs() > 0.05 {
                self.main_shifter.process(dry, effective_pitch)
            } else {
                // Keep shifter warm to prevent stale buffer clicks
                let _ = self.main_shifter.process(dry, 0.0);
                dry
            };

            // Dedicated Sub-Octave layer (-12 semitones) for DemonicFX / Titan depth
            if sub_mix > 0.01 {
                let sub = self.sub_shifter.process(dry, -12.0);
                wet = wet * (1.0 - sub_mix * 0.45) + sub * (sub_mix * 0.72);
            }

            // Ring Modulator (Robot / Cyber / Alien harmonics)
            if ring_mix > 0.01 {
                let carrier = self.ring_phase.sin();
                self.ring_phase = (self.ring_phase + ring_step).rem_euclid(2.0 * PI);
                let modded = wet * carrier * 1.35;
                wet = wet * (1.0 - ring_mix) + modded * ring_mix;
            }

            // Drive / Grit saturation
            if drive > 0.01 {
                let pre_gain = 1.0 + drive * 7.5;
                let sat = (wet * pre_gain).tanh() / (pre_gain * 0.35 + 0.65);
                wet = wet * (1.0 - drive) + sat * drive;
            }

            // Bitcrusher / Lo-Fi Decimator (Retro 8-Bit)
            if bitcrush > 0.01 {
                if self.crush_counter == 0 {
                    let q = (wet * quant_levels).round() / quant_levels;
                    self.crush_hold = q;
                }
                self.crush_counter = (self.crush_counter + 1) % downsample_factor;
                wet = self.crush_hold;
            }

            // Tactical Radio / Megaphone Bandpass + Nasal peak
            if params.radio_filter {
                let r = self.radio_peak.process(self.radio_lp.process(self.radio_hp.process(wet)));
                wet = r * 1.35;
            }

            // Clamp safely before mixing
            wet = if wet.is_finite() { wet.clamp(-1.5, 1.5) } else { dry };
            *s = dry * (1.0 - self.wet_smooth) + wet * self.wet_smooth;
        }
    }
}
