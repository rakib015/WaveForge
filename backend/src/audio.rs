use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use arc_swap::ArcSwap;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream, StreamConfig};
use ringbuf::traits::{Consumer, Observer, Producer, Split};
use ringbuf::HeapRb;
use serde::{Deserialize, Serialize};
use tokio::sync::watch;

use crate::dsp::chain::DspChain;
use crate::dsp::params::{
    db_to_lin, DspParams, RoutingConfig, SoundboardConfig, SoundboardPadInfo, SoundboardPadMeta,
    TelemetryFrame, TestRecorderMode, BLOCK_SIZE, SAMPLE_RATE_U32,
};
use crate::dsp::soundboard::SoundboardEngine;

const RING_CAPACITY: usize = SAMPLE_RATE_U32 as usize; // 1s max safety cap
const TARGET_OUT_BUFFER_SAMPLES: usize = BLOCK_SIZE * 3; // 30 ms target
const MAX_OUT_BUFFER_SAMPLES: usize = BLOCK_SIZE * 8; // 80 ms drift trim threshold

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceList {
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    pub default_input: Option<String>,
    pub default_output: Option<String>,
    pub vb_cable_installed: bool,
    pub vb_cable_output_name: Option<String>,
    pub elgato_mic_name: Option<String>,
    pub elgato_headphones_name: Option<String>,
}

enum EngineCommand {
    ApplyRouting(RoutingConfig),
    RecorderStart,
    RecorderStop,
    RecorderPlay { processed: bool },
    SoundboardTrigger(String),
    SoundboardStopAll,
    SoundboardSetConfig(SoundboardConfig),
    SoundboardSetPadAudio {
        id: String,
        name: Option<String>,
        wav_bytes: Vec<u8>,
        reply: mpsc::Sender<Result<Vec<SoundboardPadInfo>, String>>,
    },
    SoundboardUpdatePad {
        id: String,
        name: Option<String>,
        volume: Option<f32>,
        color: Option<String>,
        reply: mpsc::Sender<Vec<SoundboardPadInfo>>,
    },
    SoundboardClearPad {
        id: String,
        reply: mpsc::Sender<Vec<SoundboardPadInfo>>,
    },
    Shutdown,
}

#[derive(Clone)]
pub struct AudioEngineHandle {
    cmd_tx: mpsc::Sender<EngineCommand>,
    pub params: Arc<ArcSwap<DspParams>>,
    pub routing: Arc<Mutex<RoutingConfig>>,
    pub telemetry_rx: watch::Receiver<TelemetryFrame>,
    pub monitor_enabled: Arc<AtomicBool>,
    pub monitor_gain_bits: Arc<AtomicU32>,
    pub soundboard_config: Arc<Mutex<SoundboardConfig>>,
    pub soundboard_pads: Arc<Mutex<Vec<SoundboardPadInfo>>>,
}

impl AudioEngineHandle {
    pub fn start(
        initial_params: DspParams,
        initial_routing: RoutingConfig,
        initial_sb_config: SoundboardConfig,
        initial_sb_meta: Vec<SoundboardPadMeta>,
    ) -> Self {
        let params = Arc::new(ArcSwap::from_pointee(initial_params.sanitized()));
        let monitor_enabled = Arc::new(AtomicBool::new(initial_routing.monitor_enabled));
        let monitor_gain_bits = Arc::new(AtomicU32::new(
            db_to_lin(initial_routing.monitor_gain_db.clamp(-40.0, 12.0)).to_bits(),
        ));
        let last_error = Arc::new(Mutex::new(None));
        let (telemetry_tx, telemetry_rx) = watch::channel(TelemetryFrame::default());
        let (cmd_tx, cmd_rx) = mpsc::channel::<EngineCommand>();

        let resolved_routing = resolve_default_routing(initial_routing);
        let routing_arc = Arc::new(Mutex::new(resolved_routing.clone()));

        let sb_engine = SoundboardEngine::new(initial_sb_config.clone(), &initial_sb_meta);
        let initial_pad_infos = sb_engine.pad_infos();
        let sb_shared = Arc::new(Mutex::new(sb_engine));
        let sb_config_arc = Arc::new(Mutex::new(initial_sb_config));
        let sb_pads_arc = Arc::new(Mutex::new(initial_pad_infos));

        let params_clone = Arc::clone(&params);
        let routing_clone = Arc::clone(&routing_arc);
        let mon_en_clone = Arc::clone(&monitor_enabled);
        let mon_gain_clone = Arc::clone(&monitor_gain_bits);
        let err_clone = Arc::clone(&last_error);
        let sb_clone = Arc::clone(&sb_shared);
        let sb_pads_clone = Arc::clone(&sb_pads_arc);

        thread::Builder::new()
            .name("waveforge-audio-mgr".to_string())
            .spawn(move || {
                run_audio_manager(
                    cmd_rx,
                    params_clone,
                    routing_clone,
                    telemetry_tx,
                    mon_en_clone,
                    mon_gain_clone,
                    err_clone,
                    sb_clone,
                    sb_pads_clone,
                );
            })
            .expect("failed to spawn audio manager thread");

        let handle = Self {
            cmd_tx,
            params,
            routing: routing_arc,
            telemetry_rx,
            monitor_enabled,
            monitor_gain_bits,
            soundboard_config: sb_config_arc,
            soundboard_pads: sb_pads_arc,
        };

        let _ = handle.cmd_tx.send(EngineCommand::ApplyRouting(resolved_routing));
        handle
    }

    pub fn update_params(&self, new_params: DspParams) {
        self.params.store(Arc::new(new_params.sanitized()));
    }

    pub fn toggle_mute(&self) -> DspParams {
        let mut cur = (**self.params.load()).clone();
        cur.mute = !cur.mute;
        self.params.store(Arc::new(cur.clone()));
        cur
    }

    pub fn toggle_bypass(&self) -> DspParams {
        let mut cur = (**self.params.load()).clone();
        cur.bypass = !cur.bypass;
        self.params.store(Arc::new(cur.clone()));
        cur
    }

    pub fn apply_routing(&self, new_routing: RoutingConfig) {
        self.monitor_enabled
            .store(new_routing.monitor_enabled, Ordering::Relaxed);
        self.monitor_gain_bits.store(
            db_to_lin(new_routing.monitor_gain_db.clamp(-40.0, 12.0)).to_bits(),
            Ordering::Relaxed,
        );
        if let Ok(mut guard) = self.routing.lock() {
            *guard = new_routing.clone();
        }
        let _ = self.cmd_tx.send(EngineCommand::ApplyRouting(new_routing));
    }

    pub fn get_routing(&self) -> RoutingConfig {
        self.routing
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub fn start_test_record(&self) {
        let _ = self.cmd_tx.send(EngineCommand::RecorderStart);
    }

    pub fn stop_test_record(&self) {
        let _ = self.cmd_tx.send(EngineCommand::RecorderStop);
    }

    pub fn play_test_record(&self, processed: bool) {
        let _ = self.cmd_tx.send(EngineCommand::RecorderPlay { processed });
    }

    pub fn trigger_soundboard(&self, id: String) {
        let _ = self.cmd_tx.send(EngineCommand::SoundboardTrigger(id));
    }

    pub fn stop_soundboard(&self) {
        let _ = self.cmd_tx.send(EngineCommand::SoundboardStopAll);
    }

    pub fn set_soundboard_config(&self, cfg: SoundboardConfig) {
        if let Ok(mut g) = self.soundboard_config.lock() {
            *g = cfg.clone();
        }
        let _ = self.cmd_tx.send(EngineCommand::SoundboardSetConfig(cfg));
    }

    pub fn get_soundboard_config(&self) -> SoundboardConfig {
        self.soundboard_config
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub fn get_soundboard_pads(&self) -> Vec<SoundboardPadInfo> {
        self.soundboard_pads
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub fn set_soundboard_pad_audio(
        &self,
        id: String,
        name: Option<String>,
        wav_bytes: Vec<u8>,
    ) -> Result<Vec<SoundboardPadInfo>, String> {
        let (tx, rx) = mpsc::channel();
        self.cmd_tx
            .send(EngineCommand::SoundboardSetPadAudio {
                id,
                name,
                wav_bytes,
                reply: tx,
            })
            .map_err(|_| "Audio engine stopped".to_string())?;
        rx.recv().map_err(|_| "Audio engine failed to reply".to_string())?
    }

    pub fn update_soundboard_pad(
        &self,
        id: String,
        name: Option<String>,
        volume: Option<f32>,
        color: Option<String>,
    ) -> Vec<SoundboardPadInfo> {
        let (tx, rx) = mpsc::channel();
        let _ = self.cmd_tx.send(EngineCommand::SoundboardUpdatePad {
            id,
            name,
            volume,
            color,
            reply: tx,
        });
        rx.recv().unwrap_or_else(|_| self.get_soundboard_pads())
    }

    pub fn clear_soundboard_pad(&self, id: String) -> Vec<SoundboardPadInfo> {
        let (tx, rx) = mpsc::channel();
        let _ = self.cmd_tx.send(EngineCommand::SoundboardClearPad { id, reply: tx });
        rx.recv().unwrap_or_else(|_| self.get_soundboard_pads())
    }

    pub fn shutdown(&self) {
        let _ = self.cmd_tx.send(EngineCommand::Shutdown);
    }
}

pub fn enumerate_devices() -> DeviceList {
    let host = cpal::default_host();

    let mut inputs = Vec::new();
    let mut outputs = Vec::new();

    if let Ok(devs) = host.input_devices() {
        for d in devs {
            if let Ok(name) = d.name() {
                if !inputs.contains(&name) {
                    inputs.push(name);
                }
            }
        }
    }

    if let Ok(devs) = host.output_devices() {
        for d in devs {
            if let Ok(name) = d.name() {
                if !outputs.contains(&name) {
                    outputs.push(name);
                }
            }
        }
    }

    let default_input = host.default_input_device().and_then(|d| d.name().ok());
    let default_output = host.default_output_device().and_then(|d| d.name().ok());

    let vb_cable_output_name = outputs
        .iter()
        .find(|n| {
            let l = n.to_lowercase();
            l.contains("cable input") || l.contains("vb-audio") || l.contains("voicemeeter input")
        })
        .cloned();

    let elgato_mic_name = inputs
        .iter()
        .find(|n| {
            let l = n.to_lowercase();
            l.contains("elgato") && l.contains("wave")
        })
        .or_else(|| inputs.iter().find(|n| n.to_lowercase().contains("elgato")))
        .cloned();

    let elgato_headphones_name = outputs
        .iter()
        .find(|n| {
            let l = n.to_lowercase();
            l.contains("headphones") && l.contains("elgato")
        })
        .cloned();

    DeviceList {
        vb_cable_installed: vb_cable_output_name.is_some(),
        inputs,
        outputs,
        default_input,
        default_output,
        vb_cable_output_name,
        elgato_mic_name,
        elgato_headphones_name,
    }
}

pub fn resolve_default_routing(mut cfg: RoutingConfig) -> RoutingConfig {
    let list = enumerate_devices();

    if cfg
        .input_device
        .as_ref()
        .map(|s| !list.inputs.contains(s))
        .unwrap_or(true)
    {
        cfg.input_device = list
            .elgato_mic_name
            .clone()
            .or_else(|| list.default_input.clone());
    }

    if cfg
        .virtual_output_device
        .as_ref()
        .map(|s| !list.outputs.contains(s))
        .unwrap_or(true)
    {
        cfg.virtual_output_device = list.vb_cable_output_name.clone();
    }

    if cfg
        .monitor_output_device
        .as_ref()
        .map(|s| !list.outputs.contains(s))
        .unwrap_or(true)
    {
        cfg.monitor_output_device = list
            .elgato_headphones_name
            .clone()
            .or_else(|| list.default_output.clone());
    }

    cfg
}

struct LinearResampler {
    ratio: f64,
    phase: f64,
    prev: f32,
}

impl LinearResampler {
    fn new(src_rate: u32, dst_rate: u32) -> Self {
        Self {
            ratio: src_rate as f64 / dst_rate as f64,
            phase: 0.0,
            prev: 0.0,
        }
    }

    #[inline]
    fn push_and_emit<F>(&mut self, sample: f32, mut emit: F)
    where
        F: FnMut(f32),
    {
        if (self.ratio - 1.0).abs() < 1e-6 {
            emit(sample);
            self.prev = sample;
            return;
        }
        while self.phase < 1.0 {
            let t = self.phase as f32;
            let interp = self.prev + (sample - self.prev) * t;
            emit(interp);
            self.phase += self.ratio;
        }
        self.phase -= 1.0;
        self.prev = sample;
    }
}

fn find_input_device(name: &str) -> Option<cpal::Device> {
    let host = cpal::default_host();
    host.input_devices()
        .ok()?
        .find(|d| d.name().ok().as_deref() == Some(name))
}

fn find_output_device(name: &str) -> Option<cpal::Device> {
    let host = cpal::default_host();
    host.output_devices()
        .ok()?
        .find(|d| d.name().ok().as_deref() == Some(name))
}

fn build_input_stream(
    device: &cpal::Device,
    mut prod: ringbuf::HeapProd<f32>,
    err_flag: Arc<Mutex<Option<String>>>,
) -> Result<(Stream, u32), String> {
    let default_cfg = device
        .default_input_config()
        .map_err(|e| format!("Failed to read input config: {e}"))?;
    let sample_format = default_cfg.sample_format();
    let cfg: StreamConfig = default_cfg.into();
    let channels = cfg.channels as usize;
    let src_rate = cfg.sample_rate.0;

    let mut resampler = LinearResampler::new(src_rate, SAMPLE_RATE_U32);
    let err_cb_flag = Arc::clone(&err_flag);
    let err_cb = move |err: cpal::StreamError| {
        if let Ok(mut g) = err_cb_flag.lock() {
            *g = Some(format!("Input stream error: {err}"));
        }
    };

    let stream = match sample_format {
        SampleFormat::F32 => device.build_input_stream(
            &cfg,
            move |data: &[f32], _| {
                if channels == 0 {
                    return;
                }
                for frame in data.chunks(channels) {
                    let mut sum = 0.0_f32;
                    for &s in frame {
                        sum += s;
                    }
                    let mono = sum / frame.len() as f32;
                    resampler.push_and_emit(mono, |y| {
                        let _ = prod.try_push(y);
                    });
                }
            },
            err_cb,
            None,
        ),
        SampleFormat::I16 => device.build_input_stream(
            &cfg,
            move |data: &[i16], _| {
                if channels == 0 {
                    return;
                }
                for frame in data.chunks(channels) {
                    let mut sum = 0.0_f32;
                    for &s in frame {
                        sum += s as f32 / 32_768.0;
                    }
                    let mono = sum / frame.len() as f32;
                    resampler.push_and_emit(mono, |y| {
                        let _ = prod.try_push(y);
                    });
                }
            },
            err_cb,
            None,
        ),
        SampleFormat::U16 => device.build_input_stream(
            &cfg,
            move |data: &[u16], _| {
                if channels == 0 {
                    return;
                }
                for frame in data.chunks(channels) {
                    let mut sum = 0.0_f32;
                    for &s in frame {
                        sum += (s as f32 - 32_768.0) / 32_768.0;
                    }
                    let mono = sum / frame.len() as f32;
                    resampler.push_and_emit(mono, |y| {
                        let _ = prod.try_push(y);
                    });
                }
            },
            err_cb,
            None,
        ),
        other => return Err(format!("Unsupported input sample format: {other:?}")),
    }
    .map_err(|e| format!("Failed to build input stream: {e}"))?;

    stream
        .play()
        .map_err(|e| format!("Failed to start input stream: {e}"))?;

    Ok((stream, src_rate))
}

fn build_output_stream(
    device: &cpal::Device,
    mut cons: ringbuf::HeapCons<f32>,
    gain_bits: Option<Arc<AtomicU32>>,
    err_flag: Arc<Mutex<Option<String>>>,
    label: &'static str,
) -> Result<(Stream, u32), String> {
    let default_cfg = device
        .default_output_config()
        .map_err(|e| format!("Failed to read {label} config: {e}"))?;
    let sample_format = default_cfg.sample_format();
    let cfg: StreamConfig = default_cfg.into();
    let channels = cfg.channels as usize;
    let dst_rate = cfg.sample_rate.0;

    let step = SAMPLE_RATE_U32 as f64 / dst_rate as f64;
    let mut frac = 0.0_f64;
    let mut cur_s = 0.0_f32;
    let mut next_s = 0.0_f32;
    let mut initialized = false;

    let pull_sample = move |cons: &mut ringbuf::HeapCons<f32>,
                            frac: &mut f64,
                            cur_s: &mut f32,
                            next_s: &mut f32,
                            init: &mut bool|
     -> f32 {
        if cons.occupied_len() > MAX_OUT_BUFFER_SAMPLES {
            let excess = cons.occupied_len() - TARGET_OUT_BUFFER_SAMPLES;
            for _ in 0..excess.min(256) {
                let _ = cons.try_pop();
            }
        }
        if !*init {
            *cur_s = cons.try_pop().unwrap_or(0.0);
            *next_s = cons.try_pop().unwrap_or(0.0);
            *init = true;
        }
        if (step - 1.0).abs() < 1e-6 {
            return cons.try_pop().unwrap_or(0.0);
        }
        while *frac >= 1.0 {
            *frac -= 1.0;
            *cur_s = *next_s;
            *next_s = cons.try_pop().unwrap_or(0.0);
        }
        let t = *frac as f32;
        let out = *cur_s + (*next_s - *cur_s) * t;
        *frac += step;
        out
    };

    let err_cb_flag = Arc::clone(&err_flag);
    let err_cb = move |err: cpal::StreamError| {
        if let Ok(mut g) = err_cb_flag.lock() {
            *g = Some(format!("{label} stream error: {err}"));
        }
    };

    let stream = match sample_format {
        SampleFormat::F32 => device.build_output_stream(
            &cfg,
            move |data: &mut [f32], _| {
                if channels == 0 {
                    return;
                }
                let gain = gain_bits
                    .as_ref()
                    .map(|g| f32::from_bits(g.load(Ordering::Relaxed)))
                    .unwrap_or(1.0);
                for frame in data.chunks_mut(channels) {
                    let s = pull_sample(&mut cons, &mut frac, &mut cur_s, &mut next_s, &mut initialized);
                    let out = (s * gain).clamp(-1.0, 1.0);
                    for slot in frame.iter_mut() {
                        *slot = out;
                    }
                }
            },
            err_cb,
            None,
        ),
        SampleFormat::I16 => device.build_output_stream(
            &cfg,
            move |data: &mut [i16], _| {
                if channels == 0 {
                    return;
                }
                let gain = gain_bits
                    .as_ref()
                    .map(|g| f32::from_bits(g.load(Ordering::Relaxed)))
                    .unwrap_or(1.0);
                for frame in data.chunks_mut(channels) {
                    let s = pull_sample(&mut cons, &mut frac, &mut cur_s, &mut next_s, &mut initialized);
                    let out = (s * gain).clamp(-1.0, 1.0);
                    let v = (out * 32_767.0) as i16;
                    for slot in frame.iter_mut() {
                        *slot = v;
                    }
                }
            },
            err_cb,
            None,
        ),
        SampleFormat::U16 => device.build_output_stream(
            &cfg,
            move |data: &mut [u16], _| {
                if channels == 0 {
                    return;
                }
                let gain = gain_bits
                    .as_ref()
                    .map(|g| f32::from_bits(g.load(Ordering::Relaxed)))
                    .unwrap_or(1.0);
                for frame in data.chunks_mut(channels) {
                    let s = pull_sample(&mut cons, &mut frac, &mut cur_s, &mut next_s, &mut initialized);
                    let out = (s * gain).clamp(-1.0, 1.0);
                    let v = ((out * 0.5 + 0.5) * 65_535.0) as u16;
                    for slot in frame.iter_mut() {
                        *slot = v;
                    }
                }
            },
            err_cb,
            None,
        ),
        other => return Err(format!("Unsupported {label} sample format: {other:?}")),
    }
    .map_err(|e| format!("Failed to build {label} stream: {e}"))?;

    stream
        .play()
        .map_err(|e| format!("Failed to start {label} stream: {e}"))?;

    Ok((stream, dst_rate))
}

enum DspCommand {
    RecorderStart,
    RecorderStop,
    RecorderPlay { processed: bool },
    StopThread,
}

struct ActivePipeline {
    _in_stream: Option<Stream>,
    _virt_stream: Option<Stream>,
    _mon_stream: Option<Stream>,
    dsp_cmd_tx: mpsc::Sender<DspCommand>,
    dsp_thread: Option<thread::JoinHandle<()>>,
}

impl ActivePipeline {
    fn shutdown(mut self) {
        let _ = self.dsp_cmd_tx.send(DspCommand::StopThread);
        drop(self._in_stream.take());
        drop(self._virt_stream.take());
        drop(self._mon_stream.take());
        if let Some(jh) = self.dsp_thread.take() {
            let _ = jh.join();
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn start_pipeline(
    routing: &RoutingConfig,
    params: Arc<ArcSwap<DspParams>>,
    telemetry_tx: watch::Sender<TelemetryFrame>,
    mon_enabled: Arc<AtomicBool>,
    mon_gain_bits: Arc<AtomicU32>,
    last_error: Arc<Mutex<Option<String>>>,
    soundboard: Arc<Mutex<SoundboardEngine>>,
) -> ActivePipeline {
    if let Ok(mut g) = last_error.lock() {
        *g = None;
    }

    let (in_prod, mut in_cons) = HeapRb::<f32>::new(RING_CAPACITY).split();
    let (mut virt_prod, virt_cons) = HeapRb::<f32>::new(RING_CAPACITY).split();
    let (mut mon_prod, mon_cons) = HeapRb::<f32>::new(RING_CAPACITY).split();

    let mut errors: Vec<String> = Vec::new();
    let mut input_connected = false;
    let mut virt_connected = false;
    let mut mon_connected = false;

    let in_stream = if let Some(ref name) = routing.input_device {
        match find_input_device(name) {
            Some(dev) => match build_input_stream(&dev, in_prod, Arc::clone(&last_error)) {
                Ok((s, _sr)) => {
                    input_connected = true;
                    Some(s)
                }
                Err(e) => {
                    errors.push(e);
                    None
                }
            },
            None => {
                errors.push(format!("Input device not found: {name}"));
                None
            }
        }
    } else {
        None
    };

    let virt_stream = if let Some(ref name) = routing.virtual_output_device {
        match find_output_device(name) {
            Some(dev) => match build_output_stream(
                &dev,
                virt_cons,
                None,
                Arc::clone(&last_error),
                "Virtual mic output",
            ) {
                Ok((s, _sr)) => {
                    virt_connected = true;
                    Some(s)
                }
                Err(e) => {
                    errors.push(e);
                    None
                }
            },
            None => {
                errors.push(format!("Virtual output not found: {name}"));
                None
            }
        }
    } else {
        None
    };

    // IMPORTANT: Keep monitor output stream active even when live mic monitoring is off,
    // so Soundboard clips and 10s A/B test playback are always audible in headphones!
    let mon_stream = if let Some(ref name) = routing.monitor_output_device {
        match find_output_device(name) {
            Some(dev) => match build_output_stream(
                &dev,
                mon_cons,
                Some(Arc::clone(&mon_gain_bits)),
                Arc::clone(&last_error),
                "Monitor output",
            ) {
                Ok((s, _sr)) => {
                    mon_connected = true;
                    Some(s)
                }
                Err(e) => {
                    errors.push(e);
                    None
                }
            },
            None => {
                errors.push(format!("Monitor device not found: {name}"));
                None
            }
        }
    } else {
        None
    };

    if !errors.is_empty() {
        if let Ok(mut g) = last_error.lock() {
            *g = Some(errors.join(" | "));
        }
    }

    let (dsp_cmd_tx, dsp_cmd_rx) = mpsc::channel::<DspCommand>();
    let err_for_dsp = Arc::clone(&last_error);

    let dsp_thread = thread::Builder::new()
        .name("waveforge-dsp-rt".to_string())
        .spawn(move || {
            let mut chain = DspChain::new();
            let mut block = [0.0_f32; BLOCK_SIZE];
            let mut playback_block = [0.0_f32; BLOCK_SIZE];
            let mut sb_block = [0.0_f32; BLOCK_SIZE];
            let mut last_telemetry = Instant::now();
            let mut running = true;

            while running {
                while let Ok(cmd) = dsp_cmd_rx.try_recv() {
                    match cmd {
                        DspCommand::RecorderStart => chain.recorder.start_recording(),
                        DspCommand::RecorderStop => chain.recorder.stop(),
                        DspCommand::RecorderPlay { processed } => chain.recorder.play(processed),
                        DspCommand::StopThread => running = false,
                    }
                }
                if !running {
                    break;
                }

                let mut processed_any = false;
                while in_cons.occupied_len() >= BLOCK_SIZE {
                    for slot in block.iter_mut() {
                        *slot = in_cons.try_pop().unwrap_or(0.0);
                    }

                    let snap = params.load();
                    let block_tel = chain.process_block(&mut block, &snap);

                    // Render polyphonic soundboard block (post-mute & post-RNNoise)
                    let (active_sb_pads, sb_to_mic, sb_to_mon) =
                        if let Ok(mut sb) = soundboard.lock() {
                            let ids = sb.render_block(&mut sb_block);
                            (ids, sb.config.route_to_mic, sb.config.route_to_monitor)
                        } else {
                            sb_block.fill(0.0);
                            (Vec::new(), false, false)
                        };

                    // Virtual mic output = processed mic + soundboard (if route_to_mic)
                    for i in 0..BLOCK_SIZE {
                        let s = block[i] + if sb_to_mic { sb_block[i] } else { 0.0 };
                        let _ = virt_prod.try_push(s.clamp(-0.98, 0.98));
                    }

                    // Monitor output = (A/B playback OR live mic if monitor_enabled) + soundboard (if route_to_monitor)
                    let rec_mode = block_tel.recorder.mode;
                    let is_playing_test = rec_mode == TestRecorderMode::PlayingProcessed
                        || rec_mode == TestRecorderMode::PlayingRaw;
                    if is_playing_test {
                        chain.recorder.fill_playback(&mut playback_block);
                    }
                    let live_mon_on = mon_enabled.load(Ordering::Relaxed);

                    for i in 0..BLOCK_SIZE {
                        let base = if is_playing_test {
                            playback_block[i]
                        } else if live_mon_on {
                            block[i]
                        } else {
                            0.0
                        };
                        let mon_s = base + if sb_to_mon { sb_block[i] } else { 0.0 };
                        let _ = mon_prod.try_push(mon_s.clamp(-0.98, 0.98));
                    }

                    processed_any = true;

                    if last_telemetry.elapsed() >= Duration::from_millis(33) {
                        last_telemetry = Instant::now();
                        let (pre_fft, post_fft) = chain.compute_spectra();
                        let buffered_ms =
                            (in_cons.occupied_len() as f32 / SAMPLE_RATE_U32 as f32) * 1000.0;
                        let latency_ms = 10.0 + 3.0 + buffered_ms + 6.0;
                        let last_err = err_for_dsp.lock().ok().and_then(|g| g.clone());

                        let frame = TelemetryFrame {
                            input_rms_db: block_tel.input_rms_db,
                            input_peak_db: block_tel.input_peak_db,
                            output_rms_db: block_tel.output_rms_db,
                            output_peak_db: block_tel.output_peak_db,
                            vad_probability: block_tel.vad_probability,
                            dereverb_gr_db: block_tel.dereverb_gr_db,
                            auto_level_gain_db: block_tel.auto_level_gain_db,
                            gate_open: block_tel.gate_open,
                            gate_gr_db: block_tel.gate_gr_db,
                            deesser_gr_db: block_tel.deesser_gr_db,
                            comp_gr_db: block_tel.comp_gr_db,
                            limiter_gr_db: block_tel.limiter_gr_db,
                            clip_prevented: block_tel.clip_prevented,
                            pre_fft,
                            post_fft,
                            latency_ms,
                            engine_running: true,
                            input_connected,
                            virtual_out_connected: virt_connected,
                            monitor_out_connected: mon_connected,
                            last_error: last_err,
                            recorder: block_tel.recorder,
                            active_soundboard_pads: active_sb_pads,
                        };
                        let _ = telemetry_tx.send(frame);
                    }
                }

                if !processed_any {
                    // Fallback heartbeat when input mic isn't connected — still play soundboard!
                    if !input_connected && last_telemetry.elapsed() >= Duration::from_millis(10) {
                        let (active_sb_pads, sb_to_mic, sb_to_mon) =
                            if let Ok(mut sb) = soundboard.lock() {
                                let ids = sb.render_block(&mut sb_block);
                                (ids, sb.config.route_to_mic, sb.config.route_to_monitor)
                            } else {
                                sb_block.fill(0.0);
                                (Vec::new(), false, false)
                            };
                        for &s in &sb_block {
                            if sb_to_mic {
                                let _ = virt_prod.try_push(s.clamp(-0.98, 0.98));
                            }
                            if sb_to_mon {
                                let _ = mon_prod.try_push(s.clamp(-0.98, 0.98));
                            }
                        }
                        if last_telemetry.elapsed() >= Duration::from_millis(150) {
                            last_telemetry = Instant::now();
                            let last_err = err_for_dsp.lock().ok().and_then(|g| g.clone());
                            let mut frame = TelemetryFrame::default();
                            frame.engine_running = true;
                            frame.input_connected = input_connected;
                            frame.virtual_out_connected = virt_connected;
                            frame.monitor_out_connected = mon_connected;
                            frame.last_error = last_err;
                            frame.recorder = chain.recorder.state();
                            frame.active_soundboard_pads = active_sb_pads;
                            let _ = telemetry_tx.send(frame);
                        }
                    }
                    thread::sleep(Duration::from_millis(2));
                }
            }
        })
        .ok();

    ActivePipeline {
        _in_stream: in_stream,
        _virt_stream: virt_stream,
        _mon_stream: mon_stream,
        dsp_cmd_tx,
        dsp_thread,
    }
}

#[allow(clippy::too_many_arguments)]
fn run_audio_manager(
    cmd_rx: mpsc::Receiver<EngineCommand>,
    params: Arc<ArcSwap<DspParams>>,
    routing: Arc<Mutex<RoutingConfig>>,
    telemetry_tx: watch::Sender<TelemetryFrame>,
    mon_enabled: Arc<AtomicBool>,
    mon_gain_bits: Arc<AtomicU32>,
    last_error: Arc<Mutex<Option<String>>>,
    soundboard: Arc<Mutex<SoundboardEngine>>,
    soundboard_pads: Arc<Mutex<Vec<SoundboardPadInfo>>>,
) {
    let mut active: Option<ActivePipeline> = None;

    let refresh_pads = |sb: &Arc<Mutex<SoundboardEngine>>,
                        pads_arc: &Arc<Mutex<Vec<SoundboardPadInfo>>>|
     -> Vec<SoundboardPadInfo> {
        let infos = sb.lock().map(|g| g.pad_infos()).unwrap_or_default();
        if let Ok(mut p) = pads_arc.lock() {
            *p = infos.clone();
        }
        infos
    };

    while let Ok(cmd) = cmd_rx.recv() {
        match cmd {
            EngineCommand::ApplyRouting(new_routing) => {
                if let Some(old) = active.take() {
                    old.shutdown();
                }
                if let Ok(mut g) = routing.lock() {
                    *g = new_routing.clone();
                }
                active = Some(start_pipeline(
                    &new_routing,
                    Arc::clone(&params),
                    telemetry_tx.clone(),
                    Arc::clone(&mon_enabled),
                    Arc::clone(&mon_gain_bits),
                    Arc::clone(&last_error),
                    Arc::clone(&soundboard),
                ));
            }
            EngineCommand::RecorderStart => {
                if let Some(ref p) = active {
                    let _ = p.dsp_cmd_tx.send(DspCommand::RecorderStart);
                }
            }
            EngineCommand::RecorderStop => {
                if let Some(ref p) = active {
                    let _ = p.dsp_cmd_tx.send(DspCommand::RecorderStop);
                }
            }
            EngineCommand::RecorderPlay { processed } => {
                if let Some(ref p) = active {
                    let _ = p.dsp_cmd_tx.send(DspCommand::RecorderPlay { processed });
                }
            }
            EngineCommand::SoundboardTrigger(id) => {
                if let Ok(mut sb) = soundboard.lock() {
                    sb.trigger(&id);
                }
            }
            EngineCommand::SoundboardStopAll => {
                if let Ok(mut sb) = soundboard.lock() {
                    sb.stop_all();
                }
            }
            EngineCommand::SoundboardSetConfig(cfg) => {
                if let Ok(mut sb) = soundboard.lock() {
                    sb.set_config(cfg);
                }
            }
            EngineCommand::SoundboardSetPadAudio {
                id,
                name,
                wav_bytes,
                reply,
            } => {
                let res = soundboard
                    .lock()
                    .map_err(|_| "Soundboard lock error".to_string())
                    .and_then(|mut sb| sb.set_pad_wav(&id, name, &wav_bytes));
                let out = match res {
                    Ok(()) => Ok(refresh_pads(&soundboard, &soundboard_pads)),
                    Err(e) => Err(e),
                };
                let _ = reply.send(out);
            }
            EngineCommand::SoundboardUpdatePad {
                id,
                name,
                volume,
                color,
                reply,
            } => {
                if let Ok(mut sb) = soundboard.lock() {
                    sb.update_pad(&id, name, volume, color);
                }
                let infos = refresh_pads(&soundboard, &soundboard_pads);
                let _ = reply.send(infos);
            }
            EngineCommand::SoundboardClearPad { id, reply } => {
                if let Ok(mut sb) = soundboard.lock() {
                    sb.clear_pad_audio(&id);
                }
                let infos = refresh_pads(&soundboard, &soundboard_pads);
                let _ = reply.send(infos);
            }
            EngineCommand::Shutdown => {
                if let Some(old) = active.take() {
                    old.shutdown();
                }
                break;
            }
        }
    }
}
