use std::f32::consts::PI;

use super::params::{DelayParams, ReverbParams, BLOCK_SIZE, SAMPLE_RATE};

// Freeverb tuning lengths scaled cleanly for 48 kHz (mutually prime-ish)
const COMB_TUNINGS_48K: [usize; 8] = [1213, 1291, 1387, 1471, 1549, 1619, 1693, 1759];
const ALLPASS_TUNINGS_48K: [usize; 4] = [607, 479, 367, 241];
const MAX_PRE_DELAY: usize = (0.120 * SAMPLE_RATE) as usize; // 120 ms @ 48 kHz
const MAX_ECHO_SAMPLES: usize = (0.600 * SAMPLE_RATE) as usize; // 600 ms @ 48 kHz

struct CombFilter {
    buf: Vec<f32>,
    idx: usize,
    filter_store: f32,
}

impl CombFilter {
    fn new(size: usize) -> Self {
        Self {
            buf: vec![0.0; size],
            idx: 0,
            filter_store: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, input: f32, feedback: f32, damp1: f32, damp2: f32) -> f32 {
        let output = self.buf[self.idx];
        self.filter_store = output * damp2 + self.filter_store * damp1;
        // Flush denormals
        if self.filter_store.abs() < 1.0e-15 {
            self.filter_store = 0.0;
        }
        let next = input + self.filter_store * feedback;
        self.buf[self.idx] = if next.is_finite() { next } else { 0.0 };
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        output
    }
}

struct AllpassFilter {
    buf: Vec<f32>,
    idx: usize,
}

impl AllpassFilter {
    fn new(size: usize) -> Self {
        Self {
            buf: vec![0.0; size],
            idx: 0,
        }
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let buf_out = self.buf[self.idx];
        let output = -input + buf_out;
        let next = input + buf_out * 0.5;
        self.buf[self.idx] = if next.is_finite() { next } else { 0.0 };
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        output
    }
}

/// Free algorithmic Freeverb replacing paid Elgato ReverbFX ($14.99).
/// Uses 8 parallel damped comb filters + 4 series Schroeder allpass diffusers + pre-delay.
pub struct ReverbFx {
    combs: [CombFilter; 8],
    allpasses: [AllpassFilter; 4],
    pre_delay: Vec<f32>,
    pre_idx: usize,
    wet_smooth: f32,
}

impl Default for ReverbFx {
    fn default() -> Self {
        Self::new()
    }
}

impl ReverbFx {
    pub fn new() -> Self {
        Self {
            combs: COMB_TUNINGS_48K.map(CombFilter::new),
            allpasses: ALLPASS_TUNINGS_48K.map(AllpassFilter::new),
            pre_delay: vec![0.0; MAX_PRE_DELAY + 1],
            pre_idx: 0,
            wet_smooth: 0.0,
        }
    }

    pub fn process_block(&mut self, samples: &mut [f32; BLOCK_SIZE], params: &ReverbParams) {
        let target_wet = if params.enabled {
            params.mix.clamp(0.0, 1.0)
        } else {
            0.0
        };

        if target_wet < 0.001 && self.wet_smooth < 0.001 {
            self.wet_smooth = 0.0;
            return;
        }

        // Map room_size safely below 0.96 to guarantee zero runaway oscillation
        let feedback = (0.50 + params.room_size.clamp(0.1, 0.96) * 0.46).min(0.95);
        let damp1 = params.damping.clamp(0.0, 0.95) * 0.85;
        let damp2 = 1.0 - damp1;
        let pre_samples = ((params.pre_delay_ms.clamp(0.0, 120.0) * 0.001) * SAMPLE_RATE) as usize;
        let pre_len = self.pre_delay.len();
        let ramp = 1.0 / (0.015 * SAMPLE_RATE);

        for s in samples.iter_mut() {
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
            self.pre_delay[self.pre_idx] = dry;
            let read_idx = (self.pre_idx + pre_len - pre_samples) % pre_len;
            let delayed_in = self.pre_delay[read_idx] * 0.06; // input scaling for 8 parallel combs
            self.pre_idx = (self.pre_idx + 1) % pre_len;

            let mut acc = 0.0_f32;
            for comb in &mut self.combs {
                acc += comb.process(delayed_in, feedback, damp1, damp2);
            }
            for ap in &mut self.allpasses {
                acc = ap.process(acc);
            }

            let wet = (acc * 1.45).clamp(-1.5, 1.5);
            *s = dry * (1.0 - self.wet_smooth * 0.45) + wet * self.wet_smooth;
        }
    }
}

/// Smooth Echo / Slapback Delay with warm feedback lowpass filter.
pub struct EchoDelay {
    buf: Vec<f32>,
    write_idx: usize,
    lp_state: f32,
    wet_smooth: f32,
}

impl Default for EchoDelay {
    fn default() -> Self {
        Self::new()
    }
}

impl EchoDelay {
    pub fn new() -> Self {
        Self {
            buf: vec![0.0; MAX_ECHO_SAMPLES + 1],
            write_idx: 0,
            lp_state: 0.0,
            wet_smooth: 0.0,
        }
    }

    pub fn process_block(&mut self, samples: &mut [f32; BLOCK_SIZE], params: &DelayParams) {
        let target_wet = if params.enabled {
            params.mix.clamp(0.0, 1.0)
        } else {
            0.0
        };

        if target_wet < 0.001 && self.wet_smooth < 0.001 {
            self.wet_smooth = 0.0;
            return;
        }

        let buf_len = self.buf.len();
        let delay_samples = ((params.delay_ms.clamp(20.0, 600.0) * 0.001) * SAMPLE_RATE)
            .round()
            .clamp(1.0, MAX_ECHO_SAMPLES as f32) as usize;
        let feedback = params.feedback.clamp(0.0, 0.82);

        // One-pole lowpass coefficient for analog-style darkened repeats
        let cutoff = params.tone_hz.clamp(800.0, 12_000.0);
        let alpha = (2.0 * PI * cutoff / SAMPLE_RATE).clamp(0.05, 0.99);
        let ramp = 1.0 / (0.012 * SAMPLE_RATE);

        for s in samples.iter_mut() {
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
            let read_idx = (self.write_idx + buf_len - delay_samples) % buf_len;
            let delayed = self.buf[read_idx];

            // Warm lowpass inside feedback loop
            self.lp_state += alpha * (delayed - self.lp_state);
            if self.lp_state.abs() < 1.0e-15 {
                self.lp_state = 0.0;
            }

            let next = (dry + self.lp_state * feedback).clamp(-1.5, 1.5);
            self.buf[self.write_idx] = if next.is_finite() { next } else { 0.0 };
            self.write_idx = (self.write_idx + 1) % buf_len;

            *s = dry + delayed * self.wet_smooth;
        }
    }
}
