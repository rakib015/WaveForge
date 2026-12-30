use super::biquad::{Biquad, BiquadCoeffs};
use super::params::{BLOCK_SIZE, SAMPLE_RATE};

const MOMENTARY_BLOCKS: usize = 40; // 40 * 10ms = 400ms
const SHORT_TERM_BLOCKS: usize = 300; // 300 * 10ms = 3.0s
const MAX_INTEGRATED_SAMPLES: usize = 3000; // ring of recent gated energy blocks (~300s)

/// ITU-R BS.1770-4 K-weighted Loudness Meter (LUFS).
/// Computes Momentary (400 ms), Short-Term (3 s), and Integrated LUFS at 48 kHz.
pub struct LufsMeter {
    stage1_shelf: Biquad,
    stage2_hp: Biquad,
    block_powers: [f32; SHORT_TERM_BLOCKS],
    block_idx: usize,
    block_count: usize,

    // Integrated gated power history (using 400ms momentary mean squares)
    integrated_powers: Vec<f32>,
    integrated_sum: f64,
    integrated_count: usize,

    pub momentary_lufs: f32,
    pub short_term_lufs: f32,
    pub integrated_lufs: f32,
}

impl Default for LufsMeter {
    fn default() -> Self {
        Self::new()
    }
}

impl LufsMeter {
    pub fn new() -> Self {
        // Exact ITU-R BS.1770-4 48 kHz K-weighting coefficients:
        // Stage 1: pre-filter high-shelf (+4 dB acoustic head modeling)
        let stage1 = Biquad::new(BiquadCoeffs {
            b0: 1.53512485958697,
            b1: -2.69169618940638,
            b2: 1.19839281085285,
            a1: -1.69065929318241,
            a2: 0.73248077421585,
        });
        // Stage 2: revised low-frequency B-weighting high-pass (RLB)
        let stage2 = Biquad::new(BiquadCoeffs {
            b0: 1.0,
            b1: -2.0,
            b2: 1.0,
            a1: -1.99004745483398,
            a2: 0.99007225036621,
        });

        Self {
            stage1_shelf: stage1,
            stage2_hp: stage2,
            block_powers: [0.0; SHORT_TERM_BLOCKS],
            block_idx: 0,
            block_count: 0,
            integrated_powers: Vec::with_capacity(MAX_INTEGRATED_SAMPLES),
            integrated_sum: 0.0,
            integrated_count: 0,
            momentary_lufs: -70.0,
            short_term_lufs: -70.0,
            integrated_lufs: -70.0,
        }
    }

    pub fn reset(&mut self) {
        self.block_powers.fill(0.0);
        self.block_idx = 0;
        self.block_count = 0;
        self.integrated_powers.clear();
        self.integrated_sum = 0.0;
        self.integrated_count = 0;
        self.momentary_lufs = -70.0;
        self.short_term_lufs = -70.0;
        self.integrated_lufs = -70.0;
    }

    #[inline]
    fn power_to_lufs(mean_sq: f64) -> f32 {
        if mean_sq <= 1.0e-10 {
            -70.0
        } else {
            (-0.691 + 10.0 * mean_sq.log10()).clamp(-70.0, 6.0) as f32
        }
    }

    pub fn process_block(&mut self, samples: &[f32; BLOCK_SIZE]) -> (f32, f32, f32) {
        let mut sum_sq = 0.0_f64;
        for &s in samples.iter() {
            let k = self.stage2_hp.process(self.stage1_shelf.process(s)) as f64;
            sum_sq += k * k;
        }
        let block_ms = (sum_sq / BLOCK_SIZE as f64) as f32;
        self.block_powers[self.block_idx] = block_ms;
        self.block_idx = (self.block_idx + 1) % SHORT_TERM_BLOCKS;
        if self.block_count < SHORT_TERM_BLOCKS {
            self.block_count += 1;
        }

        // Momentary (400 ms = 40 blocks)
        let m_len = self.block_count.min(MOMENTARY_BLOCKS);
        let mut m_sum = 0.0_f64;
        for i in 0..m_len {
            let idx = (self.block_idx + SHORT_TERM_BLOCKS - 1 - i) % SHORT_TERM_BLOCKS;
            m_sum += self.block_powers[idx] as f64;
        }
        let m_ms = if m_len > 0 { m_sum / m_len as f64 } else { 0.0 };
        self.momentary_lufs = Self::power_to_lufs(m_ms);

        // Short-Term (3.0 s = 300 blocks)
        let st_len = self.block_count;
        let mut st_sum = 0.0_f64;
        for i in 0..st_len {
            st_sum += self.block_powers[i] as f64;
        }
        let st_ms = if st_len > 0 { st_sum / st_len as f64 } else { 0.0 };
        self.short_term_lufs = Self::power_to_lufs(st_ms);

        // Integrated loudness: BS.1770 absolute gate at -70 LUFS and relative gate -10 LU
        // Sample every 10 blocks (100 ms) to keep history compact and fast
        if self.block_count >= MOMENTARY_BLOCKS && (self.block_idx % 10 == 0) {
            if self.momentary_lufs > -70.0 {
                let p = m_ms as f32;
                if self.integrated_powers.len() < MAX_INTEGRATED_SAMPLES {
                    self.integrated_powers.push(p);
                } else {
                    self.integrated_powers[self.integrated_count % MAX_INTEGRATED_SAMPLES] = p;
                }
                self.integrated_sum += m_ms;
                self.integrated_count += 1;

                // Relative gate threshold = ungated mean - 10 LU
                let ungated_mean = self.integrated_sum / self.integrated_count as f64;
                let rel_gate_ms = ungated_mean * 0.1; // -10 dB = 0.1x power
                let mut g_sum = 0.0_f64;
                let mut g_cnt = 0usize;
                for &val in &self.integrated_powers {
                    let v = val as f64;
                    if v >= rel_gate_ms {
                        g_sum += v;
                        g_cnt += 1;
                    }
                }
                if g_cnt > 0 {
                    self.integrated_lufs = Self::power_to_lufs(g_sum / g_cnt as f64);
                }
            }
        }

        // Prevent unused warning on SAMPLE_RATE import while documenting 48 kHz calibration
        let _ = SAMPLE_RATE;

        (self.momentary_lufs, self.short_term_lufs, self.integrated_lufs)
    }
}
