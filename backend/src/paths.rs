use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use directories::{ProjectDirs, UserDirs};

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub portable: bool,
    pub data_dir: PathBuf,
    pub config_file: PathBuf,
    pub soundboard_dir: PathBuf,
    pub music_dir: PathBuf,
    pub recordings_dir: PathBuf,
    pub ui_profile_dir: PathBuf,
}

static APP_PATHS: OnceLock<AppPaths> = OnceLock::new();

/// Resolves application paths for a given executable directory and portable flag.
/// Portable Mode activates when:
/// 1. `force_portable` (`--portable` CLI flag) is true, OR
/// 2. `portable.txt` or `.portable` exists next to the executable, OR
/// 3. `WaveForgeData/` already exists next to the executable.
pub fn resolve_paths(exe_dir: &Path, force_portable: bool) -> AppPaths {
    let has_marker = exe_dir.join("portable.txt").exists()
        || exe_dir.join(".portable").exists()
        || exe_dir.join("WaveForgeData").is_dir();

    if force_portable || has_marker {
        let data_dir = exe_dir.join("WaveForgeData");
        return AppPaths {
            portable: true,
            config_file: data_dir.join("config.json"),
            soundboard_dir: data_dir.join("soundboard"),
            music_dir: data_dir.join("music"),
            recordings_dir: data_dir.join("recordings"),
            ui_profile_dir: data_dir.join("ui-profile"),
            data_dir,
        };
    }

    let (data_dir, ui_profile_dir) = if let Some(proj) = ProjectDirs::from("com", "WaveForge", "WaveForge") {
        (
            proj.config_dir().to_path_buf(),
            proj.data_local_dir().join("ui-profile"),
        )
    } else {
        (
            exe_dir.join("WaveForgeData"),
            exe_dir.join("WaveForgeData").join("ui-profile"),
        )
    };

    let recordings_dir = if let Some(ud) = UserDirs::new() {
        ud.document_dir()
            .unwrap_or_else(|| ud.home_dir())
            .join("WaveForge Recordings")
    } else {
        data_dir.join("recordings")
    };

    AppPaths {
        portable: false,
        config_file: data_dir.join("config.json"),
        soundboard_dir: data_dir.join("soundboard"),
        music_dir: data_dir.join("music"),
        recordings_dir,
        ui_profile_dir,
        data_dir,
    }
}

fn init_from_env(force_portable: bool) -> AppPaths {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));
    let resolved = resolve_paths(&exe_dir, force_portable);
    if resolved.portable {
        let _ = fs::create_dir_all(&resolved.data_dir);
    }
    resolved
}

pub fn init(force_portable: bool) -> &'static AppPaths {
    APP_PATHS.get_or_init(|| init_from_env(force_portable))
}

pub fn get() -> &'static AppPaths {
    APP_PATHS.get_or_init(|| init_from_env(false))
}

pub fn is_portable() -> bool {
    get().portable
}

pub fn data_dir() -> PathBuf {
    let dir = get().data_dir.clone();
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn config_file() -> PathBuf {
    let p = get().config_file.clone();
    if let Some(parent) = p.parent() {
        let _ = fs::create_dir_all(parent);
    }
    p
}

pub fn soundboard_dir() -> PathBuf {
    let dir = get().soundboard_dir.clone();
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn music_dir() -> PathBuf {
    let dir = get().music_dir.clone();
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn recordings_dir() -> PathBuf {
    let dir = get().recordings_dir.clone();
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn ui_profile_dir() -> PathBuf {
    let dir = get().ui_profile_dir.clone();
    let _ = fs::create_dir_all(&dir);
    dir
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portable_mode_flag_and_markers() {
        let base = std::env::temp_dir().join("waveforge_paths_test_portable");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();

        // 1. Flag forces portable mode even with no marker file
        let p_flag = resolve_paths(&base, true);
        assert!(p_flag.portable);
        assert_eq!(p_flag.data_dir, base.join("WaveForgeData"));
        assert_eq!(p_flag.config_file, base.join("WaveForgeData").join("config.json"));
        assert_eq!(p_flag.soundboard_dir, base.join("WaveForgeData").join("soundboard"));
        assert_eq!(p_flag.music_dir, base.join("WaveForgeData").join("music"));
        assert_eq!(p_flag.recordings_dir, base.join("WaveForgeData").join("recordings"));
        assert_eq!(p_flag.ui_profile_dir, base.join("WaveForgeData").join("ui-profile"));

        // 2. portable.txt activates portable mode automatically
        fs::write(base.join("portable.txt"), "WaveForge Portable Mode\n").unwrap();
        let p_txt = resolve_paths(&base, false);
        assert!(p_txt.portable);
        assert_eq!(p_txt.data_dir, base.join("WaveForgeData"));
        let _ = fs::remove_file(base.join("portable.txt"));

        // 3. WaveForgeData/ directory activates portable mode automatically
        fs::create_dir_all(base.join("WaveForgeData")).unwrap();
        let p_dir = resolve_paths(&base, false);
        assert!(p_dir.portable);
        assert_eq!(p_dir.config_file, base.join("WaveForgeData").join("config.json"));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn standard_mode_when_no_markers_or_flag() {
        let base = std::env::temp_dir().join("waveforge_paths_test_standard");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();

        let p = resolve_paths(&base, false);
        assert!(!p.portable);

        let _ = fs::remove_dir_all(&base);
    }
}
