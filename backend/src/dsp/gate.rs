use super::params::{db_to_lin, lin_to_db, GateParams, SAMPLE_RATE};

pub struct NoiseGate {
    envelope: f32,
    gain: f32,
    is_open: bool,
    hold_counter: usize,
    last_gr_db: f32,
}

impl Default for NoiseGate {
    fn default() -> Self {
        Self::new()
    }
}

impl NoiseGate {
    pub fn new() -> Self {
        Self {
            envelope: 0.0,
            gain: 1.0,
            is_open: false,
            hold_counter: 0,
            last_gr_db: 0.0,
        }
    }

    pub fn process_block(&mut self, samples: &mut [f32], params: &GateParams) -> (bool, f32) {
        if !params.enabled {
            // Smoothly return gain to unity when disabled
            let smooth = 0.02;
            for s in samples.iter_mut() {
                self.gain += (1.0 - self.gain) * smooth;
                *s *= self.gain;
            }
            self.last_gr_db = 0.0;
            self.is_open = true;
            return (true, 0.0);
        }

        let open_thresh_lin = db_to_lin(params.threshold_db);
        let close_thresh_lin = db_to_lin(params.threshold_db - params.hysteresis_db);
        let floor_lin = db_to_lin(params.range_db);

        let env_attack = (-1.0 / (0.002 * SAMPLE_RATE)).exp();
        let env_release = (-1.0 / (0.060 * SAMPLE_RATE)).exp();

        let gain_attack = (-1.0 / ((params.attack_ms.max(0.5) * 0.001) * SAMPLE_RATE)).exp();
        let gain_release = (-1.0 / ((params.release_ms.max(10.0) * 0.001) * SAMPLE_RATE)).exp();
        let hold_samples = ((params.hold_ms.max(0.0) * 0.001) * SAMPLE_RATE) as usize;

        let mut min_gain = 1.0_f32;

        for s in samples.iter_mut() {
            let level = s.abs();
            if level > self.envelope {
                self.envelope = env_attack * self.envelope + (1.0 - env_attack) * level;
            } else {
                self.envelope = env_release * self.envelope + (1.0 - env_release) * level;
            }

            if self.is_open {
                if self.envelope >= close_thresh_lin {
                    self.hold_counter = hold_samples;
                } else if self.hold_counter > 0 {
                    self.hold_counter -= 1;
                } else {
                    self.is_open = false;
                }
            } else if self.envelope >= open_thresh_lin {
                self.is_open = true;
                self.hold_counter = hold_samples;
            }

            let target_gain = if self.is_open { 1.0 } else { floor_lin };
            let coeff = if target_gain > self.gain {
                gain_attack
            } else {
                gain_release
            };
            self.gain = coeff * self.gain + (1.0 - coeff) * target_gain;
            *s *= self.gain;

            if self.gain < min_gain {
                min_gain = self.gain;
            }
        }

        // Gain reduction reported as non-positive dB (e.g., -24.0)
        self.last_gr_db = lin_to_db(min_gain).min(0.0);
        (self.is_open, self.last_gr_db)
    }
}
