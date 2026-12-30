#[cfg(target_os = "windows")]
use std::ffi::OsStr;
#[cfg(target_os = "windows")]
use std::os::windows::ffi::OsStrExt;
#[cfg(target_os = "windows")]
use std::ptr;

#[cfg(target_os = "windows")]
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_SZ,
};

#[cfg(target_os = "windows")]
const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
#[cfg(target_os = "windows")]
const APP_VALUE: &str = "WaveForgeStudio";

#[cfg(target_os = "windows")]
fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

#[cfg(target_os = "windows")]
pub fn is_enabled() -> bool {
    if crate::paths::is_portable() {
        return false;
    }
    unsafe {
        let mut hkey: HKEY = ptr::null_mut();
        let key_w = to_wide(RUN_KEY);
        if RegOpenKeyExW(HKEY_CURRENT_USER, key_w.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return false;
        }
        let val_w = to_wide(APP_VALUE);
        let mut data_type: u32 = 0;
        let mut data_size: u32 = 0;
        let status = RegQueryValueExW(
            hkey,
            val_w.as_ptr(),
            ptr::null(),
            &mut data_type,
            ptr::null_mut(),
            &mut data_size,
        );
        RegCloseKey(hkey);
        status == 0 && data_size > 0
    }
}

#[cfg(target_os = "windows")]
pub fn set_enabled(enable: bool) -> Result<(), String> {
    if crate::paths::is_portable() {
        return Err(
            "Autostart is disabled in Portable Mode to keep zero registry footprint.".to_string(),
        );
    }
    unsafe {
        let mut hkey: HKEY = ptr::null_mut();
        let key_w = to_wide(RUN_KEY);
        let open_status = RegOpenKeyExW(HKEY_CURRENT_USER, key_w.as_ptr(), 0, KEY_WRITE, &mut hkey);
        if open_status != 0 {
            return Err(format!("Cannot open Run registry key (code {open_status})"));
        }
        let val_w = to_wide(APP_VALUE);
        let res = if enable {
            let exe = std::env::current_exe()
                .map_err(|e| format!("Cannot resolve exe path: {e}"))?;
            let cmd = format!("\"{}\"", exe.display());
            let data_w = to_wide(&cmd);
            let byte_len = (data_w.len() * 2) as u32;
            RegSetValueExW(
                hkey,
                val_w.as_ptr(),
                0,
                REG_SZ,
                data_w.as_ptr() as *const u8,
                byte_len,
            )
        } else {
            RegDeleteValueW(hkey, val_w.as_ptr())
        };
        RegCloseKey(hkey);
        if enable && res != 0 {
            Err(format!("Failed to write autostart value (code {res})"))
        } else {
            Ok(())
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn is_enabled() -> bool {
    false
}

#[cfg(not(target_os = "windows"))]
pub fn set_enabled(_enable: bool) -> Result<(), String> {
    if cfg!(target_os = "linux") {
        Err("Autostart toggle is Windows-only. On Linux, add a ~/.config/autostart/waveforge.desktop entry or enable WaveForge in your desktop Startup Applications.".to_string())
    } else {
        Err("Autostart toggle is currently supported on Windows only. On macOS, add WaveForge Studio in System Settings → General → Login Items.".to_string())
    }
}
