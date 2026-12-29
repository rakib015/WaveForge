use std::sync::{Arc, Mutex};

use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIconBuilder};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, TranslateMessage, MSG,
};

use crate::audio::AudioEngineHandle;
use crate::config::{save_config, AppConfig};
use crate::launch_ui_window;

/// Generates a crisp 32x32 RGBA waveform badge icon programmatically (no external .ico required).
fn create_waveform_icon() -> Icon {
    const W: usize = 32;
    const H: usize = 32;
    let mut rgba = vec![0u8; W * H * 4];

    // Heights of 5 waveform bars centered horizontally
    let bars: &[(usize, usize, usize)] = &[
        (6, 7, 11),
        (10, 12, 19),
        (15, 17, 25),
        (20, 22, 17),
        (24, 26, 12),
    ];

    for y in 0..H {
        for x in 0..W {
            let idx = (y * W + x) * 4;
            let dx = x as f32 - 15.5;
            let dy = y as f32 - 15.5;
            let r = (dx * dx + dy * dy).sqrt();

            if r <= 15.0 {
                // Dark obsidian badge background with subtle cyan border
                let mut bg = [11u8, 14, 20, 255];
                if r >= 13.5 {
                    bg = [34, 211, 238, 255]; // cyan ring
                }

                // Waveform bar foreground (gradient cyan -> emerald)
                for &(bx0, bx1, half_h) in bars {
                    let cy = 15.5_f32;
                    if x >= bx0 && x <= bx1 && (y as f32 - cy).abs() <= (half_h as f32) * 0.5 {
                        let t = x as f32 / W as f32;
                        bg[0] = (34.0 * (1.0 - t) + 52.0 * t) as u8;
                        bg[1] = (211.0 * (1.0 - t) + 211.0 * t) as u8;
                        bg[2] = (238.0 * (1.0 - t) + 153.0 * t) as u8;
                        bg[3] = 255;
                    }
                }

                rgba[idx..idx + 4].copy_from_slice(&bg);
            }
        }
    }

    Icon::from_rgba(rgba, W as u32, H as u32).expect("valid RGBA icon")
}

pub fn run_tray_loop(
    url: String,
    engine: AudioEngineHandle,
    config: Arc<Mutex<AppConfig>>,
) {
    let menu = Menu::new();
    let item_open = MenuItem::new("Open WaveForge Studio", true, None);
    let item_mute = MenuItem::new("Toggle Mute Mic", true, None);
    let item_bypass = MenuItem::new("Toggle A/B Bypass", true, None);
    let item_quit = MenuItem::new("Quit WaveForge", true, None);

    let _ = menu.append(&item_open);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&item_mute);
    let _ = menu.append(&item_bypass);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&item_quit);

    let _tray = match TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("WaveForge Studio — Live Mic DSP")
        .with_icon(create_waveform_icon())
        .build()
    {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Warning: tray icon unavailable ({e}). Running headless.");
            loop {
                std::thread::sleep(std::time::Duration::from_secs(3600));
            }
        }
    };

    let open_id = item_open.id().clone();
    let mute_id = item_mute.id().clone();
    let bypass_id = item_bypass.id().clone();
    let quit_id = item_quit.id().clone();

    let rx = MenuEvent::receiver();

    // Standard Win32 message pump required for tray-icon on Windows
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);

            while let Ok(event) = rx.try_recv() {
                if event.id == open_id {
                    launch_ui_window(&url);
                } else if event.id == mute_id {
                    let updated = engine.toggle_mute();
                    if let Ok(mut cfg) = config.lock() {
                        cfg.params = updated;
                        let _ = save_config(&cfg);
                    }
                } else if event.id == bypass_id {
                    let updated = engine.toggle_bypass();
                    if let Ok(mut cfg) = config.lock() {
                        cfg.params = updated;
                        let _ = save_config(&cfg);
                    }
                } else if event.id == quit_id {
                    engine.shutdown();
                    return;
                }
            }
        }
    }
}
