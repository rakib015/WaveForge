use serde::{Deserialize, Serialize};

use super::params::{lin_to_db, DspParams, BLOCK_SIZE, SAMPLE_RATE};

const NOISE_BLOCKS: usize = 200; // 2.0 s @ 10 ms/block
const SPEECH_BLOCKS: usize = 300; // 3.0 s @ 10 ms/block

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CalibrationStage {
    Idle,
    MeasuringNoise,
    MeasuringSpeech,
    Complete,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalibrationState {
    pub stage: CalibrationStage,
    pub progress: f32, // 0.0..1.0 within full 5s wizard
    pub remaining_seconds: f32,
    pub noise_floor_db: f32,
    pub speech_rms_db: f32,
    pub speech_peak_db: f32,
    pub message: String,
}

impl Default for CalibrationState {
    fn default() -> Self {
        Self {
            stage: CalibrationStage::Idle,
            progress: 0.0,
            remaining_seconds: 0.0,
            noise_floor_db: -90.0,
            speech_rms_db: -90.0,
            speech_peak_db: -90.0,
            message: String::new(),
        }
    }
}

/// 5-second "Auto-Tune My Mic" calibration wizard:
/// - Stage 1 (2 s quiet): measures ambient room noise floor
/// - Stage 2 (3 s speaking): measures speech RMS & peak
/// Returns optimal DSP settings patch tuned specifically to the user's mic & room.
pub struct CalibrationWizard {
    stage: CalibrationStage,
    block_idx: usize,
    noise_sum_sq: f64,
    noise_samples: usize,
    speech_sum_sq: f64,
    speech_samples: usize,
    speech_peak: f32,
    last_noise_db: f32,
    last_speech_rms_db: f32,
    last_speech_peak_db: f32,
    message: String,
}

impl Default for CalibrationWizard {
    fn default() -> Self {
        Self::new()
    }
}

impl CalibrationWizard {
    pub fn new() -> Self {
        Self {
            stage: CalibrationStage::Idle,
            block_idx: 0,
            noise_sum_sq: 0.0,
            noise_samples: 0,
            speech_sum_sq: 0.0,
            speech_samples: 0,
            speech_peak: 0.0,
            last_noise_db: -90.0,
            last_speech_rms_db: -90.0,
            last_speech_peak_db: -90.0,
            message: String::new(),
        }
    }

    pub fn start(&mut self) {
        self.stage = CalibrationStage::MeasuringNoise;
        self.block_idx = 0;
        self.noise_sum_sq = 0.0;
        self.noise_samples = 0;
        self.speech_sum_sq = 0.0;
        self.speech_samples = 0;
        self.speech_peak = 0.0;
        self.last_noise_db = -90.0;
        self.last_speech_rms_db = -90.0;
        self.last_speech_peak_db = -90.0;
        self.message = "Stay quiet for 2 seconds while measuring room noise...".to_string();
    }

    pub fn cancel(&mut self) {
        self.stage = CalibrationStage::Idle;
        self.block_idx = 0;
        self.message.clear();
    }

    pub fn is_active(&self) -> bool {
        matches!(
            self.stage,
            CalibrationStage::MeasuringNoise | CalibrationStage::MeasuringSpeech
        )
    }

    /// Feeds one raw pre-FX 480-sample block.
    /// Returns `Some(updated_params)` on the exact block when calibration finishes.
    pub fn feed_raw_block(
        &mut self,
        raw: &[f32; BLOCK_SIZE],
        base_params: &DspParams,
    ) -> Option<DspParams> {
        let mut block_sq = 0.0_f64;
        let mut block_peak = 0.0_f32;
        for &s in raw {
            block_sq += (s as f64) * (s as f64);
            let a = s.abs();
            if a > block_peak {
                block_peak = a;
            }
        }

        match self.stage {
            CalibrationStage::MeasuringNoise => {
                self.noise_sum_sq += block_sq;
                self.noise_samples += BLOCK_SIZE;
                self.block_idx += 1;
                let rms = (self.noise_sum_sq / self.noise_samples.max(1) as f64).sqrt() as f32;
                self.last_noise_db = lin_to_db(rms);

                if self.block_idx >= NOISE_BLOCKS {
                    self.stage = CalibrationStage::MeasuringSpeech;
                    self.block_idx = 0;
                    self.message =
                        "Now speak normally into your microphone for 3 seconds...".to_string();
                }
                None
            }
            CalibrationStage::MeasuringSpeech => {
                // Only count blocks above quiet threshold to measure actual voice level
                let block_rms = (block_sq / BLOCK_SIZE as f64).sqrt() as f32;
                if block_rms > 0.002 {
                    self.speech_sum_sq += block_sq;
                    self.speech_samples += BLOCK_SIZE;
                    if block_peak > self.speech_peak {
                        self.speech_peak = block_peak;
                    }
                }
                self.block_idx += 1;

                if self.speech_samples > 0 {
                    let srms =
                        (self.speech_sum_sq / self.speech_samples as f64).sqrt() as f32;
                    self.last_speech_rms_db = lin_to_db(srms);
                    self.last_speech_peak_db = lin_to_db(self.speech_peak);
                }

                if self.block_idx >= SPEECH_BLOCKS {
                    let calibrated = compute_calibrated_params(
                        base_params,
                        self.last_noise_db,
                        self.last_speech_rms_db,
                        self.last_speech_peak_db,
                    );
                    self.stage = CalibrationStage::Complete;
                    self.message = format!(
                        "Calibrated! Room floor {:.1} dB • Voice {:.1} dB → Applied Input Trim {:+.1} dB, Gate {:.1} dB, Denoise {}%",
                        self.last_noise_db,
                        self.last_speech_rms_db,
                        calibrated.input_gain_db,
                        calibrated.gate.threshold_db,
                        (calibrated.denoise.strength * 100.0).round() as i32
                    );
                    return Some(calibrated);
                }
                None
            }
            _ => None,
        }
    }

    pub fn state(&self) -> CalibrationState {
        let total = (NOISE_BLOCKS + SPEECH_BLOCKS) as f32;
        let (progress, rem_blocks) = match self.stage {
            CalibrationStage::Idle => (0.0, 0),
            CalibrationStage::MeasuringNoise => (
                self.block_idx as f32 / total,
                (NOISE_BLOCKS - self.block_idx) + SPEECH_BLOCKS,
            ),
            CalibrationStage::MeasuringSpeech => (
                (NOISE_BLOCKS + self.block_idx) as f32 / total,
                SPEECH_BLOCKS.saturating_sub(self.block_idx),
            ),
            CalibrationStage::Complete => (1.0, 0),
        };
        CalibrationState {
            stage: self.stage,
            progress: progress.clamp(0.0, 1.0),
            remaining_seconds: rem_blocks as f32 * (BLOCK_SIZE as f32 / SAMPLE_RATE),
            noise_floor_db: self.last_noise_db,
            speech_rms_db: self.last_speech_rms_db,
            speech_peak_db: self.last_speech_peak_db,
            message: self.message.clone(),
        }
    }
}

/// Computes optimal DSP settings from measured raw noise floor & speech levels.
pub fn compute_calibrated_params(
    base: &DspParams,
    noise_floor_db: f32,
    speech_rms_db: f32,
    speech_peak_db: f32,
) -> DspParams {
    let mut p = base.clone();

    // If speech wasn't clearly detected, keep conservative defaults
    let valid_speech = speech_rms_db > -55.0;
    if valid_speech {
        // Target raw speech RMS around -20 dBFS before compression
        let target_raw_rms = -20.0_f32;
        let desired_trim = (target_raw_rms - speech_rms_db).clamp(-12.0, 18.0);
        // Protect headroom against clipping hot peaks
        let safe_max_trim = (-2.0 - speech_peak_db).clamp(-12.0, 18.0);
        p.input_gain_db = desired_trim.min(safe_max_trim).clamp(-12.0, 18.0);
    }

    // Place noise gate comfortably above post-trim noise floor
    let post_trim_noise = noise_floor_db + p.input_gain_db;
    let gate_thresh = (post_trim_noise + 9.0).clamp(-56.0, -28.0);
    p.gate.enabled = true;
    p.gate.threshold_db = gate_thresh;

    // Scale AI RNNoise aggressiveness to actual room loudness
    let denoise = if noise_floor_db > -45.0 {
        0.92
    } else if noise_floor_db > -55.0 {
        0.78
    } else if noise_floor_db > -65.0 {
        0.60
    } else {
        0.42
    };
    p.denoise.enabled = true;
    p.denoise.strength = denoise;

    // Adapt room de-reverb gently & set compressor + auto-leveler cleanly
    p.voice_focus.enabled = true;
    p.voice_focus.auto_level_enabled = true;
    p.voice_focus.auto_level_target_db = -18.0;
    p.compressor.enabled = true;
    p.compressor.threshold_db = -20.0;
    p.limiter.enabled = true;
    p.limiter.ceiling_db = -1.0;

    p.sanitize();
    p
}
