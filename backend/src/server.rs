use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::body::Bytes;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{header, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use rust_embed::RustEmbed;
use serde::{Deserialize, Serialize};
use tower_http::cors::{Any, CorsLayer};

use crate::audio::{enumerate_devices, AudioEngineHandle, DeviceList};
use crate::autostart;
use crate::config::{all_presets, save_config, AppConfig};
use crate::dsp::music_deck::MusicDeckConfig;
use crate::dsp::params::{
    DspParams, Preset, RoutingConfig, SoundboardConfig, SoundboardPadInfo, SoundboardPadMeta,
    TelemetryFrame,
};
use crate::dsp::wav_recorder::recordings_dir;

#[derive(RustEmbed)]
#[folder = "../frontend/dist"]
struct StaticAssets;

#[derive(Clone)]
pub struct AppState {
    pub engine: AudioEngineHandle,
    pub config: Arc<Mutex<AppConfig>>,
    pub port: u16,
}

#[derive(Serialize)]
struct StateResponse {
    active_preset_id: String,
    params: DspParams,
    routing: RoutingConfig,
    presets: Vec<Preset>,
    devices: DeviceList,
    telemetry: TelemetryFrame,
    soundboard_config: SoundboardConfig,
    soundboard_pads: Vec<SoundboardPadInfo>,
    music_config: MusicDeckConfig,
    autostart_enabled: bool,
    platform: String,
    portable_mode: bool,
    data_dir: String,
}

#[derive(Deserialize)]
struct SavePresetRequest {
    name: String,
    #[serde(default)]
    description: String,
    params: DspParams,
}

#[derive(Deserialize)]
struct PlayRequest {
    mode: String,
}

#[derive(Deserialize)]
struct TriggerRequest {
    id: String,
}

#[derive(Deserialize)]
struct PadAudioQuery {
    name: Option<String>,
}

#[derive(Deserialize)]
struct UpdatePadRequest {
    name: Option<String>,
    volume: Option<f32>,
    color: Option<String>,
}

#[derive(Deserialize)]
struct StudioRecStartRequest {
    #[serde(default = "default_true")]
    dual_track: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Deserialize)]
struct AutostartRequest {
    enabled: bool,
}

fn persist_pad_meta(config: &Arc<Mutex<AppConfig>>, infos: &[SoundboardPadInfo]) {
    if let Ok(mut cfg) = config.lock() {
        cfg.soundboard_pads = infos
            .iter()
            .map(|p| SoundboardPadMeta {
                id: p.id.clone(),
                name: p.name.clone(),
                color: p.color.clone(),
                volume: p.volume,
                has_custom_wav: !p.builtin && p.has_audio,
            })
            .collect();
        let _ = save_config(&cfg);
    }
}

pub fn build_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/api/state", get(get_state))
        .route("/api/devices", get(get_devices))
        .route("/api/network", get(get_network))
        .route("/api/autostart", get(get_autostart).put(set_autostart))
        .route("/api/params", put(update_params))
        .route("/api/routing", put(update_routing))
        .route("/api/lufs/reset", post(reset_lufs))
        .route("/api/calibrate/start", post(calibrate_start))
        .route("/api/calibrate/cancel", post(calibrate_cancel))
        .route("/api/presets", post(save_preset))
        .route("/api/presets/:id", delete(delete_preset))
        .route("/api/presets/:id/apply", post(apply_preset))
        .route("/api/test-record/start", post(test_record_start))
        .route("/api/test-record/stop", post(test_record_stop))
        .route("/api/test-record/play", post(test_record_play))
        .route("/api/studio-record/start", post(studio_record_start))
        .route("/api/studio-record/stop", post(studio_record_stop))
        .route("/api/studio-record/open-folder", post(studio_record_open_folder))
        .route("/api/soundboard/trigger", post(soundboard_trigger))
        .route("/api/soundboard/stop", post(soundboard_stop))
        .route("/api/soundboard/config", put(soundboard_update_config))
        .route("/api/soundboard/pads/:id", put(soundboard_update_pad))
        .route(
            "/api/soundboard/pads/:id/audio",
            post(soundboard_upload_pad_audio).delete(soundboard_clear_pad_audio),
        )
        .route("/api/music/play", post(music_play))
        .route("/api/music/pause", post(music_pause))
        .route("/api/music/config", put(music_update_config))
        .route("/api/music/upload", post(music_upload))
        .route("/api/music/track", delete(music_restore_builtin))
        .route("/api/vbcable/download", post(open_vbcable_download))
        .route("/ws/telemetry", get(ws_telemetry))
        .fallback(static_handler)
        .layer(DefaultBodyLimit::max(30 * 1024 * 1024)) // allow up to 30 MB music bed WAV uploads
        .layer(cors)
        .with_state(state)
}

async fn get_state(State(state): State<AppState>) -> Json<StateResponse> {
    let devices = enumerate_devices();
    let routing = state.engine.get_routing();
    let params = (**state.engine.params.load()).clone();
    let telemetry = state.engine.telemetry_rx.borrow().clone();
    let soundboard_config = state.engine.get_soundboard_config();
    let soundboard_pads = state.engine.get_soundboard_pads();
    let music_config = state.engine.get_music_config();
    let (active_preset_id, presets) = {
        let cfg = state.config.lock().unwrap();
        (cfg.active_preset_id.clone(), all_presets(&cfg))
    };

    Json(StateResponse {
        active_preset_id,
        params,
        routing,
        presets,
        devices,
        telemetry,
        soundboard_config,
        soundboard_pads,
        music_config,
        autostart_enabled: autostart::is_enabled(),
        platform: std::env::consts::OS.to_string(),
        portable_mode: crate::paths::is_portable(),
        data_dir: crate::paths::data_dir().display().to_string(),
    })
}

async fn get_devices() -> Json<DeviceList> {
    Json(enumerate_devices())
}

async fn get_network(State(state): State<AppState>) -> Json<serde_json::Value> {
    let lan_ip = local_ip_address::local_ip()
        .map(|ip| ip.to_string())
        .unwrap_or_else(|_| "127.0.0.1".to_string());
    let deck_url = format!("http://{lan_ip}:{}/#deck", state.port);
    Json(serde_json::json!({
        "lan_ip": lan_ip,
        "port": state.port,
        "deck_url": deck_url,
    }))
}

async fn get_autostart() -> Json<serde_json::Value> {
    let portable = crate::paths::is_portable();
    Json(serde_json::json!({
        "enabled": autostart::is_enabled(),
        "supported": cfg!(target_os = "windows") && !portable,
        "portable_mode": portable,
    }))
}

async fn set_autostart(Json(req): Json<AutostartRequest>) -> impl IntoResponse {
    match autostart::set_enabled(req.enabled) {
        Ok(()) => (
            StatusCode::OK,
            Json(serde_json::json!({ "enabled": autostart::is_enabled() })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": e })),
        )
            .into_response(),
    }
}

async fn update_params(
    State(state): State<AppState>,
    Json(mut params): Json<DspParams>,
) -> impl IntoResponse {
    params.sanitize();
    state.engine.update_params(params.clone());

    if let Ok(mut cfg) = state.config.lock() {
        cfg.params = params.clone();
        let _ = save_config(&cfg);
    }

    (StatusCode::OK, Json(params))
}

async fn update_routing(
    State(state): State<AppState>,
    Json(routing): Json<RoutingConfig>,
) -> impl IntoResponse {
    state.engine.apply_routing(routing.clone());

    if let Ok(mut cfg) = state.config.lock() {
        cfg.routing = routing.clone();
        let _ = save_config(&cfg);
    }

    (StatusCode::OK, Json(routing))
}

async fn reset_lufs(State(state): State<AppState>) -> impl IntoResponse {
    state.engine.reset_lufs();
    StatusCode::OK
}

async fn calibrate_start(State(state): State<AppState>) -> impl IntoResponse {
    state.engine.start_calibration();
    StatusCode::OK
}

async fn calibrate_cancel(State(state): State<AppState>) -> impl IntoResponse {
    state.engine.cancel_calibration();
    StatusCode::OK
}

async fn save_preset(
    State(state): State<AppState>,
    Json(mut req): Json<SavePresetRequest>,
) -> impl IntoResponse {
    let trimmed = req.name.trim().to_string();
    if trimmed.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Preset name cannot be empty" })),
        )
            .into_response();
    }
    req.params.sanitize();
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let slug: String = trimmed
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let preset = Preset {
        id: format!("custom-{slug}-{ts}"),
        name: trimmed,
        description: if req.description.trim().is_empty() {
            "Custom user preset".to_string()
        } else {
            req.description.trim().to_string()
        },
        builtin: false,
        params: req.params.clone(),
    };

    state.engine.update_params(req.params);
    let presets = {
        let mut cfg = state.config.lock().unwrap();
        cfg.custom_presets.push(preset.clone());
        cfg.active_preset_id = preset.id.clone();
        cfg.params = preset.params.clone();
        let _ = save_config(&cfg);
        all_presets(&cfg)
    };

    (
        StatusCode::OK,
        Json(serde_json::json!({ "preset": preset, "presets": presets })),
    )
        .into_response()
}

async fn delete_preset(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let (removed, presets) = {
        let mut cfg = state.config.lock().unwrap();
        let before = cfg.custom_presets.len();
        cfg.custom_presets.retain(|p| p.id != id);
        let removed = cfg.custom_presets.len() < before;
        if cfg.active_preset_id == id {
            cfg.active_preset_id = "broadcast-radio".to_string();
        }
        let _ = save_config(&cfg);
        (removed, all_presets(&cfg))
    };

    if removed {
        (StatusCode::OK, Json(serde_json::json!({ "presets": presets }))).into_response()
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "Custom preset not found" })),
        )
            .into_response()
    }
}

async fn apply_preset(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let found = {
        let mut cfg = state.config.lock().unwrap();
        let list = all_presets(&cfg);
        if let Some(p) = list.into_iter().find(|p| p.id == id) {
            cfg.active_preset_id = p.id.clone();
            cfg.params = p.params.clone();
            let _ = save_config(&cfg);
            Some(p)
        } else {
            None
        }
    };

    if let Some(p) = found {
        state.engine.update_params(p.params.clone());
        (StatusCode::OK, Json(p)).into_response()
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "Preset not found" })),
        )
            .into_response()
    }
}

async fn test_record_start(State(state): State<AppState>) -> impl IntoResponse {
    state.engine.start_test_record();
    StatusCode::OK
}

async fn test_record_stop(State(state): State<AppState>) -> impl IntoResponse {
    state.engine.stop_test_record();
    StatusCode::OK
}

async fn test_record_play(
    State(state): State<AppState>,
    Json(req): Json<PlayRequest>,
) -> impl IntoResponse {
    match req.mode.as_str() {
        "processed" => state.engine.play_test_record(true),
        "raw" => state.engine.play_test_record(false),
        _ => state.engine.stop_test_record(),
    }
    StatusCode::OK
}

async fn studio_record_start(
    State(state): State<AppState>,
    req: Option<Json<StudioRecStartRequest>>,
) -> impl IntoResponse {
    let dual = req.map(|j| j.dual_track).unwrap_or(true);
    match state.engine.start_studio_recording(dual) {
        Ok(file) => (
            StatusCode::OK,
            Json(serde_json::json!({ "file": file })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        )
            .into_response(),
    }
}

async fn studio_record_stop(State(state): State<AppState>) -> impl IntoResponse {
    state.engine.stop_studio_recording();
    StatusCode::OK
}

async fn studio_record_open_folder() -> impl IntoResponse {
    let dir = recordings_dir();
    let _ = open::that(&dir);
    (
        StatusCode::OK,
        Json(serde_json::json!({ "path": dir.display().to_string() })),
    )
}

async fn soundboard_trigger(
    State(state): State<AppState>,
    Json(req): Json<TriggerRequest>,
) -> impl IntoResponse {
    state.engine.trigger_soundboard(req.id);
    StatusCode::OK
}

async fn soundboard_stop(State(state): State<AppState>) -> impl IntoResponse {
    state.engine.stop_soundboard();
    StatusCode::OK
}

async fn soundboard_update_config(
    State(state): State<AppState>,
    Json(mut cfg_in): Json<SoundboardConfig>,
) -> impl IntoResponse {
    cfg_in.master_volume = cfg_in.master_volume.clamp(0.0, 1.5);
    state.engine.set_soundboard_config(cfg_in.clone());
    if let Ok(mut cfg) = state.config.lock() {
        cfg.soundboard_config = cfg_in.clone();
        let _ = save_config(&cfg);
    }
    (StatusCode::OK, Json(cfg_in))
}

async fn soundboard_update_pad(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdatePadRequest>,
) -> impl IntoResponse {
    let pads = state
        .engine
        .update_soundboard_pad(id, req.name, req.volume, req.color);
    persist_pad_meta(&state.config, &pads);
    (StatusCode::OK, Json(serde_json::json!({ "pads": pads })))
}

async fn soundboard_upload_pad_audio(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<PadAudioQuery>,
    body: Bytes,
) -> impl IntoResponse {
    match state
        .engine
        .set_soundboard_pad_audio(id, query.name, body.to_vec())
    {
        Ok(pads) => {
            persist_pad_meta(&state.config, &pads);
            (StatusCode::OK, Json(serde_json::json!({ "pads": pads }))).into_response()
        }
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": e })),
        )
            .into_response(),
    }
}

async fn soundboard_clear_pad_audio(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let pads = state.engine.clear_soundboard_pad(id);
    persist_pad_meta(&state.config, &pads);
    (StatusCode::OK, Json(serde_json::json!({ "pads": pads })))
}

async fn music_play(State(state): State<AppState>) -> impl IntoResponse {
    state.engine.music_play();
    StatusCode::OK
}

async fn music_pause(State(state): State<AppState>) -> impl IntoResponse {
    state.engine.music_pause();
    StatusCode::OK
}

async fn music_update_config(
    State(state): State<AppState>,
    Json(mut cfg_in): Json<MusicDeckConfig>,
) -> impl IntoResponse {
    cfg_in.volume = cfg_in.volume.clamp(0.0, 1.5);
    cfg_in.duck_depth_db = cfg_in.duck_depth_db.clamp(-24.0, -3.0);
    cfg_in.duck_release_ms = cfg_in.duck_release_ms.clamp(120.0, 1200.0);
    state.engine.set_music_config(cfg_in.clone());
    if let Ok(mut cfg) = state.config.lock() {
        cfg.music_config = cfg_in.clone();
        let _ = save_config(&cfg);
    }
    (StatusCode::OK, Json(cfg_in))
}

async fn music_upload(
    State(state): State<AppState>,
    Query(query): Query<PadAudioQuery>,
    body: Bytes,
) -> impl IntoResponse {
    let name = query.name.unwrap_or_else(|| "Custom Music Bed".to_string());
    match state.engine.set_music_wav(name, body.to_vec()) {
        Ok(clean) => {
            if let Ok(mut cfg) = state.config.lock() {
                cfg.music_track_name = Some(clean.clone());
                let _ = save_config(&cfg);
            }
            (
                StatusCode::OK,
                Json(serde_json::json!({ "track_name": clean })),
            )
                .into_response()
        }
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": e })),
        )
            .into_response(),
    }
}

async fn music_restore_builtin(State(state): State<AppState>) -> impl IntoResponse {
    state.engine.restore_music_builtin();
    if let Ok(mut cfg) = state.config.lock() {
        cfg.music_track_name = None;
        let _ = save_config(&cfg);
    }
    StatusCode::OK
}

async fn open_vbcable_download() -> impl IntoResponse {
    let url = if cfg!(target_os = "macos") {
        "https://existential.audio/blackhole/"
    } else if cfg!(target_os = "linux") {
        "https://gitlab.freedesktop.org/pipewire/pipewire/-/wikis/Virtual-Devices"
    } else {
        "https://vb-audio.com/Cable/"
    };
    let _ = open::that(url);
    (StatusCode::OK, Json(serde_json::json!({ "url": url })))
}

async fn ws_telemetry(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_telemetry_socket(socket, state))
}

async fn handle_telemetry_socket(mut socket: WebSocket, state: AppState) {
    let mut rx = state.engine.telemetry_rx.clone();

    let initial = rx.borrow().clone();
    if let Ok(json) = serde_json::to_string(&initial) {
        if socket.send(Message::Text(json)).await.is_err() {
            return;
        }
    }

    loop {
        tokio::select! {
            changed = rx.changed() => {
                if changed.is_err() {
                    break;
                }
                let frame = rx.borrow().clone();
                if let Ok(json) = serde_json::to_string(&frame) {
                    if socket.send(Message::Text(json)).await.is_err() {
                        break;
                    }
                }
            }
            msg = socket.recv() => {
                match msg {
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Err(_)) => break,
                    _ => {}
                }
            }
        }
    }
}

async fn static_handler(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    let asset_path = if path.is_empty() { "index.html" } else { path };

    match StaticAssets::get(asset_path) {
        Some(content) => {
            let mime = mime_guess::from_path(asset_path).first_or_octet_stream();
            (
                [(header::CONTENT_TYPE, mime.as_ref().to_string())],
                content.data,
            )
                .into_response()
        }
        None => match StaticAssets::get("index.html") {
            Some(content) => (
                [(header::CONTENT_TYPE, "text/html; charset=utf-8".to_string())],
                content.data,
            )
                .into_response(),
            None => (
                StatusCode::NOT_FOUND,
                "WaveForge UI bundle missing. Run pnpm build inside frontend/.",
            )
                .into_response(),
        },
    }
}
