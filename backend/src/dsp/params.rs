use serde::{Deserialize, Serialize};

pub const SAMPLE_RATE: f32 = 48_000.0;
pub const SAMPLE_RATE_U32: u32 = 48_000;
pub const BLOCK_SIZE: usize = 480; // 10 ms @ 48 kHz (required by RNNoise)
pub const SPECTRUM_BINS: usize = 64;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EqFilterType {
    LowShelf,
    Bell,
    HighShelf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EqBandParams {
    pub enabled: bool,
    pub filter_type: EqFilterType,
    pub freq_hz: f32,
    pub gain_db: f32,
    pub q: f32,
}

impl EqBandParams {
    pub fn sanitize(&mut self) {
        self.freq_hz = self.freq_hz.clamp(20.0, 20_000.0);
        self.gain_db = self.gain_db.clamp(-18.0, 18.0);
        self.q = self.q.clamp(0.25, 10.0);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HpfParams {
    pub enabled: bool,
    pub freq_hz: f32,
    /// 12 or 24 dB/oct
    pub slope_db: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DenoiseParams {
    pub enabled: bool,
    /// 0.0 (dry) to 1.0 (full AI noise suppression)
    pub strength: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct VoiceFocusParams {
    pub enabled: bool,
    /// 0.0 to 1.0 room echo / reverb suppression
    pub dereverb_amount: f32,
    /// 0.0 to 1.0 studio high-frequency air/clarity exciter
    pub clarity: f32,
    /// 0.0 to 1.0 low-end proximity warmth
    pub warmth: f32,
    pub auto_level_enabled: bool,
    /// Target RMS loudness for VAD-gated auto-leveler (-30 to -10 dBFS)
    pub auto_level_target_db: f32,
}

impl Default for VoiceFocusParams {
    fn default() -> Self {
        Self {
            enabled: true,
            dereverb_amount: 0.35,
            clarity: 0.25,
            warmth: 0.20,
            auto_level_enabled: true,
            auto_level_target_db: -18.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateParams {
    pub enabled: bool,
    pub threshold_db: f32,
    pub hysteresis_db: f32,
    /// Floor attenuation when gate is closed (-80.0 to 0.0 dB)
    pub range_db: f32,
    pub attack_ms: f32,
    pub hold_ms: f32,
    pub release_ms: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeEsserParams {
    pub enabled: bool,
    pub freq_hz: f32,
    pub threshold_db: f32,
    pub max_reduction_db: f32,
    #[serde(default)]
    pub listen_sibilance: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompressorParams {
    pub enabled: bool,
    pub threshold_db: f32,
    pub ratio: f32,
    pub knee_db: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
    pub makeup_db: f32,
    #[serde(default)]
    pub auto_makeup: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct VoiceFxParams {
    pub enabled: bool,
    pub preset: String,
    /// -12.0 to +12.0 semitones
    pub pitch_semitones: f32,
    /// 0.0 to 1.0 sub-octave (-12 st) blend
    pub sub_octave_mix: f32,
    /// 0.0 to 1.0 soft/hard grit saturation
    pub drive: f32,
    /// 20.0 to 400.0 Hz ring modulator carrier
    pub ring_mod_hz: f32,
    /// 0.0 to 1.0 ring modulator blend
    pub ring_mod_mix: f32,
    /// 0.0 to 1.0 bitcrush / decimation intensity
    pub bitcrush: f32,
    /// 0.5 to 16.0 Hz LFO vibrato wobble rate
    pub wobble_hz: f32,
    /// 0.0 to 1.0 LFO vibrato depth
    pub wobble_depth: f32,
    /// Tactical radio / megaphone bandpass filter
    pub radio_filter: bool,
    /// 0.0 to 1.0 wet/dry crossfade
    pub mix: f32,
}

impl Default for VoiceFxParams {
    fn default() -> Self {
        Self {
            enabled: false,
            preset: "natural".to_string(),
            pitch_semitones: 0.0,
            sub_octave_mix: 0.0,
            drive: 0.0,
            ring_mod_hz: 110.0,
            ring_mod_mix: 0.0,
            bitcrush: 0.0,
            wobble_hz: 4.5,
            wobble_depth: 0.0,
            radio_filter: false,
            mix: 1.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ReverbParams {
    pub enabled: bool,
    pub space: String,
    /// 0.1 to 0.96 room size / decay
    pub room_size: f32,
    /// 0.0 to 0.95 high-frequency damping
    pub damping: f32,
    /// 0.0 to 120.0 ms pre-delay
    pub pre_delay_ms: f32,
    /// 0.0 to 1.0 wet mix
    pub mix: f32,
}

impl Default for ReverbParams {
    fn default() -> Self {
        Self {
            enabled: false,
            space: "warm_room".to_string(),
            room_size: 0.45,
            damping: 0.48,
            pre_delay_ms: 14.0,
            mix: 0.18,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DelayParams {
    pub enabled: bool,
    /// 20.0 to 600.0 ms delay time
    pub delay_ms: f32,
    /// 0.0 to 0.82 feedback
    pub feedback: f32,
    /// 800.0 to 12000.0 Hz lowpass tone in feedback loop
    pub tone_hz: f32,
    /// 0.0 to 1.0 wet mix
    pub mix: f32,
}

impl Default for DelayParams {
    fn default() -> Self {
        Self {
            enabled: false,
            delay_ms: 220.0,
            feedback: 0.35,
            tone_hz: 3800.0,
            mix: 0.22,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LimiterParams {
    pub enabled: bool,
    pub ceiling_db: f32,
    pub release_ms: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DspParams {
    pub input_gain_db: f32,
    #[serde(default)]
    pub polarity_invert: bool,
    pub hpf: HpfParams,
    pub denoise: DenoiseParams,
    #[serde(default)]
    pub voice_focus: VoiceFocusParams,
    pub gate: GateParams,
    pub eq_enabled: bool,
    pub eq_bands: [EqBandParams; 5],
    pub deesser: DeEsserParams,
    pub compressor: CompressorParams,
    #[serde(default)]
    pub voice_fx: VoiceFxParams,
    #[serde(default)]
    pub reverb: ReverbParams,
    #[serde(default)]
    pub delay: DelayParams,
    pub limiter: LimiterParams,
    pub output_gain_db: f32,
    #[serde(default)]
    pub mute: bool,
    #[serde(default)]
    pub bypass: bool,
}

impl DspParams {
    pub fn sanitize(&mut self) {
        self.input_gain_db = self.input_gain_db.clamp(-24.0, 24.0);
        self.output_gain_db = self.output_gain_db.clamp(-24.0, 24.0);

        self.hpf.freq_hz = self.hpf.freq_hz.clamp(20.0, 250.0);
        self.hpf.slope_db = if self.hpf.slope_db >= 24 { 24 } else { 12 };

        self.denoise.strength = self.denoise.strength.clamp(0.0, 1.0);

        self.voice_focus.dereverb_amount = self.voice_focus.dereverb_amount.clamp(0.0, 1.0);
        self.voice_focus.clarity = self.voice_focus.clarity.clamp(0.0, 1.0);
        self.voice_focus.warmth = self.voice_focus.warmth.clamp(0.0, 1.0);
        self.voice_focus.auto_level_target_db =
            self.voice_focus.auto_level_target_db.clamp(-30.0, -10.0);

        self.gate.threshold_db = self.gate.threshold_db.clamp(-70.0, -10.0);
        self.gate.hysteresis_db = self.gate.hysteresis_db.clamp(0.0, 15.0);
        self.gate.range_db = self.gate.range_db.clamp(-80.0, 0.0);
        self.gate.attack_ms = self.gate.attack_ms.clamp(0.5, 50.0);
        self.gate.hold_ms = self.gate.hold_ms.clamp(0.0, 500.0);
        self.gate.release_ms = self.gate.release_ms.clamp(10.0, 1000.0);

        for band in &mut self.eq_bands {
            band.sanitize();
        }

        self.deesser.freq_hz = self.deesser.freq_hz.clamp(4000.0, 10_000.0);
        self.deesser.threshold_db = self.deesser.threshold_db.clamp(-50.0, 0.0);
        self.deesser.max_reduction_db = self.deesser.max_reduction_db.clamp(0.0, 24.0);

        self.compressor.threshold_db = self.compressor.threshold_db.clamp(-45.0, 0.0);
        self.compressor.ratio = self.compressor.ratio.clamp(1.0, 20.0);
        self.compressor.knee_db = self.compressor.knee_db.clamp(0.0, 24.0);
        self.compressor.attack_ms = self.compressor.attack_ms.clamp(0.5, 100.0);
        self.compressor.release_ms = self.compressor.release_ms.clamp(20.0, 1000.0);
        self.compressor.makeup_db = self.compressor.makeup_db.clamp(-12.0, 24.0);

        self.voice_fx.pitch_semitones = self.voice_fx.pitch_semitones.clamp(-12.0, 12.0);
        self.voice_fx.sub_octave_mix = self.voice_fx.sub_octave_mix.clamp(0.0, 1.0);
        self.voice_fx.drive = self.voice_fx.drive.clamp(0.0, 1.0);
        self.voice_fx.ring_mod_hz = self.voice_fx.ring_mod_hz.clamp(20.0, 400.0);
        self.voice_fx.ring_mod_mix = self.voice_fx.ring_mod_mix.clamp(0.0, 1.0);
        self.voice_fx.bitcrush = self.voice_fx.bitcrush.clamp(0.0, 1.0);
        self.voice_fx.wobble_hz = self.voice_fx.wobble_hz.clamp(0.5, 16.0);
        self.voice_fx.wobble_depth = self.voice_fx.wobble_depth.clamp(0.0, 1.0);
        self.voice_fx.mix = self.voice_fx.mix.clamp(0.0, 1.0);

        self.reverb.room_size = self.reverb.room_size.clamp(0.1, 0.96);
        self.reverb.damping = self.reverb.damping.clamp(0.0, 0.95);
        self.reverb.pre_delay_ms = self.reverb.pre_delay_ms.clamp(0.0, 120.0);
        self.reverb.mix = self.reverb.mix.clamp(0.0, 1.0);

        self.delay.delay_ms = self.delay.delay_ms.clamp(20.0, 600.0);
        self.delay.feedback = self.delay.feedback.clamp(0.0, 0.82);
        self.delay.tone_hz = self.delay.tone_hz.clamp(800.0, 12_000.0);
        self.delay.mix = self.delay.mix.clamp(0.0, 1.0);

        self.limiter.ceiling_db = self.limiter.ceiling_db.clamp(-6.0, -0.1);
        self.limiter.release_ms = self.limiter.release_ms.clamp(10.0, 500.0);
    }

    pub fn sanitized(mut self) -> Self {
        self.sanitize();
        self
    }
}

impl Default for DspParams {
    fn default() -> Self {
        factory_presets()
            .into_iter()
            .next()
            .expect("factory presets non-empty")
            .params
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    pub id: String,
    pub name: String,
    pub description: String,
    pub builtin: bool,
    pub params: DspParams,
}

pub fn factory_presets() -> Vec<Preset> {
    vec![
        Preset {
            id: "broadcast-radio".to_string(),
            name: "Broadcast Radio".to_string(),
            description: "Deep, polished studio radio voice tuned for the Elgato Wave Neo"
                .to_string(),
            builtin: true,
            params: DspParams {
                input_gain_db: 3.0,
                polarity_invert: false,
                hpf: HpfParams {
                    enabled: true,
                    freq_hz: 75.0,
                    slope_db: 24,
                },
                denoise: DenoiseParams {
                    enabled: true,
                    strength: 0.72,
                },
                voice_focus: VoiceFocusParams {
                    enabled: true,
                    dereverb_amount: 0.40,
                    clarity: 0.28,
                    warmth: 0.24,
                    auto_level_enabled: true,
                    auto_level_target_db: -18.0,
                },
                gate: GateParams {
                    enabled: true,
                    threshold_db: -42.0,
                    hysteresis_db: 4.0,
                    range_db: -36.0,
                    attack_ms: 4.0,
                    hold_ms: 120.0,
                    release_ms: 160.0,
                },
                eq_enabled: true,
                eq_bands: [
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::LowShelf,
                        freq_hz: 115.0,
                        gain_db: 3.5,
                        q: 0.7,
                    },
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::Bell,
                        freq_hz: 320.0,
                        gain_db: -3.2,
                        q: 1.4,
                    },
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::Bell,
                        freq_hz: 1200.0,
                        gain_db: -0.8,
                        q: 1.2,
                    },
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::Bell,
                        freq_hz: 3600.0,
                        gain_db: 2.8,
                        q: 1.1,
                    },
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::HighShelf,
                        freq_hz: 9500.0,
                        gain_db: 2.2,
                        q: 0.7,
                    },
                ],
                deesser: DeEsserParams {
                    enabled: true,
                    freq_hz: 6800.0,
                    threshold_db: -24.0,
                    max_reduction_db: 8.0,
                    listen_sibilance: false,
                },
                compressor: CompressorParams {
                    enabled: true,
                    threshold_db: -20.0,
                    ratio: 4.0,
                    knee_db: 6.0,
                    attack_ms: 8.0,
                    release_ms: 120.0,
                    makeup_db: 4.5,
                    auto_makeup: false,
                },
                voice_fx: VoiceFxParams::default(),
                reverb: ReverbParams::default(),
                delay: DelayParams::default(),
                limiter: LimiterParams {
                    enabled: true,
                    ceiling_db: -1.0,
                    release_ms: 80.0,
                },
                output_gain_db: 1.0,
                mute: false,
                bypass: false,
            },
        },
        Preset {
            id: "discord-gaming-crisp".to_string(),
            name: "Discord & Gaming Crisp".to_string(),
            description: "Strong keyboard/fan suppression and clear voice intelligibility"
                .to_string(),
            builtin: true,
            params: DspParams {
                input_gain_db: 4.0,
                polarity_invert: false,
                hpf: HpfParams {
                    enabled: true,
                    freq_hz: 100.0,
                    slope_db: 24,
                },
                denoise: DenoiseParams {
                    enabled: true,
                    strength: 0.90,
                },
                voice_focus: VoiceFocusParams {
                    enabled: true,
                    dereverb_amount: 0.55,
                    clarity: 0.35,
                    warmth: 0.08,
                    auto_level_enabled: true,
                    auto_level_target_db: -17.0,
                },
                gate: GateParams {
                    enabled: true,
                    threshold_db: -38.0,
                    hysteresis_db: 4.5,
                    range_db: -60.0,
                    attack_ms: 3.0,
                    hold_ms: 140.0,
                    release_ms: 140.0,
                },
                eq_enabled: true,
                eq_bands: [
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::LowShelf,
                        freq_hz: 120.0,
                        gain_db: -1.0,
                        q: 0.7,
                    },
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::Bell,
                        freq_hz: 380.0,
                        gain_db: -3.5,
                        q: 1.5,
                    },
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::Bell,
                        freq_hz: 1600.0,
                        gain_db: 0.5,
                        q: 1.2,
                    },
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::Bell,
                        freq_hz: 3400.0,
                        gain_db: 3.8,
                        q: 1.0,
                    },
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::HighShelf,
                        freq_hz: 8500.0,
                        gain_db: 1.8,
                        q: 0.7,
                    },
                ],
                deesser: DeEsserParams {
                    enabled: true,
                    freq_hz: 6500.0,
                    threshold_db: -22.0,
                    max_reduction_db: 9.0,
                    listen_sibilance: false,
                },
                compressor: CompressorParams {
                    enabled: true,
                    threshold_db: -18.0,
                    ratio: 4.5,
                    knee_db: 6.0,
                    attack_ms: 5.0,
                    release_ms: 100.0,
                    makeup_db: 5.0,
                    auto_makeup: false,
                },
                voice_fx: VoiceFxParams::default(),
                reverb: ReverbParams::default(),
                delay: DelayParams::default(),
                limiter: LimiterParams {
                    enabled: true,
                    ceiling_db: -1.0,
                    release_ms: 60.0,
                },
                output_gain_db: 0.5,
                mute: false,
                bypass: false,
            },
        },
        Preset {
            id: "podcast-warm".to_string(),
            name: "Podcast Warm".to_string(),
            description: "Intimate, silky condenser tone for long-form listening".to_string(),
            builtin: true,
            params: DspParams {
                input_gain_db: 2.0,
                polarity_invert: false,
                hpf: HpfParams {
                    enabled: true,
                    freq_hz: 70.0,
                    slope_db: 12,
                },
                denoise: DenoiseParams {
                    enabled: true,
                    strength: 0.55,
                },
                voice_focus: VoiceFocusParams {
                    enabled: true,
                    dereverb_amount: 0.35,
                    clarity: 0.22,
                    warmth: 0.32,
                    auto_level_enabled: true,
                    auto_level_target_db: -19.0,
                },
                gate: GateParams {
                    enabled: true,
                    threshold_db: -46.0,
                    hysteresis_db: 4.0,
                    range_db: -22.0,
                    attack_ms: 6.0,
                    hold_ms: 160.0,
                    release_ms: 220.0,
                },
                eq_enabled: true,
                eq_bands: [
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::LowShelf,
                        freq_hz: 130.0,
                        gain_db: 2.8,
                        q: 0.7,
                    },
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::Bell,
                        freq_hz: 290.0,
                        gain_db: -2.0,
                        q: 1.3,
                    },
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::Bell,
                        freq_hz: 1000.0,
                        gain_db: 0.0,
                        q: 1.0,
                    },
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::Bell,
                        freq_hz: 3200.0,
                        gain_db: 1.5,
                        q: 1.1,
                    },
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::HighShelf,
                        freq_hz: 10_000.0,
                        gain_db: 1.8,
                        q: 0.7,
                    },
                ],
                deesser: DeEsserParams {
                    enabled: true,
                    freq_hz: 7200.0,
                    threshold_db: -25.0,
                    max_reduction_db: 7.0,
                    listen_sibilance: false,
                },
                compressor: CompressorParams {
                    enabled: true,
                    threshold_db: -19.0,
                    ratio: 3.0,
                    knee_db: 8.0,
                    attack_ms: 12.0,
                    release_ms: 180.0,
                    makeup_db: 3.0,
                    auto_makeup: false,
                },
                voice_fx: VoiceFxParams::default(),
                reverb: ReverbParams::default(),
                delay: DelayParams::default(),
                limiter: LimiterParams {
                    enabled: true,
                    ceiling_db: -1.5,
                    release_ms: 100.0,
                },
                output_gain_db: 1.0,
                mute: false,
                bypass: false,
            },
        },
        Preset {
            id: "streaming-high-energy".to_string(),
            name: "Streaming High-Energy".to_string(),
            description: "Consistent loudness that cuts through game audio without clipping screams"
                .to_string(),
            builtin: true,
            params: DspParams {
                input_gain_db: 3.0,
                polarity_invert: false,
                hpf: HpfParams {
                    enabled: true,
                    freq_hz: 90.0,
                    slope_db: 24,
                },
                denoise: DenoiseParams {
                    enabled: true,
                    strength: 0.80,
                },
                voice_focus: VoiceFocusParams {
                    enabled: true,
                    dereverb_amount: 0.45,
                    clarity: 0.30,
                    warmth: 0.18,
                    auto_level_enabled: true,
                    auto_level_target_db: -16.0,
                },
                gate: GateParams {
                    enabled: true,
                    threshold_db: -40.0,
                    hysteresis_db: 4.0,
                    range_db: -42.0,
                    attack_ms: 3.0,
                    hold_ms: 130.0,
                    release_ms: 150.0,
                },
                eq_enabled: true,
                eq_bands: [
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::LowShelf,
                        freq_hz: 110.0,
                        gain_db: 2.0,
                        q: 0.7,
                    },
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::Bell,
                        freq_hz: 350.0,
                        gain_db: -3.5,
                        q: 1.5,
                    },
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::Bell,
                        freq_hz: 1400.0,
                        gain_db: -0.5,
                        q: 1.2,
                    },
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::Bell,
                        freq_hz: 4000.0,
                        gain_db: 3.2,
                        q: 1.0,
                    },
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::HighShelf,
                        freq_hz: 9000.0,
                        gain_db: 3.0,
                        q: 0.7,
                    },
                ],
                deesser: DeEsserParams {
                    enabled: true,
                    freq_hz: 6600.0,
                    threshold_db: -23.0,
                    max_reduction_db: 10.0,
                    listen_sibilance: false,
                },
                compressor: CompressorParams {
                    enabled: true,
                    threshold_db: -22.0,
                    ratio: 6.0,
                    knee_db: 6.0,
                    attack_ms: 4.0,
                    release_ms: 110.0,
                    makeup_db: 6.0,
                    auto_makeup: false,
                },
                voice_fx: VoiceFxParams::default(),
                reverb: ReverbParams::default(),
                delay: DelayParams::default(),
                limiter: LimiterParams {
                    enabled: true,
                    ceiling_db: -0.8,
                    release_ms: 50.0,
                },
                output_gain_db: 1.0,
                mute: false,
                bypass: false,
            },
        },
        Preset {
            id: "clean-natural".to_string(),
            name: "Clean Natural".to_string(),
            description: "Transparent noise cleanup and clip protection preserving the raw Wave Neo"
                .to_string(),
            builtin: true,
            params: DspParams {
                input_gain_db: 0.0,
                polarity_invert: false,
                hpf: HpfParams {
                    enabled: true,
                    freq_hz: 65.0,
                    slope_db: 12,
                },
                denoise: DenoiseParams {
                    enabled: true,
                    strength: 0.45,
                },
                voice_focus: VoiceFocusParams {
                    enabled: true,
                    dereverb_amount: 0.25,
                    clarity: 0.12,
                    warmth: 0.0,
                    auto_level_enabled: false,
                    auto_level_target_db: -18.0,
                },
                gate: GateParams {
                    enabled: false,
                    threshold_db: -48.0,
                    hysteresis_db: 4.0,
                    range_db: -30.0,
                    attack_ms: 5.0,
                    hold_ms: 120.0,
                    release_ms: 180.0,
                },
                eq_enabled: true,
                eq_bands: [
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::LowShelf,
                        freq_hz: 120.0,
                        gain_db: 0.0,
                        q: 0.7,
                    },
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::Bell,
                        freq_hz: 320.0,
                        gain_db: 0.0,
                        q: 1.2,
                    },
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::Bell,
                        freq_hz: 1200.0,
                        gain_db: 0.0,
                        q: 1.0,
                    },
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::Bell,
                        freq_hz: 3500.0,
                        gain_db: 0.0,
                        q: 1.0,
                    },
                    EqBandParams {
                        enabled: true,
                        filter_type: EqFilterType::HighShelf,
                        freq_hz: 9000.0,
                        gain_db: 0.0,
                        q: 0.7,
                    },
                ],
                deesser: DeEsserParams {
                    enabled: false,
                    freq_hz: 6800.0,
                    threshold_db: -24.0,
                    max_reduction_db: 6.0,
                    listen_sibilance: false,
                },
                compressor: CompressorParams {
                    enabled: false,
                    threshold_db: -18.0,
                    ratio: 2.5,
                    knee_db: 6.0,
                    attack_ms: 10.0,
                    release_ms: 150.0,
                    makeup_db: 0.0,
                    auto_makeup: false,
                },
                voice_fx: VoiceFxParams::default(),
                reverb: ReverbParams::default(),
                delay: DelayParams::default(),
                limiter: LimiterParams {
                    enabled: true,
                    ceiling_db: -1.0,
                    release_ms: 80.0,
                },
                output_gain_db: 0.0,
                mute: false,
                bypass: false,
            },
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SoundboardConfig {
    pub master_volume: f32,
    pub route_to_mic: bool,
    pub route_to_monitor: bool,
}

impl Default for SoundboardConfig {
    fn default() -> Self {
        Self {
            master_volume: 0.75,
            route_to_mic: true,
            route_to_monitor: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoundboardPadInfo {
    pub id: String,
    pub name: String,
    pub color: String,
    pub hotkey: String,
    pub volume: f32,
    pub builtin: bool,
    pub duration_seconds: f32,
    pub has_audio: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SoundboardPadMeta {
    pub id: String,
    pub name: String,
    pub color: String,
    pub volume: f32,
    pub has_custom_wav: bool,
}

impl Default for SoundboardPadMeta {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            color: "#22d3ee".to_string(),
            volume: 0.85,
            has_custom_wav: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingConfig {
    pub input_device: Option<String>,
    pub virtual_output_device: Option<String>,
    pub monitor_output_device: Option<String>,
    pub monitor_enabled: bool,
    pub monitor_gain_db: f32,
}

impl Default for RoutingConfig {
    fn default() -> Self {
        Self {
            input_device: None,
            virtual_output_device: None,
            monitor_output_device: None,
            monitor_enabled: false,
            monitor_gain_db: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TestRecorderMode {
    Idle,
    Recording,
    PlayingProcessed,
    PlayingRaw,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestRecorderState {
    pub mode: TestRecorderMode,
    pub recorded_seconds: f32,
    pub playback_seconds: f32,
    pub max_seconds: f32,
    pub has_recording: bool,
}

impl Default for TestRecorderState {
    fn default() -> Self {
        Self {
            mode: TestRecorderMode::Idle,
            recorded_seconds: 0.0,
            playback_seconds: 0.0,
            max_seconds: 10.0,
            has_recording: false,
        }
    }
}

use super::calibration::CalibrationState;
use super::music_deck::MusicDeckState;
use super::wav_recorder::StudioRecorderState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryFrame {
    pub input_rms_db: f32,
    pub input_peak_db: f32,
    pub output_rms_db: f32,
    pub output_peak_db: f32,
    pub vad_probability: f32,
    #[serde(default)]
    pub dereverb_gr_db: f32,
    #[serde(default)]
    pub auto_level_gain_db: f32,
    #[serde(default)]
    pub momentary_lufs: f32,
    #[serde(default)]
    pub short_term_lufs: f32,
    #[serde(default)]
    pub integrated_lufs: f32,
    pub gate_open: bool,
    pub gate_gr_db: f32,
    pub deesser_gr_db: f32,
    pub comp_gr_db: f32,
    pub limiter_gr_db: f32,
    pub clip_prevented: bool,
    pub pre_fft: Vec<f32>,
    pub post_fft: Vec<f32>,
    pub latency_ms: f32,
    pub engine_running: bool,
    pub input_connected: bool,
    pub virtual_out_connected: bool,
    pub monitor_out_connected: bool,
    pub last_error: Option<String>,
    pub recorder: TestRecorderState,
    #[serde(default)]
    pub active_soundboard_pads: Vec<String>,
    #[serde(default)]
    pub music: MusicDeckState,
    #[serde(default)]
    pub studio_recorder: StudioRecorderState,
    #[serde(default)]
    pub calibration: CalibrationState,
}

impl Default for TelemetryFrame {
    fn default() -> Self {
        Self {
            input_rms_db: -90.0,
            input_peak_db: -90.0,
            output_rms_db: -90.0,
            output_peak_db: -90.0,
            vad_probability: 0.0,
            dereverb_gr_db: 0.0,
            auto_level_gain_db: 0.0,
            momentary_lufs: -70.0,
            short_term_lufs: -70.0,
            integrated_lufs: -70.0,
            gate_open: false,
            gate_gr_db: 0.0,
            deesser_gr_db: 0.0,
            comp_gr_db: 0.0,
            limiter_gr_db: 0.0,
            clip_prevented: false,
            pre_fft: vec![-90.0; SPECTRUM_BINS],
            post_fft: vec![-90.0; SPECTRUM_BINS],
            latency_ms: 0.0,
            engine_running: false,
            input_connected: false,
            virtual_out_connected: false,
            monitor_out_connected: false,
            last_error: None,
            recorder: TestRecorderState::default(),
            active_soundboard_pads: Vec::new(),
            music: MusicDeckState::default(),
            studio_recorder: StudioRecorderState::default(),
            calibration: CalibrationState::default(),
        }
    }
}

#[inline]
pub fn db_to_lin(db: f32) -> f32 {
    10.0_f32.powf(db * 0.05)
}

#[inline]
pub fn lin_to_db(lin: f32) -> f32 {
    if lin <= 1.0e-6 {
        -90.0
    } else {
        (20.0 * lin.log10()).max(-90.0)
    }
}
