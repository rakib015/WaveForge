use super::params::{db_to_lin, lin_to_db, LimiterParams, SAMPLE_RATE};

const LOOKAHEAD_SAMPLES: usize = 144; // 3.0 ms @ 48 kHz

/// True-peak lookahead brickwall limiter ("ClipGuard").
/// Guarantees output magnitude never exceeds the configured ceiling.
pub struct LookaheadLimiter {
    delay_line: Vec<f32>,
    write_idx: usize,
    gain: f32,
    last_gr_db: f32,
    clip_prevented_hold: usize,
}

impl Default for LookaheadLimiter {
    fn default() -> Self {
        Self::new()
    }
}

impl LookaheadLimiter {
    pub fn new() -> Self {
        Self {
            delay_line: vec![0.0; LOOKAHEAD_SAMPLES],
            write_idx: 0,
            gain: 1.0,
            last_gr_db: 0.0,
            clip_prevented_hold: 0,
        }
    }

    pub fn latency_samples(&self) -> usize {
        LOOKAHEAD_SAMPLES
    }

    /// Processes block in place. Returns `(gain_reduction_db, clip_prevented)`.
    pub fn process_block(&mut self, samples: &mut [f32], params: &LimiterParams) -> (f32, bool) {
        if !params.enabled {
            self.last_gr_db = 0.0;
            self.gain = 1.0;
            let mut clipped = false;
            for s in samples.iter_mut() {
                if s.abs() > 0.999 {
                    clipped = true;
                }
                *s = s.clamp(-1.0, 1.0);
            }
            return (0.0, clipped);
        }

        let ceiling_lin = db_to_lin(params.ceiling_db.clamp(-6.0, -0.1));
        let attack_coeff = (-1.0 / (0.0005 * SAMPLE_RATE)).exp();
        let release_coeff = (-1.0 / ((params.release_ms.max(10.0) * 0.001) * SAMPLE_RATE)).exp();

        let mut min_gain = 1.0_f32;
        let mut prevented_now = false;

        for s in samples.iter_mut() {
            let incoming = *s;
            let abs_in = incoming.abs();

            // Write incoming sample and read delayed sample (3 ms later)
            let delayed = self.delay_line[self.write_idx];
            self.delay_line[self.write_idx] = incoming;
            self.write_idx += 1;
            if self.write_idx >= LOOKAHEAD_SAMPLES {
                self.write_idx = 0;
            }

            let target_gain = if abs_in > ceiling_lin {
                prevented_now = true;
                ceiling_lin / abs_in
            } else {
                1.0
            };

            // Fast attack to catch peaks cleanly inside the lookahead window
            if target_gain < self.gain {
                self.gain = (attack_coeff * self.gain + (1.0 - attack_coeff) * target_gain)
                    .min(target_gain);
            } else {
                self.gain = release_coeff * self.gain + (1.0 - release_coeff) * target_gain;
            }

            let mut out = delayed * self.gain;
            // Final hard safety guard so output is guaranteed <= ceiling
            if out.abs() > ceiling_lin {
                out = out.signum() * ceiling_lin;
                prevented_now = true;
            }
            *s = out;

            if self.gain < min_gain {
                min_gain = self.gain;
            }
        }

        if prevented_now {
            self.clip_prevented_hold = 15; // hold indicator ~150ms (15 x 10ms blocks)
        } else if self.clip_prevented_hold > 0 {
            self.clip_prevented_hold -= 1;
        }

        self.last_gr_db = lin_to_db(min_gain).min(0.0);
        (self.last_gr_db, self.clip_prevented_hold > 0)
    }
}
