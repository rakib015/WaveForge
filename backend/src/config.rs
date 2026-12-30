use std::fs;
use std::path::PathBuf;

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::dsp::music_deck::MusicDeckConfig;
use crate::dsp::params::{
    factory_presets, DspParams, Preset, RoutingConfig, SoundboardConfig, SoundboardPadMeta,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub active_preset_id: String,
    pub params: DspParams,
    pub routing: RoutingConfig,
    #[serde(default)]
    pub custom_presets: Vec<Preset>,
    #[serde(default)]
    pub soundboard_config: SoundboardConfig,
    #[serde(default)]
    pub soundboard_pads: Vec<SoundboardPadMeta>,
    #[serde(default)]
    pub music_config: MusicDeckConfig,
    #[serde(default)]
    pub music_track_name: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        let defaults = factory_presets();
        let first = defaults.into_iter().next().expect("factory presets non-empty");
        Self {
            active_preset_id: first.id,
            params: first.params,
            routing: RoutingConfig::default(),
            custom_presets: Vec::new(),
            soundboard_config: SoundboardConfig::default(),
            soundboard_pads: Vec::new(),
            music_config: MusicDeckConfig::default(),
            music_track_name: None,
        }
    }
}

pub fn config_path() -> PathBuf {
    if let Some(proj) = ProjectDirs::from("com", "WaveForge", "WaveForge") {
        let dir = proj.config_dir();
        let _ = fs::create_dir_all(dir);
        dir.join("config.json")
    } else {
        PathBuf::from("waveforge-config.json")
    }
}

pub fn load_config() -> AppConfig {
    let path = config_path();
    if let Ok(content) = fs::read_to_string(&path) {
        if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&content) {
            cfg.params.sanitize();
            for p in &mut cfg.custom_presets {
                p.params.sanitize();
                p.builtin = false;
            }
            return cfg;
        }
    }
    AppConfig::default()
}

pub fn save_config(cfg: &AppConfig) -> Result<(), String> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create config dir failed: {e}"))?;
    }
    let json = serde_json::to_string_pretty(cfg).map_err(|e| format!("serialize failed: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| format!("write tmp config failed: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("rename config failed: {e}"))?;
    Ok(())
}

pub fn all_presets(cfg: &AppConfig) -> Vec<Preset> {
    let mut list = factory_presets();
    list.extend(cfg.custom_presets.iter().cloned());
    list
}
