use super::params::{db_to_lin, lin_to_db, CompressorParams, SAMPLE_RATE};

pub struct Compressor {
    env_db: f32,
    last_gr_db: f32,
}

impl Default for Compressor {
    fn default() -> Self {
        Self::new()
    }
}

impl Compressor {
    pub fn new() -> Self {
        Self {
            env_db: -90.0,
            last_gr_db: 0.0,
        }
    }

    pub fn process_block(&mut self, samples: &mut [f32], params: &CompressorParams) -> f32 {
        if !params.enabled {
            self.last_gr_db = 0.0;
            return 0.0;
        }

        let thresh = params.threshold_db;
        let ratio = params.ratio.max(1.0);
        let knee = params.knee_db.max(0.0);
        let half_knee = knee * 0.5;
        let slope = 1.0 - 1.0 / ratio;

        let makeup_db = if params.auto_makeup {
            // Musical auto-makeup estimate based on threshold and ratio
            ((-thresh * slope) * 0.45).clamp(0.0, 18.0)
        } else {
            params.makeup_db
        };
        let makeup_lin = db_to_lin(makeup_db);

        let attack_coeff = (-1.0 / ((params.attack_ms.max(0.5) * 0.001) * SAMPLE_RATE)).exp();
        let release_coeff = (-1.0 / ((params.release_ms.max(20.0) * 0.001) * SAMPLE_RATE)).exp();

        let mut max_gr_db = 0.0_f32; // most negative

        for s in samples.iter_mut() {
            let level_db = lin_to_db(s.abs());

            // Smooth detector in dB domain
            if level_db > self.env_db {
                self.env_db = attack_coeff * self.env_db + (1.0 - attack_coeff) * level_db;
            } else {
                self.env_db = release_coeff * self.env_db + (1.0 - release_coeff) * level_db;
            }

            let over = self.env_db - thresh;
            let gr_db = if knee > 0.01 && over > -half_knee && over < half_knee {
                let t = over + half_knee;
                -slope * (t * t) / (2.0 * knee)
            } else if over >= half_knee {
                -slope * over
            } else {
                0.0
            };

            if gr_db < max_gr_db {
                max_gr_db = gr_db;
            }

            let gain = db_to_lin(gr_db) * makeup_lin;
            *s *= gain;
        }

        self.last_gr_db = max_gr_db;
        max_gr_db
    }
}
