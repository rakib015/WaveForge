import { useRef, useState } from 'react';
import {
  AudioWaveform,
  Cable,
  Check,
  Disc,
  Download,
  Flame,
  Grid3x3,
  Headphones,
  Mic,
  MicOff,
  Music,
  Play,
  Power,
  Save,
  Settings2,
  Sliders,
  Smartphone,
  Square,
  Trash2,
  Upload,
  Volume2,
  Wand2,
  X,
} from 'lucide-react';
import type { DeviceList, DspParams, Preset, RoutingConfig, TelemetryFrame } from '../types';

export type ActiveTab = 'studio' | 'fx' | 'soundboard' | 'mixer';

interface TopBarProps {
  activeTab: ActiveTab;
  onSelectTab: (tab: ActiveTab) => void;
  params: DspParams;
  routing: RoutingConfig;
  devices: DeviceList;
  presets: Preset[];
  activePresetId: string;
  telemetry: TelemetryFrame;
  portableMode?: boolean;
  onChangeParams: (next: DspParams) => void;
  onChangeRouting: (next: RoutingConfig) => void;
  onApplyPreset: (id: string) => void;
  onSavePreset: (name: string, description: string) => void;
  onDeletePreset: (id: string) => void;
  onImportPreset: (params: DspParams, name?: string) => void;
  onKillCreativeFx: () => void;
  onOpenRouting: () => void;
  onOpenCalibrate: () => void;
  onOpenMobileDeck: () => void;
  onRecordStart: () => void;
  onRecordStop: () => void;
  onRecordPlay: (mode: 'processed' | 'raw' | 'stop') => void;
}

export function TopBar({
  activeTab,
  onSelectTab,
  params,
  routing,
  devices,
  presets,
  activePresetId,
  telemetry,
  portableMode,
  onChangeParams,
  onChangeRouting,
  onApplyPreset,
  onSavePreset,
  onDeletePreset,
  onImportPreset,
  onKillCreativeFx,
  onOpenRouting,
  onOpenCalibrate,
  onOpenMobileDeck,
  onRecordStart,
  onRecordStop,
  onRecordPlay,
}: TopBarProps) {
  const [saveOpen, setSaveOpen] = useState(false);
  const [newName, setNewName] = useState('');
  const [newDesc, setNewDesc] = useState('');
  const fileRef = useRef<HTMLInputElement>(null);

  const activePreset = presets.find((p) => p.id === activePresetId);
  const rec = telemetry.recorder;
  const creativeFxOn = params.voice_fx.enabled || params.reverb.enabled || params.delay.enabled;
  const sbPlaying = (telemetry.active_soundboard_pads?.length ?? 0) > 0;
  const musicOn = telemetry.music?.playing || telemetry.studio_recorder?.recording;

  const handleExport = () => {
    const blob = new Blob(
      [JSON.stringify({ name: activePreset?.name ?? 'WaveForge Preset', params }, null, 2)],
      { type: 'application/json' }
    );
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `${(activePreset?.name ?? 'waveforge-preset').toLowerCase().replace(/[^a-z0-9]+/g, '-')}.json`;
    a.click();
    URL.revokeObjectURL(url);
  };

  const handleImportFile = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    try {
      const text = await file.text();
      const parsed = JSON.parse(text);
      const importedParams: DspParams = parsed.params ?? parsed;
      onImportPreset(importedParams, parsed.name);
    } catch {
      alert('Invalid preset JSON file.');
    } finally {
      e.target.value = '';
    }
  };

  const handleSaveSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!newName.trim()) return;
    onSavePreset(newName.trim(), newDesc.trim());
    setNewName('');
    setNewDesc('');
    setSaveOpen(false);
  };

  return (
    <header className="relative z-20 border-b border-obsidian-700/80 bg-obsidian-900/95 backdrop-blur-md">
      <div className="flex flex-wrap items-center justify-between gap-2 px-3.5 py-2">
        {/* Brand + 4 Tabs */}
        <div className="flex items-center gap-2.5 min-w-0">
          <div className="flex items-center gap-2 shrink-0">
            <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-gradient-to-br from-cyan-400/20 to-emerald-400/20 ring-1 ring-cyan-400/40 shadow-[0_0_16px_rgba(34,211,238,0.2)]">
              <AudioWaveform className="h-4.5 w-4.5 text-cyan-300" />
            </div>
            <div className="leading-none">
              <div className="flex items-center gap-1.5">
                <span className="text-sm font-bold tracking-wide text-slate-100">WAVEFORGE</span>
                <span className="rounded bg-emerald-500/15 px-1.5 py-0.5 text-[9px] font-semibold uppercase tracking-wider text-emerald-300 ring-1 ring-emerald-500/30">
                  v1.5.1
                </span>
                {portableMode && (
                  <span
                    className="rounded bg-cyan-500/15 px-1.5 py-0.5 text-[9px] font-bold uppercase tracking-wider text-cyan-300 ring-1 ring-cyan-400/40"
                    title="Portable Mode — all data saved locally in WaveForgeData"
                  >
                    Portable
                  </span>
                )}
              </div>
              <div className="mt-0.5 text-[9.5px] font-mono text-slate-400">
                {telemetry.latency_ms > 0 ? `${telemetry.latency_ms.toFixed(0)}ms` : '--'} • 48k
              </div>
            </div>
          </div>

          <nav className="flex items-center gap-0.5 rounded-lg bg-obsidian-950 p-0.5 ring-1 ring-obsidian-800">
            <button
              onClick={() => onSelectTab('studio')}
              className={`flex items-center gap-1 rounded-md px-2 py-1 text-[11px] font-semibold transition ${
                activeTab === 'studio'
                  ? 'bg-obsidian-750 text-cyan-300 shadow-sm'
                  : 'text-slate-400 hover:text-slate-200'
              }`}
            >
              <Sliders className="h-3 w-3" />
              <span className="hidden sm:inline">Studio</span>
            </button>
            <button
              onClick={() => onSelectTab('fx')}
              className={`flex items-center gap-1 rounded-md px-2 py-1 text-[11px] font-semibold transition ${
                activeTab === 'fx'
                  ? 'bg-obsidian-750 text-rose-300 shadow-sm'
                  : 'text-slate-400 hover:text-slate-200'
              }`}
            >
              <Flame className="h-3 w-3" />
              <span className="hidden sm:inline">Voice FX</span>
              {creativeFxOn && (
                <span className="h-1.5 w-1.5 rounded-full bg-rose-400 shadow-[0_0_6px_#fb7185]" />
              )}
            </button>
            <button
              onClick={() => onSelectTab('soundboard')}
              className={`flex items-center gap-1 rounded-md px-2 py-1 text-[11px] font-semibold transition ${
                activeTab === 'soundboard'
                  ? 'bg-obsidian-750 text-emerald-300 shadow-sm'
                  : 'text-slate-400 hover:text-slate-200'
              }`}
            >
              <Grid3x3 className="h-3 w-3" />
              <span className="hidden sm:inline">Soundboard</span>
              {sbPlaying && (
                <span className="h-1.5 w-1.5 rounded-full bg-emerald-400 animate-ping" />
              )}
            </button>
            <button
              onClick={() => onSelectTab('mixer')}
              className={`flex items-center gap-1 rounded-md px-2 py-1 text-[11px] font-semibold transition ${
                activeTab === 'mixer'
                  ? 'bg-obsidian-750 text-purple-300 shadow-sm'
                  : 'text-slate-400 hover:text-slate-200'
              }`}
            >
              {telemetry.studio_recorder?.recording ? (
                <Disc className="h-3 w-3 text-rose-400 animate-pulse" />
              ) : (
                <Music className="h-3 w-3" />
              )}
              <span className="hidden sm:inline">Music &amp; Rec</span>
              {musicOn && (
                <span className="h-1.5 w-1.5 rounded-full bg-purple-400 shadow-[0_0_6px_#c084fc]" />
              )}
            </button>
          </nav>

          {creativeFxOn && (
            <button
              onClick={onKillCreativeFx}
              className="hidden 2xl:flex items-center gap-1 rounded-full bg-rose-500/20 px-2 py-0.5 text-[10px] font-bold uppercase tracking-wider text-rose-200 ring-1 ring-rose-400/50 hover:bg-rose-500/30 transition"
            >
              <X className="h-3 w-3" /> Kill FX
            </button>
          )}
        </div>

        {/* Preset Selector + Actions */}
        <div className="flex items-center gap-1">
          <select
            value={activePresetId}
            onChange={(e) => onApplyPreset(e.target.value)}
            className="h-7.5 rounded-md bg-obsidian-800 px-2 py-1 text-[11px] font-medium text-slate-100 ring-1 ring-obsidian-600 focus:outline-none focus:ring-cyan-400/60 max-w-[155px]"
            aria-label="Select preset"
          >
            <optgroup label="Factory (Elgato Wave Neo)">
              {presets
                .filter((p) => p.builtin)
                .map((p) => (
                  <option key={p.id} value={p.id}>
                    {p.name}
                  </option>
                ))}
            </optgroup>
            {presets.some((p) => !p.builtin) && (
              <optgroup label="Custom Presets">
                {presets
                  .filter((p) => !p.builtin)
                  .map((p) => (
                    <option key={p.id} value={p.id}>
                      {p.name}
                    </option>
                  ))}
              </optgroup>
            )}
          </select>

          <button
            onClick={() => setSaveOpen((v) => !v)}
            className="flex h-7 w-7 items-center justify-center rounded-md bg-obsidian-800 text-slate-300 ring-1 ring-obsidian-700 hover:text-cyan-300 transition"
            title="Save preset"
          >
            <Save className="h-3 w-3" />
          </button>

          {activePreset && !activePreset.builtin && (
            <button
              onClick={() => onDeletePreset(activePreset.id)}
              className="flex h-7 w-7 items-center justify-center rounded-md bg-obsidian-800 text-slate-400 ring-1 ring-obsidian-700 hover:text-rose-400 transition"
              title="Delete custom preset"
            >
              <Trash2 className="h-3 w-3" />
            </button>
          )}

          <button
            onClick={handleExport}
            className="flex h-7 w-7 items-center justify-center rounded-md bg-obsidian-800 text-slate-400 ring-1 ring-obsidian-700 hover:text-slate-100 transition"
            title="Export preset JSON"
          >
            <Download className="h-3 w-3" />
          </button>
          <button
            onClick={() => fileRef.current?.click()}
            className="flex h-7 w-7 items-center justify-center rounded-md bg-obsidian-800 text-slate-400 ring-1 ring-obsidian-700 hover:text-slate-100 transition"
            title="Import preset JSON"
          >
            <Upload className="h-3 w-3" />
          </button>
          <input
            ref={fileRef}
            type="file"
            accept=".json,application/json"
            onChange={handleImportFile}
            className="hidden"
          />
        </div>

        {/* Right Controls: Auto-Tune, Mobile Deck, A/B, Monitor, Bypass, Mute, Routing */}
        <div className="flex items-center gap-1.5">
          <button
            onClick={onOpenCalibrate}
            className="flex h-7 items-center gap-1 rounded-md bg-cyan-500/15 px-2 text-[11px] font-semibold text-cyan-300 ring-1 ring-cyan-500/40 hover:bg-cyan-500/25 transition"
            title="5-second Auto-Tune My Mic wizard"
          >
            <Wand2 className="h-3 w-3" />
            <span className="hidden lg:inline">Auto-Tune</span>
          </button>

          <button
            onClick={onOpenMobileDeck}
            className="flex h-7 items-center gap-1 rounded-md bg-emerald-500/15 px-2 text-[11px] font-semibold text-emerald-300 ring-1 ring-emerald-500/40 hover:bg-emerald-500/25 transition"
            title="Open Wireless Stream Deck QR code for phone/tablet"
          >
            <Smartphone className="h-3 w-3" />
            <span className="hidden lg:inline">Deck</span>
          </button>

          {/* 10s A/B Test */}
          <div className="flex items-center gap-1 rounded-md bg-obsidian-850 px-1 py-0.5 ring-1 ring-obsidian-700">
            {rec.mode === 'recording' ? (
              <button
                onClick={onRecordStop}
                className="flex items-center gap-1 rounded bg-rose-500/20 px-1.5 py-0.5 text-[10px] font-mono text-rose-300 ring-1 ring-rose-500/50 animate-pulse"
              >
                <Square className="h-2.5 w-2.5 fill-current" />
                {rec.recorded_seconds.toFixed(1)}s
              </button>
            ) : (
              <button
                onClick={onRecordStart}
                className="flex items-center gap-1 rounded bg-obsidian-800 px-1.5 py-0.5 text-[10px] font-medium text-rose-300 hover:bg-rose-500/15 ring-1 ring-obsidian-700 transition"
                title="Record 10s A/B test"
              >
                <span className="h-1.5 w-1.5 rounded-full bg-rose-500" />
                A/B
              </button>
            )}
            {rec.has_recording && rec.mode !== 'recording' && (
              <>
                <button
                  onClick={() =>
                    onRecordPlay(rec.mode === 'playing_processed' ? 'stop' : 'processed')
                  }
                  className={`rounded px-1 py-0.5 text-[10px] font-medium ${
                    rec.mode === 'playing_processed'
                      ? 'bg-cyan-500/25 text-cyan-200'
                      : 'text-slate-300 hover:text-cyan-300'
                  }`}
                >
                  <Play className="h-2.5 w-2.5 inline fill-current" /> FX
                </button>
                <button
                  onClick={() => onRecordPlay(rec.mode === 'playing_raw' ? 'stop' : 'raw')}
                  className={`rounded px-1 py-0.5 text-[10px] font-medium ${
                    rec.mode === 'playing_raw'
                      ? 'bg-amber-500/25 text-amber-200'
                      : 'text-slate-300 hover:text-amber-300'
                  }`}
                >
                  Raw
                </button>
              </>
            )}
          </div>

          {/* Live Monitor */}
          <div className="flex items-center gap-1 rounded-md bg-obsidian-850 px-1.5 py-1 ring-1 ring-obsidian-700">
            <button
              onClick={() =>
                onChangeRouting({ ...routing, monitor_enabled: !routing.monitor_enabled })
              }
              className={routing.monitor_enabled ? 'text-cyan-300' : 'text-slate-400 hover:text-slate-200'}
              title="Toggle live headphone mic monitoring"
            >
              <Headphones className="h-3.5 w-3.5" />
            </button>
            <Volume2 className="h-3 w-3 text-slate-500 hidden md:block" />
            <input
              type="range"
              min={-30}
              max={12}
              step={0.5}
              value={routing.monitor_gain_db}
              onChange={(e) =>
                onChangeRouting({ ...routing, monitor_gain_db: parseFloat(e.target.value) })
              }
              className="studio-slider w-12 hidden md:block"
              aria-label="Monitor volume"
            />
          </div>

          {/* Bypass */}
          <button
            onClick={() => onChangeParams({ ...params, bypass: !params.bypass })}
            className={`flex h-7 items-center gap-1 rounded-md px-2 text-[11px] font-semibold ring-1 transition ${
              params.bypass
                ? 'bg-amber-500/20 text-amber-300 ring-amber-400/60'
                : 'bg-obsidian-800 text-slate-300 ring-obsidian-700'
            }`}
            title="Bypass all FX"
          >
            <Power className="h-3 w-3" />
          </button>

          {/* Mute */}
          <button
            onClick={() => onChangeParams({ ...params, mute: !params.mute })}
            className={`flex h-7 items-center gap-1 rounded-md px-2 text-[11px] font-bold ring-1 transition ${
              params.mute
                ? 'bg-rose-500/25 text-rose-200 ring-rose-500/70'
                : 'bg-obsidian-800 text-emerald-300 ring-emerald-500/30'
            }`}
            title="Mute microphone (Global hotkey: Ctrl+Shift+M)"
          >
            {params.mute ? <MicOff className="h-3 w-3" /> : <Mic className="h-3 w-3" />}
            <span className="hidden sm:inline">{params.mute ? 'MUTED' : 'LIVE'}</span>
          </button>

          {/* Routing */}
          <button
            onClick={onOpenRouting}
            className={`flex h-7 items-center gap-1 rounded-md px-2 text-[11px] ring-1 transition ${
              devices.vb_cable_installed && telemetry.virtual_out_connected
                ? 'bg-emerald-500/10 text-emerald-300 ring-emerald-500/30'
                : 'bg-amber-500/10 text-amber-300 ring-amber-500/30'
            }`}
            title="Audio Routing & Settings"
          >
            <Cable className="h-3 w-3" />
            <Settings2 className="h-3 w-3" />
          </button>
        </div>
      </div>

      {saveOpen && (
        <form
          onSubmit={handleSaveSubmit}
          className="flex flex-wrap items-center gap-2 border-t border-obsidian-700/80 bg-obsidian-850 px-4 py-2"
        >
          <span className="text-[11px] font-semibold uppercase tracking-wider text-cyan-300">
            Save Custom Preset
          </span>
          <input
            type="text"
            placeholder="Preset name"
            value={newName}
            onChange={(e) => setNewName(e.target.value)}
            className="h-7 flex-1 min-w-[160px] rounded bg-obsidian-950 px-2.5 text-xs text-slate-100 ring-1 ring-obsidian-700 focus:outline-none focus:ring-cyan-400/60"
            autoFocus
          />
          <input
            type="text"
            placeholder="Optional description"
            value={newDesc}
            onChange={(e) => setNewDesc(e.target.value)}
            className="h-7 flex-1 min-w-[160px] rounded bg-obsidian-950 px-2.5 text-xs text-slate-100 ring-1 ring-obsidian-700 focus:outline-none focus:ring-cyan-400/60"
          />
          <button
            type="submit"
            className="flex h-7 items-center gap-1 rounded bg-cyan-500 px-3 text-xs font-semibold text-obsidian-950 hover:bg-cyan-400 transition"
          >
            <Check className="h-3.5 w-3.5" /> Save
          </button>
          <button
            type="button"
            onClick={() => setSaveOpen(false)}
            className="h-7 rounded px-2.5 text-xs text-slate-400 hover:text-slate-100"
          >
            Cancel
          </button>
        </form>
      )}
    </header>
  );
}
