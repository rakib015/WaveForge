use std::f32::consts::PI;
use std::sync::Arc;

use rustfft::{num_complex::Complex, Fft, FftPlanner};

use super::params::{SAMPLE_RATE, SPECTRUM_BINS};

const FFT_SIZE: usize = 2048;

pub struct SpectrumAnalyzer {
    fft: Arc<dyn Fft<f32>>,
    window: Vec<f32>,
    ring: Vec<f32>,
    ring_pos: usize,
    scratch: Vec<Complex<f32>>,
    buffer: Vec<Complex<f32>>,
    bin_ranges: Vec<(usize, usize)>,
    smoothed_db: [f32; SPECTRUM_BINS],
}

impl SpectrumAnalyzer {
    pub fn new() -> Self {
        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(FFT_SIZE);

        // Hann window
        let window: Vec<f32> = (0..FFT_SIZE)
            .map(|i| 0.5 * (1.0 - (2.0 * PI * i as f32 / (FFT_SIZE - 1) as f32).cos()))
            .collect();

        // Precompute log-spaced frequency bin ranges from 20 Hz to 20,000 Hz
        let f_min = 20.0_f32;
        let f_max = 20_000.0_f32;
        let bin_hz = SAMPLE_RATE / FFT_SIZE as f32;
        let max_bin = FFT_SIZE / 2 - 1;

        let mut bin_ranges = Vec::with_capacity(SPECTRUM_BINS);
        for i in 0..SPECTRUM_BINS {
            let t0 = i as f32 / SPECTRUM_BINS as f32;
            let t1 = (i + 1) as f32 / SPECTRUM_BINS as f32;
            let hz0 = f_min * (f_max / f_min).powf(t0);
            let hz1 = f_min * (f_max / f_min).powf(t1);
            let b0 = ((hz0 / bin_hz).floor() as usize).clamp(1, max_bin);
            let b1 = ((hz1 / bin_hz).ceil() as usize).clamp(b0 + 1, max_bin + 1);
            bin_ranges.push((b0, b1));
        }

        Self {
            fft,
            window,
            ring: vec![0.0; FFT_SIZE],
            ring_pos: 0,
            scratch: vec![Complex::new(0.0, 0.0); FFT_SIZE],
            buffer: vec![Complex::new(0.0, 0.0); FFT_SIZE],
            bin_ranges,
            smoothed_db: [-90.0; SPECTRUM_BINS],
        }
    }

    pub fn push_samples(&mut self, samples: &[f32]) {
        for &s in samples {
            self.ring[self.ring_pos] = s;
            self.ring_pos += 1;
            if self.ring_pos >= FFT_SIZE {
                self.ring_pos = 0;
            }
        }
    }

    pub fn compute(&mut self) -> Vec<f32> {
        let mut idx = self.ring_pos;
        for i in 0..FFT_SIZE {
            self.buffer[i] = Complex::new(self.ring[idx] * self.window[i], 0.0);
            idx += 1;
            if idx >= FFT_SIZE {
                idx = 0;
            }
        }

        self.fft.process_with_scratch(&mut self.buffer, &mut self.scratch);

        // Compensate for Hann window coherent gain (~0.5)
        let norm = 2.0 / (FFT_SIZE as f32 * 0.5);

        for (i, &(b0, b1)) in self.bin_ranges.iter().enumerate() {
            let mut max_mag = 0.0_f32;
            for b in b0..b1 {
                let c = self.buffer[b];
                let mag = (c.re * c.re + c.im * c.im).sqrt();
                if mag > max_mag {
                    max_mag = mag;
                }
            }
            let db = if max_mag * norm <= 1.0e-5 {
                -90.0
            } else {
                (20.0 * (max_mag * norm).log10()).clamp(-90.0, 6.0)
            };

            // Fast rise, smooth decay
            let prev = self.smoothed_db[i];
            self.smoothed_db[i] = if db > prev {
                prev * 0.35 + db * 0.65
            } else {
                prev * 0.78 + db * 0.22
            };
        }

        self.smoothed_db.to_vec()
    }
}
