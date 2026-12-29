use super::biquad::{Biquad, BiquadKind};
use super::params::{lin_to_db, DeEsserParams, SAMPLE_RATE};

/// Split-band dynamic de-esser:
/// Uses a bandpass sidechain centered at `freq_hz` to detect sibilance energy,
/// then attenuates ONLY the sibilant band (preserving voice warmth).
pub struct DeEsser {
    sidechain_bp: Biquad,
    extract_bp: Biquad,
    envelope: f32,
    gain_reduction_db: f32,
}

impl Default for DeEsser {
    fn default() -> Self {
        Self::new()
    }
}

impl DeEsser {
    pub fn new() -> Self {
        Self {
            sidechain_bp: Biquad::default(),
            extract_bp: Biquad::default(),
            envelope: 0.0,
            gain_reduction_db: 0.0,
        }
    }

    pub fn process_block(&mut self, samples: &mut [f32], params: &DeEsserParams) -> f32 {
        if !params.enabled {
            self.gain_reduction_db *= 0.85;
            if self.gain_reduction_db > -0.05 {
                self.gain_reduction_db = 0.0;
            }
            return self.gain_reduction_db;
        }

        let sr = SAMPLE_RATE as f64;
        self.sidechain_bp
            .update_if_changed(BiquadKind::BandPass, sr, params.freq_hz, 2.2, 0.0);
        self.extract_bp
            .update_if_changed(BiquadKind::BandPass, sr, params.freq_hz, 1.8, 0.0);

        let attack_coeff = (-1.0 / (0.0015 * SAMPLE_RATE)).exp();
        let release_coeff = (-1.0 / (0.045 * SAMPLE_RATE)).exp();

        let mut max_gr_db = 0.0_f32; // most negative value

        for s in samples.iter_mut() {
            let x = *s;
            let sibilance_sc = self.sidechain_bp.process(x);
            let sc_abs = sibilance_sc.abs();

            if sc_abs > self.envelope {
                self.envelope = attack_coeff * self.envelope + (1.0 - attack_coeff) * sc_abs;
            } else {
                self.envelope = release_coeff * self.envelope + (1.0 - release_coeff) * sc_abs;
            }

            let env_db = lin_to_db(self.envelope);
            let over_db = (env_db - params.threshold_db).max(0.0);
            // Smooth 4:1 ratio above threshold, clamped by max_reduction_db
            let gr_db = -(over_db * 0.85).min(params.max_reduction_db);

            if gr_db < max_gr_db {
                max_gr_db = gr_db;
            }

            let sib_band = self.extract_bp.process(x);
            if params.listen_sibilance {
                *s = sib_band * 1.5;
            } else if gr_db < -0.05 {
                let target_lin = 10.0_f32.powf(gr_db * 0.05);
                // Subtract the attenuated portion of the sibilant band
                let delta = (1.0 - target_lin) * sib_band;
                *s = x - delta;
            }
        }

        self.gain_reduction_db = max_gr_db;
        max_gr_db
    }
}
