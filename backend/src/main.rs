mod audio;
mod autostart;
mod config;
mod dsp;
mod paths;
mod server;
mod tray;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use tokio::net::TcpListener;

use audio::AudioEngineHandle;
use config::load_config;
use server::{build_router, AppState};

struct CliArgs {
    port: u16,
    no_browser: bool,
    no_tray: bool,
    local_only: bool,
    portable: bool,
}

fn parse_args() -> CliArgs {
    let mut args = CliArgs {
        port: 17845,
        no_browser: false,
        no_tray: false,
        local_only: false,
        portable: false,
    };

    let mut iter = std::env::args().skip(1);
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--port" => {
                if let Some(val) = iter.next() {
                    if let Ok(p) = val.parse::<u16>() {
                        args.port = p;
                    }
                }
            }
            "--no-browser" => args.no_browser = true,
            "--no-tray" => args.no_tray = true,
            "--local-only" => args.local_only = true,
            "--portable" => args.portable = true,
            _ => {}
        }
    }
    args
}

pub fn launch_ui_window(url: &str) {
    #[cfg(target_os = "windows")]
    {
        use std::process::Command;

        let edge_candidates = [
            r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
            r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        ];

        let profile_dir = paths::ui_profile_dir();

        for edge in edge_candidates {
            if PathBuf::from(edge).exists() {
                let res = Command::new(edge)
                    .arg(format!("--app={url}"))
                    .arg("--window-size=1360,880")
                    .arg(format!("--user-data-dir={}", profile_dir.display()))
                    .arg("--no-first-run")
                    .arg("--no-default-browser-check")
                    .spawn();
                if res.is_ok() {
                    return;
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        let chrome = PathBuf::from("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome");
        if chrome.exists() {
            if Command::new(chrome)
                .arg(format!("--app={url}"))
                .arg("--window-size=1360,880")
                .spawn()
                .is_ok()
            {
                return;
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        use std::process::Command;
        let profile_dir = paths::ui_profile_dir();
        let candidates = [
            "google-chrome",
            "chromium",
            "chromium-browser",
            "microsoft-edge",
            "brave-browser",
        ];
        for bin in candidates {
            if Command::new(bin)
                .arg(format!("--app={url}"))
                .arg("--window-size=1360,880")
                .arg(format!("--user-data-dir={}", profile_dir.display()))
                .arg("--no-first-run")
                .spawn()
                .is_ok()
            {
                return;
            }
        }
    }

    let _ = open::that(url);
}

fn main() {
    let cli = parse_args();
    let app_paths = paths::init(cli.portable);
    if app_paths.portable {
        println!("Portable Mode: ON ({})", app_paths.data_dir.display());
    }
    let cfg = load_config();
    let engine = AudioEngineHandle::start(
        cfg.params.clone(),
        cfg.routing.clone(),
        cfg.soundboard_config.clone(),
        cfg.soundboard_pads.clone(),
        cfg.music_config.clone(),
        cfg.music_track_name.clone(),
    );
    let config_arc = Arc::new(Mutex::new(cfg));

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("failed to start Tokio runtime");

    let (port_tx, port_rx) = std::sync::mpsc::channel::<u16>();
    let preferred_port = cli.port;
    let bind_ip = if cli.local_only {
        [127, 0, 0, 1]
    } else {
        // Bind LAN so Wireless Mobile Stream Deck (phone/tablet QR) can connect
        [0, 0, 0, 0]
    };

    let router_engine = engine.clone();
    let router_cfg = Arc::clone(&config_arc);
    std::thread::Builder::new()
        .name("waveforge-http".to_string())
        .spawn(move || {
            rt.block_on(async move {
                let addr = SocketAddr::from((bind_ip, preferred_port));
                let listener = match TcpListener::bind(addr).await {
                    Ok(l) => l,
                    Err(_) => TcpListener::bind(SocketAddr::from((bind_ip, 0)))
                        .await
                        .expect("failed to bind HTTP port"),
                };
                let actual_port = listener.local_addr().unwrap().port();
                let state = AppState {
                    engine: router_engine,
                    config: router_cfg,
                    port: actual_port,
                };
                let app = build_router(state);
                let _ = port_tx.send(actual_port);
                let _ = axum::serve(listener, app).await;
            });
        })
        .expect("failed to spawn HTTP server thread");

    let actual_port = port_rx.recv().expect("failed to receive bound port");
    let local_url = format!("http://127.0.0.1:{actual_port}");
    println!("WaveForge Studio v1.5.2 running at {local_url}");
    if !cli.local_only {
        if let Ok(ip) = local_ip_address::local_ip() {
            println!("Wireless Stream Deck (Phone/Tablet): http://{ip}:{actual_port}/#deck");
        }
    }

    if !cli.no_browser {
        launch_ui_window(&local_url);
    }

    if cli.no_tray {
        loop {
            std::thread::sleep(std::time::Duration::from_secs(60));
        }
    } else {
        tray::run_tray_loop(local_url, engine, config_arc);
    }
}
