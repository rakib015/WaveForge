use nnnoiseless::DenoiseState;

use super::params::{DenoiseParams, BLOCK_SIZE};

/// Pure-Rust RNNoise wrapper using `nnnoiseless`.
/// IMPORTANT: `nnnoiseless` expects 16-bit PCM-scaled floats `[-32768.0, 32768.0]`.
pub struct AiDenoiser {
    state: Box<DenoiseState<'static>>,
    input_buf: [f32; BLOCK_SIZE],
    output_buf: [f32; BLOCK_SIZE],
    last_vad: f32,
}

impl AiDenoiser {
    pub fn new() -> Self {
        Self {
            state: DenoiseState::new(),
            input_buf: [0.0; BLOCK_SIZE],
            output_buf: [0.0; BLOCK_SIZE],
            last_vad: 0.0,
        }
    }

    /// Processes a 480-sample @ 48 kHz mono frame in place.
    /// Returns the Voice Activity Detection probability (0.0..=1.0).
    pub fn process_block(&mut self, samples: &mut [f32; BLOCK_SIZE], params: &DenoiseParams) -> f32 {
        // Scale [-1.0, 1.0] -> [-32768.0, 32768.0] for RNNoise
        for i in 0..BLOCK_SIZE {
            self.input_buf[i] = (samples[i] * 32_768.0).clamp(-32_768.0, 32_767.0);
        }

        let vad = self.state.process_frame(&mut self.output_buf, &self.input_buf);
        self.last_vad = vad.clamp(0.0, 1.0);

        if params.enabled && params.strength > 0.001 {
            let wet = params.strength.clamp(0.0, 1.0);
            let dry = 1.0 - wet;
            const INV_SCALE: f32 = 1.0 / 32_768.0;
            for i in 0..BLOCK_SIZE {
                let denoised = self.output_buf[i] * INV_SCALE;
                samples[i] = samples[i] * dry + denoised * wet;
            }
        }

        self.last_vad
    }

    pub fn last_vad(&self) -> f32 {
        self.last_vad
    }
}
