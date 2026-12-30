import { useCallback, useEffect, useRef, useState } from 'react';
import { AlertTriangle } from 'lucide-react';
import {
  applyPreset,
  clearSoundboardPadAudio,
  deletePreset,
  fetchDevices,
  fetchState,
  putAutostart,
  putMusicConfig,
  putParams,
  putRouting,
  putSoundboardConfig,
  savePreset,
  stopSoundboard,
  testRecordPlay,
  testRecordStart,
  testRecordStop,
  triggerSoundboard,
  updateSoundboardPad,
} from './api';
import { CalibrationModal } from './components/CalibrationModal';
import { DspRack } from './components/DspRack';
import { EqSpectrumCanvas } from './components/EqSpectrumCanvas';
import { MeterRack } from './components/MeterRack';
import { MixerRecorderPanel } from './components/MixerRecorderPanel';
import { MobileDeckModal } from './components/MobileDeckModal';
import { RoutingModal } from './components/RoutingModal';
import { SoundboardPanel } from './components/SoundboardPanel';
import { type ActiveTab, TopBar } from './components/TopBar';
import { VoiceFxPanel } from './components/VoiceFxPanel';
import { WirelessDeckView } from './components/WirelessDeckView';
import type {
  DeviceList,
  DspParams,
  MusicDeckConfig,
  Preset,
  RoutingConfig,
  SoundboardConfig,
  SoundboardPadInfo,
  TelemetryFrame,
} from './types';

const EMPTY_TELEMETRY: TelemetryFrame = {
  input_rms_db: -90,
  input_peak_db: -90,
  output_rms_db: -90,
  output_peak_db: -90,
  vad_probability: 0,
  dereverb_gr_db: 0,
  auto_level_gain_db: 0,
  momentary_lufs: -70,
  short_term_lufs: -70,
  integrated_lufs: -70,
  gate_open: false,
  gate_gr_db: 0,
  deesser_gr_db: 0,
  comp_gr_db: 0,
  limiter_gr_db: 0,
  clip_prevented: false,
  pre_fft: new Array(64).fill(-90),
  post_fft: new Array(64).fill(-90),
  latency_ms: 0,
  engine_running: false,
  input_connected: false,
  virtual_out_connected: false,
  monitor_out_connected: false,
  last_error: null,
  recorder: {
    mode: 'idle',
    recorded_seconds: 0,
    playback_seconds: 0,
    max_seconds: 10,
    has_recording: false,
  },
  active_soundboard_pads: [],
  music: {
    playing: false,
    track_name: 'Lo-Fi Ambient Chill (Built-in)',
    is_custom: false,
    position_seconds: 0,
    duration_seconds: 8,
    duck_gr_db: 0,
  },
  studio_recorder: {
    recording: false,
    dual_track: true,
    elapsed_seconds: 0,
    last_file: null,
    output_dir: '',
    error: null,
  },
  calibration: {
    stage: 'idle',
    progress: 0,
    remaining_seconds: 0,
    noise_floor_db: -90,
    speech_rms_db: -90,
    speech_peak_db: -90,
    message: '',
  },
};

const EMPTY_DEVICES: DeviceList = {
  platform: 'windows',
  inputs: [],
  outputs: [],
  default_input: null,
  default_output: null,
  vb_cable_installed: false,
  vb_cable_output_name: null,
  elgato_mic_name: null,
  elgato_headphones_name: null,
};

function initialTabFromUrl(): ActiveTab {
  const sp = new URLSearchParams(window.location.search);
  const t = sp.get('tab');
  if (t === 'fx' || t === 'soundboard' || t === 'mixer' || t === 'studio') return t;
  return 'studio';
}

export default function App() {
  const [isDeckMode, setIsDeckMode] = useState(window.location.hash === '#deck');
  const [activeTab, setActiveTab] = useState<ActiveTab>(initialTabFromUrl);
  const [params, setParams] = useState<DspParams | null>(null);
  const [routing, setRouting] = useState<RoutingConfig>({
    input_device: null,
    virtual_output_device: null,
    monitor_output_device: null,
    monitor_enabled: false,
    monitor_gain_db: 0,
  });
  const [devices, setDevices] = useState<DeviceList>(EMPTY_DEVICES);
  const [presets, setPresets] = useState<Preset[]>([]);
  const [activePresetId, setActivePresetId] = useState('broadcast-radio');
  const [telemetry, setTelemetry] = useState<TelemetryFrame>(EMPTY_TELEMETRY);
  const [sbConfig, setSbConfig] = useState<SoundboardConfig>({
    master_volume: 0.75,
    route_to_mic: true,
    route_to_monitor: true,
  });
  const [sbPads, setSbPads] = useState<SoundboardPadInfo[]>([]);
  const [musicConfig, setMusicConfig] = useState<MusicDeckConfig>({
    volume: 0.35,
    loop_enabled: true,
    route_to_mic: true,
    route_to_monitor: true,
    ducking_enabled: true,
    duck_depth_db: -12,
    duck_release_ms: 420,
  });
  const [autostartEnabled, setAutostartEnabled] = useState(false);
  const [portableMode, setPortableMode] = useState(false);
  const [dataDir, setDataDir] = useState('');
  const [routingOpen, setRoutingOpen] = useState(false);
  const [calOpen, setCalOpen] = useState(false);
  const [deckModalOpen, setDeckModalOpen] = useState(false);
  const [loadError, setLoadError] = useState<string | null>(null);

  const telemetryRef = useRef<TelemetryFrame>(EMPTY_TELEMETRY);
  const debounceRef = useRef<number | null>(null);
  const sbPadsRef = useRef<SoundboardPadInfo[]>([]);
  sbPadsRef.current = sbPads;

  useEffect(() => {
    const onHash = () => setIsDeckMode(window.location.hash === '#deck');
    window.addEventListener('hashchange', onHash);
    return () => window.removeEventListener('hashchange', onHash);
  }, []);

  const reloadState = useCallback(() => {
    fetchState()
      .then((data) => {
        setParams(data.params);
        setRouting(data.routing);
        setDevices(data.devices);
        setPresets(data.presets);
        setActivePresetId(data.active_preset_id);
        setTelemetry(data.telemetry);
        setSbConfig(data.soundboard_config);
        setSbPads(data.soundboard_pads);
        setMusicConfig(data.music_config);
        setAutostartEnabled(data.autostart_enabled);
        setPortableMode(Boolean(data.portable_mode));
        setDataDir(data.data_dir ?? '');
        telemetryRef.current = data.telemetry;
      })
      .catch((err) => setLoadError(String(err)));
  }, []);

  useEffect(() => {
    reloadState();
  }, [reloadState]);

  useEffect(() => {
    let ws: WebSocket | null = null;
    let closed = false;
    let retryTimer: number | null = null;

    const connect = () => {
      if (closed) return;
      const proto = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
      ws = new WebSocket(`${proto}//${window.location.host}/ws/telemetry`);
      ws.onmessage = (ev) => {
        try {
          const frame = JSON.parse(ev.data) as TelemetryFrame;
          telemetryRef.current = frame;
          setTelemetry(frame);
        } catch {
          // ignore malformed frame
        }
      };
      ws.onclose = () => {
        if (!closed) {
          retryTimer = window.setTimeout(connect, 1000);
        }
      };
      ws.onerror = () => ws?.close();
    };

    connect();
    return () => {
      closed = true;
      if (retryTimer) window.clearTimeout(retryTimer);
      ws?.close();
    };
  }, []);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const tag = (e.target as HTMLElement | null)?.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;
      if (e.ctrlKey || e.metaKey || e.altKey) return;

      if (e.key === 'Escape') {
        void stopSoundboard();
        return;
      }
      const pad = sbPadsRef.current.find((p) => p.hotkey === e.key && p.has_audio);
      if (pad) {
        void triggerSoundboard(pad.id);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, []);

  const handleChangeParams = useCallback((next: DspParams) => {
    setParams(next);
    if (debounceRef.current) window.clearTimeout(debounceRef.current);
    debounceRef.current = window.setTimeout(() => {
      void putParams(next);
    }, 20);
  }, []);

  const handleKillCreativeFx = useCallback(() => {
    if (!params) return;
    handleChangeParams({
      ...params,
      voice_fx: { ...params.voice_fx, enabled: false, preset: 'natural' },
      reverb: { ...params.reverb, enabled: false },
      delay: { ...params.delay, enabled: false },
    });
  }, [params, handleChangeParams]);

  const handleChangeRouting = useCallback((next: RoutingConfig) => {
    setRouting(next);
    void putRouting(next);
  }, []);

  const handleRefreshDevices = useCallback(() => {
    fetchDevices()
      .then((d) => setDevices(d))
      .catch(() => {});
  }, []);

  const handleToggleAutostart = useCallback((next: boolean) => {
    setAutostartEnabled(next);
    putAutostart(next)
      .then((r) => setAutostartEnabled(r.enabled))
      .catch(() => {});
  }, []);

  const handleApplyPreset = useCallback((id: string) => {
    applyPreset(id)
      .then((p) => {
        setActivePresetId(p.id);
        setParams(p.params);
      })
      .catch(() => {});
  }, []);

  const handleSavePreset = useCallback(
    (name: string, description: string) => {
      if (!params) return;
      savePreset(name, description, params)
        .then((res) => {
          setPresets(res.presets);
          setActivePresetId(res.preset.id);
        })
        .catch(() => {});
    },
    [params]
  );

  const handleDeletePreset = useCallback((id: string) => {
    deletePreset(id)
      .then((res) => {
        setPresets(res.presets);
        setActivePresetId('broadcast-radio');
      })
      .catch(() => {});
  }, []);

  const handleImportPreset = useCallback((imported: DspParams, name?: string) => {
    savePreset(name || 'Imported Preset', 'Imported from JSON', imported)
      .then((res) => {
        setPresets(res.presets);
        setActivePresetId(res.preset.id);
        setParams(res.preset.params);
      })
      .catch(() => {
        setParams(imported);
        void putParams(imported);
      });
  }, []);

  const handleChangeSbConfig = useCallback((next: SoundboardConfig) => {
    setSbConfig(next);
    void putSoundboardConfig(next);
  }, []);

  const handleUpdatePad = useCallback(
    (id: string, payload: { name?: string; volume?: number; color?: string }) => {
      setSbPads((prev) => prev.map((p) => (p.id === id ? { ...p, ...payload } : p)));
      updateSoundboardPad(id, payload)
        .then((res) => setSbPads(res.pads))
        .catch(() => {});
    },
    []
  );

  const handleClearPad = useCallback((id: string) => {
    clearSoundboardPadAudio(id)
      .then((res) => setSbPads(res.pads))
      .catch(() => {});
  }, []);

  const handleChangeMusicConfig = useCallback((next: MusicDeckConfig) => {
    setMusicConfig(next);
    void putMusicConfig(next);
  }, []);

  if (loadError) {
    return (
      <div className="flex h-full items-center justify-center p-6 bg-obsidian-950 text-slate-200">
        <div className="max-w-md rounded-xl border border-rose-500/40 bg-obsidian-900 p-6 text-center space-y-2">
          <AlertTriangle className="h-8 w-8 text-rose-400 mx-auto" />
          <div className="font-bold">Cannot connect to WaveForge Audio Engine</div>
          <div className="text-xs text-slate-400 font-mono">{loadError}</div>
        </div>
      </div>
    );
  }

  if (!params) {
    return (
      <div className="flex h-full items-center justify-center bg-obsidian-950 text-slate-400 text-xs font-mono">
        Starting WaveForge Studio v1.5.0...
      </div>
    );
  }

  // Touch-optimized Wireless Stream Deck route for phones & tablets
  if (isDeckMode) {
    return (
      <WirelessDeckView
        params={params}
        presets={presets}
        activePresetId={activePresetId}
        pads={sbPads}
        telemetry={telemetry}
        onParamsUpdated={setParams}
        onPresetApplied={(id, next) => {
          setActivePresetId(id);
          setParams(next);
        }}
      />
    );
  }

  return (
    <div className="flex min-h-screen flex-col bg-obsidian-950 text-slate-100">
      <TopBar
        activeTab={activeTab}
        onSelectTab={setActiveTab}
        params={params}
        routing={routing}
        devices={devices}
        presets={presets}
        activePresetId={activePresetId}
        telemetry={telemetry}
        portableMode={portableMode}
        onChangeParams={handleChangeParams}
        onChangeRouting={handleChangeRouting}
        onApplyPreset={handleApplyPreset}
        onSavePreset={handleSavePreset}
        onDeletePreset={handleDeletePreset}
        onImportPreset={handleImportPreset}
        onKillCreativeFx={handleKillCreativeFx}
        onOpenRouting={() => {
          handleRefreshDevices();
          setRoutingOpen(true);
        }}
        onOpenCalibrate={() => setCalOpen(true)}
        onOpenMobileDeck={() => setDeckModalOpen(true)}
        onRecordStart={() => void testRecordStart()}
        onRecordStop={() => void testRecordStop()}
        onRecordPlay={(mode) => void testRecordPlay(mode)}
      />

      {telemetry.last_error && (
        <div className="flex items-center justify-between gap-3 border-b border-amber-500/30 bg-amber-500/10 px-4 py-1.5 text-xs text-amber-200">
          <div className="flex items-center gap-2">
            <AlertTriangle className="h-3.5 w-3.5 text-amber-400 shrink-0" />
            <span>{telemetry.last_error}</span>
          </div>
          <button
            onClick={() => setRoutingOpen(true)}
            className="text-[11px] font-semibold underline hover:text-amber-100 shrink-0"
          >
            Fix Routing
          </button>
        </div>
      )}

      <main className="flex flex-1 flex-col gap-3 p-4 max-w-[1680px] w-full mx-auto">
        {activeTab === 'studio' && (
          <>
            <div className="grid grid-cols-1 lg:grid-cols-[1fr_192px] gap-3 items-stretch">
              <EqSpectrumCanvas
                params={params}
                telemetryRef={telemetryRef}
                onChangeParams={handleChangeParams}
              />
              <MeterRack telemetry={telemetry} />
            </div>
            <DspRack params={params} telemetry={telemetry} onChangeParams={handleChangeParams} />
          </>
        )}

        {activeTab === 'fx' && (
          <div className="grid grid-cols-1 lg:grid-cols-[1fr_192px] gap-3 items-start">
            <VoiceFxPanel params={params} onChangeParams={handleChangeParams} />
            <MeterRack telemetry={telemetry} />
          </div>
        )}

        {activeTab === 'soundboard' && (
          <SoundboardPanel
            config={sbConfig}
            pads={sbPads}
            activePads={telemetry.active_soundboard_pads ?? []}
            onChangeConfig={handleChangeSbConfig}
            onTrigger={(id) => void triggerSoundboard(id)}
            onStopAll={() => void stopSoundboard()}
            onUpdatePad={handleUpdatePad}
            onClearPad={handleClearPad}
            onPadsChanged={setSbPads}
          />
        )}

        {activeTab === 'mixer' && (
          <MixerRecorderPanel
            musicConfig={musicConfig}
            telemetry={telemetry}
            onChangeMusicConfig={handleChangeMusicConfig}
          />
        )}

        <footer className="flex flex-wrap items-center justify-between gap-2 pt-1 text-[10px] text-slate-500">
          <span>
            WaveForge Studio v1.5.1{portableMode ? ' (Portable)' : ''} • Rust Lock-Free DSP • ITU-R BS.1770 LUFS • Sidechain Music Ducking • Wireless Stream Deck
          </span>
          <span className="font-mono">
            Windows • macOS (Apple Silicon &amp; Intel) • Android • 100% Free &amp; Open Source
          </span>
        </footer>
      </main>

      <RoutingModal
        open={routingOpen}
        routing={routing}
        devices={devices}
        telemetry={telemetry}
        autostartEnabled={autostartEnabled}
        portableMode={portableMode}
        dataDir={dataDir}
        onToggleAutostart={handleToggleAutostart}
        onClose={() => setRoutingOpen(false)}
        onRefreshDevices={handleRefreshDevices}
        onApplyRouting={handleChangeRouting}
      />

      <CalibrationModal
        open={calOpen}
        telemetry={telemetry}
        onClose={() => setCalOpen(false)}
        onRefreshState={reloadState}
      />

      <MobileDeckModal open={deckModalOpen} onClose={() => setDeckModalOpen(false)} />
    </div>
  );
}
