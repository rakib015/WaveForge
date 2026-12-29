mod audio;
mod config;
mod dsp;
mod server;
mod tray;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};

use directories::ProjectDirs;
use tokio::net::TcpListener;

use audio::AudioEngineHandle;
use config::load_config;
use server::{build_router, AppState};

struct CliArgs {
    port: u16,
    no_browser: bool,
    no_tray: bool,
}

fn parse_args() -> CliArgs {
    let mut args = CliArgs {
        port: 17845,
        no_browser: false,
        no_tray: false,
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
            _ => {}
        }
    }
    args
}

pub fn launch_ui_window(url: &str) {
    let edge_candidates = [
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
    ];

    let profile_dir: PathBuf = ProjectDirs::from("com", "WaveForge", "WaveForge")
        .map(|p| p.data_local_dir().join("ui-profile"))
        .unwrap_or_else(|| PathBuf::from("waveforge-ui-profile"));
    let _ = std::fs::create_dir_all(&profile_dir);

    for edge in edge_candidates {
        if PathBuf::from(edge).exists() {
            let res = Command::new(edge)
                .arg(format!("--app={url}"))
                .arg("--window-size=1320,860")
                .arg(format!("--user-data-dir={}", profile_dir.display()))
                .arg("--no-first-run")
                .arg("--no-default-browser-check")
                .spawn();
            if res.is_ok() {
                return;
            }
        }
    }

    let _ = open::that(url);
}

fn main() {
    let cli = parse_args();
    let cfg = load_config();
    let engine = AudioEngineHandle::start(
        cfg.params.clone(),
        cfg.routing.clone(),
        cfg.soundboard_config.clone(),
        cfg.soundboard_pads.clone(),
    );
    let config_arc = Arc::new(Mutex::new(cfg));

    let state = AppState {
        engine: engine.clone(),
        config: Arc::clone(&config_arc),
    };

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("failed to start Tokio runtime");

    let (port_tx, port_rx) = std::sync::mpsc::channel::<u16>();
    let preferred_port = cli.port;

    let router_state = state.clone();
    std::thread::Builder::new()
        .name("waveforge-http".to_string())
        .spawn(move || {
            rt.block_on(async move {
                let app = build_router(router_state);
                let addr = SocketAddr::from(([127, 0, 0, 1], preferred_port));
                let listener = match TcpListener::bind(addr).await {
                    Ok(l) => l,
                    Err(_) => TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], 0)))
                        .await
                        .expect("failed to bind local HTTP port"),
                };
                let actual_port = listener.local_addr().unwrap().port();
                let _ = port_tx.send(actual_port);
                let _ = axum::serve(listener, app).await;
            });
        })
        .expect("failed to spawn HTTP server thread");

    let actual_port = port_rx.recv().expect("failed to receive bound port");
    let url = format!("http://127.0.0.1:{actual_port}");
    println!("WaveForge Studio running at {url}");

    if !cli.no_browser {
        launch_ui_window(&url);
    }

    if cli.no_tray {
        // Keep running until terminated (useful for headless testing / CLI usage)
        loop {
            std::thread::sleep(std::time::Duration::from_secs(60));
        }
    } else {
        tray::run_tray_loop(url, engine, config_arc);
    }
}
