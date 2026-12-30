use std::f32::consts::PI;
use std::fs;
use std::path::PathBuf;

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use super::params::{db_to_lin, lin_to_db, BLOCK_SIZE, SAMPLE_RATE};
use super::soundboard::{decode_wav_to_48k_mono, encode_48k_mono_wav};

const MAX_MUSIC_SAMPLES: usize = (180.0 * SAMPLE_RATE) as usize; // 3 minutes @ 48 kHz

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MusicDeckConfig {
    pub volume: f32, // 0.0..1.5
    pub loop_enabled: bool,
    pub route_to_mic: bool,
    pub route_to_monitor: bool,
    pub ducking_enabled: bool,
    /// Attenuation when mic speech is detected (-24.0 to -3.0 dB)
    pub duck_depth_db: f32,
    /// Time to glide music back up after speech stops (120..1200 ms)
    pub duck_release_ms: f32,
}

impl Default for MusicDeckConfig {
    fn default() -> Self {
        Self {
            volume: 0.35,
            loop_enabled: true,
            route_to_mic: true,
            route_to_monitor: true,
            ducking_enabled: true,
            duck_depth_db: -12.0,
            duck_release_ms: 420.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MusicDeckState {
    pub playing: bool,
    pub track_name: String,
    pub is_custom: bool,
    pub position_seconds: f32,
    pub duration_seconds: f32,
    pub duck_gr_db: f32,
}

impl Default for MusicDeckState {
    fn default() -> Self {
        Self {
            playing: false,
            track_name: "Lo-Fi Ambient Chill (Built-in)".to_string(),
            is_custom: false,
            position_seconds: 0.0,
            duration_seconds: 0.0,
            duck_gr_db: 0.0,
        }
    }
}

pub fn music_dir() -> PathBuf {
    if let Some(proj) = ProjectDirs::from("com", "WaveForge", "WaveForge") {
        let dir = proj.config_dir().join("music");
        let _ = fs::create_dir_all(&dir);
        dir
    } else {
        let dir = PathBuf::from("waveforge-music");
        let _ = fs::create_dir_all(&dir);
        dir
    }
}

/// Background Music / Podcast Bed Deck with real-time Sidechain Auto-Ducking.
/// Built-in synthesized warm Lo-Fi Ambient Chill bed works immediately out of the box!
pub struct MusicDeck {
    samples: Vec<f32>,
    track_name: String,
    is_custom: bool,
    playing: bool,
    pos: usize,
    duck_gain: f32,
    last_duck_gr_db: f32,
    pub config: MusicDeckConfig,
}

impl MusicDeck {
    pub fn new(config: MusicDeckConfig, saved_name: Option<String>) -> Self {
        let bed_path = music_dir().join("bed.wav");
        if let Ok(bytes) = fs::read(&bed_path) {
            if let Ok(decoded) = decode_wav_to_48k_mono(&bytes) {
                let mut truncated = decoded;
                truncated.truncate(MAX_MUSIC_SAMPLES);
                return Self {
                    samples: truncated,
                    track_name: saved_name.unwrap_or_else(|| "Custom Music Bed".to_string()),
                    is_custom: true,
                    playing: false,
                    pos: 0,
                    duck_gain: 1.0,
                    last_duck_gr_db: 0.0,
                    config,
                };
            }
        }

        Self {
            samples: synthesize_lofi_chill_bed(),
            track_name: "Lo-Fi Ambient Chill (Built-in)".to_string(),
            is_custom: false,
            playing: false,
            pos: 0,
            duck_gain: 1.0,
            last_duck_gr_db: 0.0,
            config,
        }
    }

    pub fn play(&mut self) {
        if !self.samples.is_empty() {
            self.playing = true;
        }
    }

    pub fn pause(&mut self) {
        self.playing = false;
    }

    pub fn set_config(&mut self, mut cfg: MusicDeckConfig) {
        cfg.volume = cfg.volume.clamp(0.0, 1.5);
        cfg.duck_depth_db = cfg.duck_depth_db.clamp(-24.0, -3.0);
        cfg.duck_release_ms = cfg.duck_release_ms.clamp(120.0, 1200.0);
        self.config = cfg;
    }

    pub fn set_custom_wav(&mut self, name: String, wav_bytes: &[u8]) -> Result<String, String> {
        let mut samples = decode_wav_to_48k_mono(wav_bytes)?;
        samples.truncate(MAX_MUSIC_SAMPLES);
        let dir = music_dir();
        let _ = fs::write(dir.join("bed.wav"), encode_48k_mono_wav(&samples));
        let clean_name = if name.trim().is_empty() {
            "Custom Music Bed".to_string()
        } else {
            name.trim().to_string()
        };
        self.samples = samples;
        self.track_name = clean_name.clone();
        self.is_custom = true;
        self.pos = 0;
        Ok(clean_name)
    }

    pub fn restore_builtin(&mut self) {
        let _ = fs::remove_file(music_dir().join("bed.wav"));
        self.samples = synthesize_lofi_chill_bed();
        self.track_name = "Lo-Fi Ambient Chill (Built-in)".to_string();
        self.is_custom = false;
        self.pos = 0;
    }

    pub fn state(&self) -> MusicDeckState {
        MusicDeckState {
            playing: self.playing,
            track_name: self.track_name.clone(),
            is_custom: self.is_custom,
            position_seconds: self.pos as f32 / SAMPLE_RATE,
            duration_seconds: self.samples.len() as f32 / SAMPLE_RATE,
            duck_gr_db: self.last_duck_gr_db,
        }
    }

    /// Renders one 480-sample music block with smooth sidechain auto-ducking.
    pub fn render_block(&mut self, out: &mut [f32; BLOCK_SIZE], speech_active: bool) -> MusicDeckState {
        out.fill(0.0);

        let target_duck = if self.config.ducking_enabled && speech_active {
            db_to_lin(self.config.duck_depth_db.clamp(-24.0, -3.0))
        } else {
            1.0
        };

        let att_coeff = (-1.0 / (0.045 * SAMPLE_RATE)).exp(); // fast smooth 45 ms duck down
        let rel_coeff = (-1.0 / ((self.config.duck_release_ms.max(120.0) * 0.001) * SAMPLE_RATE)).exp();
        let vol = self.config.volume.clamp(0.0, 1.5);
        let len = self.samples.len();

        if !self.playing || len == 0 {
            self.duck_gain += (1.0 - self.duck_gain) * 0.1;
            self.last_duck_gr_db = 0.0;
            return self.state();
        }

        let mut min_duck = 1.0_f32;
        for slot in out.iter_mut() {
            let coeff = if target_duck < self.duck_gain {
                att_coeff
            } else {
                rel_coeff
            };
            self.duck_gain = coeff * self.duck_gain + (1.0 - coeff) * target_duck;
            if self.duck_gain < min_duck {
                min_duck = self.duck_gain;
            }

            if self.pos >= len {
                if self.config.loop_enabled {
                    self.pos = 0;
                } else {
                    self.playing = false;
                    break;
                }
            }

            *slot = self.samples[self.pos] * vol * self.duck_gain;
            self.pos += 1;
        }

        self.last_duck_gr_db = lin_to_db(min_duck).min(0.0);
        self.state()
    }
}

/// Synthesizes a smooth, seamlessly loopable 8-second warm Lo-Fi Rhodes ambient chord progression.
/// Progression: Fmaj7 → Em7 → Dm7 → Cmaj7 (2 seconds each @ 48 kHz)
pub fn synthesize_lofi_chill_bed() -> Vec<f32> {
    let dur = 8.0_f32;
    let len = (dur * SAMPLE_RATE) as usize;
    let mut out = vec![0.0_f32; len];

    let chords: &[[f32; 4]] = &[
        [174.61, 220.00, 261.63, 329.63], // Fmaj7
        [164.81, 196.00, 246.94, 293.66], // Em7
        [146.83, 174.61, 220.00, 261.63], // Dm7
        [130.81, 164.81, 196.00, 246.94], // Cmaj7
    ];

    // Gentle low-pass state for warm vintage Rhodes texture
    let mut lp = 0.0_f32;
    let alpha = 0.085_f32;

    for i in 0..len {
        let t = i as f32 / SAMPLE_RATE;
        let chord_idx = ((t / 2.0) as usize).min(3);
        let lt = t - (chord_idx as f32 * 2.0);
        let chord = chords[chord_idx];

        // Smooth crossfade envelope per chord (loops cleanly at 8.0s)
        let att = (lt / 0.14).min(1.0);
        let rel = ((2.0 - lt) / 0.25).min(1.0);
        let env = att * rel * (0.85 + 0.15 * (-lt * 0.9).exp());

        // Gentle chorus/vibrato shimmer
        let vib = 1.0 + 0.0022 * (2.0 * PI * 1.4 * t).sin();

        let mut sum = 0.0_f32;
        for (k, &f) in chord.iter().enumerate() {
            let phase = 2.0 * PI * f * vib * t;
            // Warm fundamental + subtle 2nd harmonic
            let voice = phase.sin() * 0.72 + (2.0 * phase).sin() * 0.16;
            let weight = if k == 0 { 1.15 } else { 0.85 };
            sum += voice * weight;
        }

        // Soft sub bass heartbeat
        let bass = (2.0 * PI * (chord[0] * 0.5) * t).sin() * 0.35;
        let raw = (sum * 0.16 + bass * 0.18) * env;

        lp += alpha * (raw - lp);
        out[i] = lp.clamp(-0.65, 0.65);
    }

    out
}
