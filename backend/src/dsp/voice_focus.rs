use super::biquad::{Biquad, BiquadKind};
use super::params::{db_to_lin, lin_to_db, VoiceFocusParams, BLOCK_SIZE, SAMPLE_RATE};

/// Free local equivalent of Elgato Voice Focus ($49.99):
/// - Dual-envelope Room De-Reverb / Echo Suppressor
/// - High-frequency harmonic Clarity exciter + Low-end Warmth proximity filter
/// - VAD-gated Broadcast Auto-Leveler (AGC)
pub struct VoiceFocusPro {
    // De-reverb envelopes
    fast_env: f32,
    slow_env: f32,
    dereverb_gain: f32,

    // Clarity exciter (extract highs -> gentle harmonic saturation -> blend)
    clarity_hp: Biquad,
    warmth_shelf: Biquad,

    // VAD-gated Auto-Leveler
    agc_gain_db: f32,
    agc_rms_env: f32,
}

impl Default for VoiceFocusPro {
    fn default() -> Self {
        Self::new()
    }
}

impl VoiceFocusPro {
    pub fn new() -> Self {
        Self {
            fast_env: 0.0,
            slow_env: 0.0,
            dereverb_gain: 1.0,
            clarity_hp: Biquad::default(),
            warmth_shelf: Biquad::default(),
            agc_gain_db: 0.0,
            agc_rms_env: 0.02,
        }
    }

    /// Processes block in place. Returns `(dereverb_gr_db, auto_level_gain_db)`.
    pub fn process_block(
        &mut self,
        samples: &mut [f32; BLOCK_SIZE],
        params: &VoiceFocusParams,
        vad_prob: f32,
    ) -> (f32, f32) {
        if !params.enabled {
            self.dereverb_gain += (1.0 - self.dereverb_gain) * 0.2;
            self.agc_gain_db *= 0.9;
            return (0.0, self.agc_gain_db);
        }

        let sr = SAMPLE_RATE as f64;
        // 1. Update warmth shelf and clarity high-pass
        let warmth_db = (params.warmth.clamp(0.0, 1.0)) * 5.0; // up to +5 dB gentle body
        self.warmth_shelf
            .update_if_changed(BiquadKind::LowShelf, sr, 130.0, 0.72, warmth_db);
        self.clarity_hp
            .update_if_changed(BiquadKind::HighPass, sr, 2800.0, 0.7071, 0.0);

        let fast_att = (-1.0 / (0.003 * SAMPLE_RATE)).exp();
        let fast_rel = (-1.0 / (0.035 * SAMPLE_RATE)).exp();
        let slow_att = (-1.0 / (0.040 * SAMPLE_RATE)).exp();
        let slow_rel = (-1.0 / (0.380 * SAMPLE_RATE)).exp();
        let gain_smooth = (-1.0 / (0.012 * SAMPLE_RATE)).exp();

        let dereverb_amt = params.dereverb_amount.clamp(0.0, 1.0);
        let clarity_amt = params.clarity.clamp(0.0, 1.0);
        let min_floor = db_to_lin(-18.0 * dereverb_amt);

        let mut min_dereverb_gain = 1.0_f32;
        let mut sum_sq = 0.0_f32;

        for s in samples.iter_mut() {
            let mut x = *s;
            let abs_x = x.abs();

            // Dual-envelope room reflection detector
            if abs_x > self.fast_env {
                self.fast_env = fast_att * self.fast_env + (1.0 - fast_att) * abs_x;
            } else {
                self.fast_env = fast_rel * self.fast_env + (1.0 - fast_rel) * abs_x;
            }
            if abs_x > self.slow_env {
                self.slow_env = slow_att * self.slow_env + (1.0 - slow_att) * abs_x;
            } else {
                self.slow_env = slow_rel * self.slow_env + (1.0 - slow_rel) * abs_x;
            }

            // When direct speech stops, slow_env stays high (diffuse room tail) while fast_env drops.
            // Smoothly pull down the reverb tail without choking active speech!
            let target_gain = if dereverb_amt > 0.01 && self.slow_env > 0.0015 {
                let ratio = (self.fast_env / self.slow_env).clamp(0.0, 1.0);
                // Keep direct transients completely open (ratio >= 0.72 -> 1.0)
                let tail_factor = ((ratio - 0.15) / 0.57).clamp(0.0, 1.0);
                // Stronger attenuation when VAD says not speech
                let vad_boost = if vad_prob > 0.55 { 0.45 } else { 1.0 };
                let reduction = (1.0 - tail_factor) * dereverb_amt * vad_boost;
                (1.0 - reduction).max(min_floor)
            } else {
                1.0
            };

            self.dereverb_gain = gain_smooth * self.dereverb_gain + (1.0 - gain_smooth) * target_gain;
            x *= self.dereverb_gain;
            if self.dereverb_gain < min_dereverb_gain {
                min_dereverb_gain = self.dereverb_gain;
            }

            // Studio Warmth (proximity effect restoration)
            if warmth_db > 0.05 {
                x = self.warmth_shelf.process(x);
            }

            // Studio Clarity (gentle upper-harmonic air exciter)
            if clarity_amt > 0.01 {
                let high = self.clarity_hp.process(x);
                let excited = (high * (1.0 + clarity_amt * 2.2)).tanh();
                x += excited * (clarity_amt * 0.24);
            }

            *s = x;
            sum_sq += x * x;
        }

        // 2. VAD-gated Smart Auto-Leveler (Broadcast AGC)
        if params.auto_level_enabled {
            let block_rms = (sum_sq / BLOCK_SIZE as f32).sqrt();
            // Only ride loudness when speech is actually detected (never boost room silence!)
            if vad_prob > 0.45 && block_rms > db_to_lin(-46.0) {
                self.agc_rms_env = self.agc_rms_env * 0.85 + block_rms * 0.15;
                let cur_db = lin_to_db(self.agc_rms_env);
                let diff = params.auto_level_target_db - cur_db;
                let desired_gain_db = diff.clamp(-10.0, 14.0);
                // Slow musical gain riding (prevents pumping)
                let rate = if desired_gain_db < self.agc_gain_db {
                    0.06 // slightly faster turn-down for shouting
                } else {
                    0.025 // gentle lift for soft speech
                };
                self.agc_gain_db += (desired_gain_db - self.agc_gain_db) * rate;
            }
            let agc_lin = db_to_lin(self.agc_gain_db);
            for s in samples.iter_mut() {
                *s *= agc_lin;
            }
        } else {
            self.agc_gain_db *= 0.92;
            if self.agc_gain_db.abs() < 0.05 {
                self.agc_gain_db = 0.0;
            }
        }

        let dereverb_gr_db = lin_to_db(min_dereverb_gain).min(0.0);
        (dereverb_gr_db, self.agc_gain_db)
    }
}
