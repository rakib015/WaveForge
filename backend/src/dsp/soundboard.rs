use std::f32::consts::PI;
use std::fs;
use std::path::PathBuf;

use directories::ProjectDirs;

use super::params::{SoundboardConfig, SoundboardPadInfo, SoundboardPadMeta, BLOCK_SIZE, SAMPLE_RATE};

const MAX_VOICES: usize = 6;
const MAX_CLIP_SAMPLES: usize = (15.0 * SAMPLE_RATE) as usize; // 15s cap per pad

struct PadData {
    id: String,
    name: String,
    color: String,
    hotkey: String,
    volume: f32,
    builtin: bool,
    samples: Vec<f32>,
}

struct ActiveVoice {
    pad_idx: usize,
    pos: usize,
}

pub fn soundboard_dir() -> PathBuf {
    if let Some(proj) = ProjectDirs::from("com", "WaveForge", "WaveForge") {
        let dir = proj.config_dir().join("soundboard");
        let _ = fs::create_dir_all(&dir);
        dir
    } else {
        let dir = PathBuf::from("waveforge-soundboard");
        let _ = fs::create_dir_all(&dir);
        dir
    }
}

/// Built-in polyphonic 12-pad soundboard (8 pro synthesized SFX + 4 custom pads).
/// Mixed post-RNNoise / post-mute so effects stay crisp and work even while mic is muted.
pub struct SoundboardEngine {
    pads: Vec<PadData>,
    voices: Vec<ActiveVoice>,
    pub config: SoundboardConfig,
}

impl SoundboardEngine {
    pub fn new(config: SoundboardConfig, saved_meta: &[SoundboardPadMeta]) -> Self {
        let defaults: Vec<(&str, &str, &str, &str, bool)> = vec![
            ("airhorn", "Airhorn", "#fb7185", "1", true),
            ("censor-beep", "Censor Beep", "#fbbf24", "2", true),
            ("ba-dum-tss", "Ba-Dum-Tss", "#34d399", "3", true),
            ("sad-trombone", "Sad Trombone", "#60a5fa", "4", true),
            ("dramatic-boom", "Dramatic Boom", "#a78bfa", "5", true),
            ("ding", "Ding!", "#22d3ee", "6", true),
            ("buzzer", "Buzzer", "#f97316", "7", true),
            ("level-up", "Level Up", "#10b981", "8", true),
            ("custom-1", "Custom 1", "#38bdf8", "9", false),
            ("custom-2", "Custom 2", "#e879f9", "0", false),
            ("custom-3", "Custom 3", "#facc15", "-", false),
            ("custom-4", "Custom 4", "#94a3b8", "=", false),
        ];

        let dir = soundboard_dir();
        let mut pads = Vec::with_capacity(defaults.len());

        for (id, default_name, default_color, hotkey, builtin) in defaults {
            let meta = saved_meta.iter().find(|m| m.id == id);
            let name = meta
                .map(|m| if m.name.is_empty() { default_name.to_string() } else { m.name.clone() })
                .unwrap_or_else(|| default_name.to_string());
            let color = meta
                .map(|m| if m.color.is_empty() { default_color.to_string() } else { m.color.clone() })
                .unwrap_or_else(|| default_color.to_string());
            let volume = meta.map(|m| m.volume.clamp(0.0, 1.5)).unwrap_or(0.85);

            // Load persisted custom WAV if present
            let wav_path = dir.join(format!("{id}.wav"));
            let custom_samples = fs::read(&wav_path)
                .ok()
                .and_then(|bytes| decode_wav_to_48k_mono(&bytes).ok());

            let samples = if let Some(s) = custom_samples {
                s
            } else if builtin {
                synthesize_builtin(id)
            } else {
                Vec::new()
            };

            pads.push(PadData {
                id: id.to_string(),
                name,
                color,
                hotkey: hotkey.to_string(),
                volume,
                builtin,
                samples,
            });
        }

        Self {
            pads,
            voices: Vec::with_capacity(MAX_VOICES),
            config,
        }
    }

    pub fn trigger(&mut self, id: &str) {
        if let Some(pad_idx) = self.pads.iter().position(|p| p.id == id) {
            if self.pads[pad_idx].samples.is_empty() {
                return;
            }
            // Restart same pad if already playing or drop oldest voice when full
            self.voices.retain(|v| v.pad_idx != pad_idx);
            if self.voices.len() >= MAX_VOICES {
                self.voices.remove(0);
            }
            self.voices.push(ActiveVoice { pad_idx, pos: 0 });
        }
    }

    pub fn stop_all(&mut self) {
        self.voices.clear();
    }

    pub fn set_config(&mut self, mut cfg: SoundboardConfig) {
        cfg.master_volume = cfg.master_volume.clamp(0.0, 1.5);
        self.config = cfg;
    }

    pub fn update_pad(&mut self, id: &str, name: Option<String>, volume: Option<f32>, color: Option<String>) {
        if let Some(pad) = self.pads.iter_mut().find(|p| p.id == id) {
            if let Some(n) = name {
                let t = n.trim();
                if !t.is_empty() {
                    pad.name = t.to_string();
                }
            }
            if let Some(v) = volume {
                pad.volume = v.clamp(0.0, 1.5);
            }
            if let Some(c) = color {
                if !c.trim().is_empty() {
                    pad.color = c.trim().to_string();
                }
            }
        }
    }

    pub fn set_pad_wav(&mut self, id: &str, name: Option<String>, wav_bytes: &[u8]) -> Result<(), String> {
        let samples = decode_wav_to_48k_mono(wav_bytes)?;
        let pad_idx = self
            .pads
            .iter()
            .position(|p| p.id == id)
            .ok_or_else(|| format!("Pad not found: {id}"))?;

        let dir = soundboard_dir();
        let wav_path = dir.join(format!("{id}.wav"));
        let encoded = encode_48k_mono_wav(&samples);
        let _ = fs::write(&wav_path, encoded);

        self.voices.retain(|v| v.pad_idx != pad_idx);
        let pad = &mut self.pads[pad_idx];
        pad.samples = samples;
        if let Some(n) = name {
            let trimmed = n.trim();
            if !trimmed.is_empty() {
                pad.name = trimmed.to_string();
            }
        }
        Ok(())
    }

    pub fn clear_pad_audio(&mut self, id: &str) {
        if let Some(pad_idx) = self.pads.iter().position(|p| p.id == id) {
            let dir = soundboard_dir();
            let _ = fs::remove_file(dir.join(format!("{id}.wav")));
            self.voices.retain(|v| v.pad_idx != pad_idx);
            let pad = &mut self.pads[pad_idx];
            if pad.builtin {
                pad.samples = synthesize_builtin(&pad.id);
            } else {
                pad.samples.clear();
            }
        }
    }

    pub fn pad_infos(&self) -> Vec<SoundboardPadInfo> {
        self.pads
            .iter()
            .map(|p| SoundboardPadInfo {
                id: p.id.clone(),
                name: p.name.clone(),
                color: p.color.clone(),
                hotkey: p.hotkey.clone(),
                volume: p.volume,
                builtin: p.builtin,
                duration_seconds: p.samples.len() as f32 / SAMPLE_RATE,
                has_audio: !p.samples.is_empty(),
            })
            .collect()
    }

    /// Mixes all active soundboard voices into `out` and returns IDs of currently playing pads.
    pub fn render_block(&mut self, out: &mut [f32; BLOCK_SIZE]) -> Vec<String> {
        out.fill(0.0);
        if self.voices.is_empty() {
            return Vec::new();
        }

        let master = self.config.master_volume.clamp(0.0, 1.5);
        let mut active_ids = Vec::with_capacity(self.voices.len());

        let mut i = 0;
        while i < self.voices.len() {
            let pad_idx = self.voices[i].pad_idx;
            let mut pos = self.voices[i].pos;
            let pad = &self.pads[pad_idx];
            let gain = pad.volume * master;
            let len = pad.samples.len();

            for slot in out.iter_mut() {
                if pos >= len {
                    break;
                }
                *slot += pad.samples[pos] * gain;
                pos += 1;
            }

            if pos >= len {
                self.voices.swap_remove(i);
            } else {
                self.voices[i].pos = pos;
                active_ids.push(pad.id.clone());
                i += 1;
            }
        }

        // Gentle soft-clip protection if multiple SFX stack
        for s in out.iter_mut() {
            if s.abs() > 0.95 {
                *s = s.tanh();
            }
        }

        active_ids
    }
}

/// Pure-Rust 16-bit PCM WAV decoder (supports mono/stereo and resamples to 48 kHz mono).
pub fn decode_wav_to_48k_mono(bytes: &[u8]) -> Result<Vec<f32>, String> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("Invalid WAV header".to_string());
    }

    let mut pos = 12usize;
    let mut audio_format = 1u16;
    let mut channels = 1u16;
    let mut src_rate = 48_000u32;
    let mut bits_per_sample = 16u16;
    let mut data_slice: Option<&[u8]> = None;

    while pos + 8 <= bytes.len() {
        let chunk_id = &bytes[pos..pos + 4];
        let chunk_size = u32::from_le_bytes([
            bytes[pos + 4],
            bytes[pos + 5],
            bytes[pos + 6],
            bytes[pos + 7],
        ]) as usize;
        let body_start = pos + 8;
        let body_end = body_start.saturating_add(chunk_size).min(bytes.len());

        if chunk_id == b"fmt " && body_end - body_start >= 16 {
            audio_format = u16::from_le_bytes([bytes[body_start], bytes[body_start + 1]]);
            channels = u16::from_le_bytes([bytes[body_start + 2], bytes[body_start + 3]]);
            src_rate = u32::from_le_bytes([
                bytes[body_start + 4],
                bytes[body_start + 5],
                bytes[body_start + 6],
                bytes[body_start + 7],
            ]);
            bits_per_sample = u16::from_le_bytes([bytes[body_start + 14], bytes[body_start + 15]]);
        } else if chunk_id == b"data" {
            data_slice = Some(&bytes[body_start..body_end]);
        }

        // Chunks are word-aligned
        pos = body_end + (chunk_size & 1);
    }

    let data = data_slice.ok_or_else(|| "WAV missing data chunk".to_string())?;
    let ch = channels.max(1) as usize;
    let mut mono = Vec::new();

    match (audio_format, bits_per_sample) {
        (1, 16) => {
            let frame_bytes = ch * 2;
            let frames = data.len() / frame_bytes;
            mono.reserve(frames);
            for f in 0..frames {
                let mut sum = 0.0_f32;
                for c in 0..ch {
                    let off = f * frame_bytes + c * 2;
                    let sample = i16::from_le_bytes([data[off], data[off + 1]]);
                    sum += sample as f32 / 32_768.0;
                }
                mono.push(sum / ch as f32);
            }
        }
        (3, 32) => {
            let frame_bytes = ch * 4;
            let frames = data.len() / frame_bytes;
            mono.reserve(frames);
            for f in 0..frames {
                let mut sum = 0.0_f32;
                for c in 0..ch {
                    let off = f * frame_bytes + c * 4;
                    let sample = f32::from_le_bytes([
                        data[off],
                        data[off + 1],
                        data[off + 2],
                        data[off + 3],
                    ]);
                    sum += if sample.is_finite() { sample } else { 0.0 };
                }
                mono.push((sum / ch as f32).clamp(-1.0, 1.0));
            }
        }
        _ => {
            return Err(format!(
                "Unsupported WAV format ({audio_format}, {bits_per_sample}-bit). Please use 16-bit PCM or 32-bit float."
            ));
        }
    }

    if mono.is_empty() {
        return Err("Audio file is empty".to_string());
    }

    // Linear resample to 48 kHz if needed
    let resampled = if src_rate > 0 && src_rate != 48_000 {
        let ratio = src_rate as f64 / 48_000.0;
        let out_len = ((mono.len() as f64 / ratio).ceil() as usize).min(MAX_CLIP_SAMPLES);
        let mut out = Vec::with_capacity(out_len);
        for i in 0..out_len {
            let src_pos = i as f64 * ratio;
            let i0 = (src_pos.floor() as usize).min(mono.len() - 1);
            let i1 = (i0 + 1).min(mono.len() - 1);
            let frac = (src_pos - i0 as f64) as f32;
            out.push(mono[i0] * (1.0 - frac) + mono[i1] * frac);
        }
        out
    } else {
        mono.truncate(MAX_CLIP_SAMPLES);
        mono
    };

    Ok(resampled)
}

/// Pure-Rust 16-bit PCM 48 kHz mono WAV encoder.
pub fn encode_48k_mono_wav(samples: &[f32]) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let total_size = 36 + data_bytes;
    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&total_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&48_000u32.to_le_bytes());
    out.extend_from_slice(&(48_000u32 * 2).to_le_bytes()); // byte rate
    out.extend_from_slice(&2u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32_767.0) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

/// Simple deterministic PRNG for synthesized snare/cymbal noise.
struct Lcg(u32);
impl Lcg {
    fn next_f32(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.0 >> 8) as f32 / 16_777_215.0) * 2.0 - 1.0
    }
}

fn saw(phase: f32) -> f32 {
    let p = phase.rem_euclid(1.0);
    p * 2.0 - 1.0
}

pub fn synthesize_builtin(id: &str) -> Vec<f32> {
    let sr = SAMPLE_RATE;
    match id {
        "airhorn" => {
            // Classic layered stadium brass airhorn burst (3 quick hits!)
            let len = (1.15 * sr) as usize;
            let mut out = vec![0.0_f32; len];
            let freqs = [440.0_f32, 554.37, 659.25, 880.0];
            let mut phases = [0.0_f32; 4];
            let hits: &[(f32, f32)] = &[(0.0, 0.14), (0.19, 0.33), (0.38, 1.12)];
            for i in 0..len {
                let t = i as f32 / sr;
                let mut env = 0.0_f32;
                for &(s, e) in hits {
                    if t >= s && t <= e {
                        let local = t - s;
                        let dur = e - s;
                        let att = (local / 0.008).min(1.0);
                        let rel = ((dur - local) / 0.06).min(1.0);
                        env = att * rel;
                    }
                }
                let mut sum = 0.0_f32;
                for (k, &f) in freqs.iter().enumerate() {
                    let detune = f * (1.0 + (k as f32 - 1.5) * 0.006);
                    phases[k] += detune / sr;
                    sum += saw(phases[k]) * 0.5 + (2.0 * PI * phases[k]).sin() * 0.5;
                }
                out[i] = (sum * 0.28 * env).tanh();
            }
            out
        }
        "censor-beep" => {
            let len = (0.55 * sr) as usize;
            let mut out = vec![0.0_f32; len];
            for i in 0..len {
                let t = i as f32 / sr;
                let att = (t / 0.005).min(1.0);
                let rel = ((0.55 - t) / 0.015).min(1.0);
                out[i] = (2.0 * PI * 1000.0 * t).sin() * 0.55 * att * rel;
            }
            out
        }
        "ba-dum-tss" => {
            let len = (1.35 * sr) as usize;
            let mut out = vec![0.0_f32; len];
            let mut rng = Lcg(0xBEEF_1234);
            let mut hp_prev = 0.0_f32;
            for i in 0..len {
                let t = i as f32 / sr;
                let mut s = 0.0_f32;
                // Tom 1 ("Ba")
                if (0.0..0.30).contains(&t) {
                    let f = 145.0 * (-t * 4.0).exp() + 72.0;
                    s += (2.0 * PI * f * t).sin() * (-t * 14.0).exp() * 0.8;
                }
                // Snare ("Dum")
                if (0.24..0.60).contains(&t) {
                    let lt = t - 0.24;
                    let tone = (2.0 * PI * 185.0 * lt).sin() * (-lt * 18.0).exp();
                    let n = rng.next_f32() * (-lt * 20.0).exp();
                    s += (tone * 0.55 + n * 0.45) * 0.75;
                }
                // Cymbal ("Tss")
                if t >= 0.48 {
                    let lt = t - 0.48;
                    let raw = rng.next_f32();
                    let hi = raw - hp_prev;
                    hp_prev = raw * 0.92;
                    s += hi * (-lt * 4.5).exp() * 0.35;
                }
                out[i] = s.clamp(-0.95, 0.95);
            }
            out
        }
        "sad-trombone" => {
            let len = (2.15 * sr) as usize;
            let mut out = vec![0.0_f32; len];
            let notes: &[(f32, f32, f32)] = &[
                (0.0, 0.38, 293.66),  // D4
                (0.42, 0.80, 277.18), // C#4
                (0.84, 1.22, 261.63), // C4
                (1.26, 2.12, 246.94), // B3 slide down
            ];
            let mut phase = 0.0_f32;
            for i in 0..len {
                let t = i as f32 / sr;
                let mut s = 0.0_f32;
                for (idx, &(st, en, f0)) in notes.iter().enumerate() {
                    if t >= st && t <= en {
                        let lt = t - st;
                        let dur = en - st;
                        let mut f = f0;
                        if idx == 3 {
                            f *= 1.0 - 0.14 * (lt / dur);
                            f *= 1.0 + 0.02 * (2.0 * PI * 5.5 * lt).sin();
                        }
                        phase += f / sr;
                        let env = (lt / 0.025).min(1.0) * ((dur - lt) / 0.08).min(1.0);
                        s = (saw(phase) * 0.45 + (2.0 * PI * phase).sin() * 0.55) * 0.5 * env;
                    }
                }
                out[i] = s;
            }
            out
        }
        "dramatic-boom" => {
            // Vine-boom style deep sub impact
            let len = (1.6 * sr) as usize;
            let mut out = vec![0.0_f32; len];
            let mut phase = 0.0_f32;
            for i in 0..len {
                let t = i as f32 / sr;
                let f = 105.0 * (-t * 5.5).exp() + 36.0;
                phase += f / sr;
                let env = (t / 0.008).min(1.0) * (-t * 2.2).exp();
                let s = (2.0 * PI * phase).sin() * 0.95 + (4.0 * PI * phase).sin() * 0.25;
                out[i] = (s * 1.4 * env).tanh() * 0.85;
            }
            out
        }
        "ding" => {
            // Crisp bell chime (correct answer / notification)
            let len = (1.25 * sr) as usize;
            let mut out = vec![0.0_f32; len];
            for i in 0..len {
                let t = i as f32 / sr;
                let s = (2.0 * PI * 1046.5 * t).sin() * (-t * 3.8).exp() * 0.65
                    + (2.0 * PI * 2093.0 * t).sin() * (-t * 6.5).exp() * 0.25
                    + (2.0 * PI * 3136.0 * t).sin() * (-t * 9.0).exp() * 0.12;
                out[i] = s * (t / 0.003).min(1.0);
            }
            out
        }
        "buzzer" => {
            // Game-show wrong answer buzzer
            let len = (0.75 * sr) as usize;
            let mut out = vec![0.0_f32; len];
            for i in 0..len {
                let t = i as f32 / sr;
                let env = (t / 0.01).min(1.0) * ((0.75 - t) / 0.05).min(1.0);
                let s = saw(110.0 * t) * 0.55 + saw(146.8 * t) * 0.45;
                out[i] = (s * 0.6 * env).tanh();
            }
            out
        }
        "level-up" => {
            // Bright ascending retro arpeggio chime
            let len = (0.95 * sr) as usize;
            let mut out = vec![0.0_f32; len];
            let notes = [523.25_f32, 659.25, 783.99, 1046.5];
            let mut phase = 0.0_f32;
            for i in 0..len {
                let t = i as f32 / sr;
                let idx = ((t / 0.10) as usize).min(3);
                let lt = t - idx as f32 * 0.10;
                phase += notes[idx] / sr;
                let decay = if idx == 3 { (-lt * 4.5).exp() } else { 1.0 - (lt / 0.10) * 0.2 };
                let env = (lt / 0.005).min(1.0) * decay;
                let sq = if (2.0 * PI * phase).sin() >= 0.0 { 0.35 } else { -0.35 };
                out[i] = ((2.0 * PI * phase).sin() * 0.45 + sq * 0.35) * env;
            }
            out
        }
        _ => Vec::new(),
    }
}
