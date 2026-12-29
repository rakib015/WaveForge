import { useRef, useState } from 'react';
import {
  Headphones,
  Mic,
  RotateCcw,
  Square,
  Upload,
  Volume2,
} from 'lucide-react';
import { decodeAudioFileTo48kWav, uploadSoundboardPadAudio } from '../api';
import type { SoundboardConfig, SoundboardPadInfo } from '../types';

interface SoundboardPanelProps {
  config: SoundboardConfig;
  pads: SoundboardPadInfo[];
  activePads: string[];
  onChangeConfig: (next: SoundboardConfig) => void;
  onTrigger: (id: string) => void;
  onStopAll: () => void;
  onUpdatePad: (id: string, payload: { name?: string; volume?: number; color?: string }) => void;
  onClearPad: (id: string) => void;
  onPadsChanged: (pads: SoundboardPadInfo[]) => void;
}

export function SoundboardPanel({
  config,
  pads,
  activePads,
  onChangeConfig,
  onTrigger,
  onStopAll,
  onUpdatePad,
  onClearPad,
  onPadsChanged,
}: SoundboardPanelProps) {
  const [busyPad, setBusyPad] = useState<string | null>(null);
  const [dragOverPad, setDragOverPad] = useState<string | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const fileRefs = useRef<Record<string, HTMLInputElement | null>>({});

  const handleUploadFile = async (pad: SoundboardPadInfo, file: File) => {
    setErrorMsg(null);
    setBusyPad(pad.id);
    try {
      const wav = await decodeAudioFileTo48kWav(file);
      const baseName = file.name.replace(/\.[^.]+$/, '').slice(0, 22);
      const res = await uploadSoundboardPadAudio(pad.id, baseName || pad.name, wav);
      onPadsChanged(res.pads);
    } catch (e) {
      setErrorMsg(`Failed to load "${file.name}": ${String(e)}`);
    } finally {
      setBusyPad(null);
    }
  };

  return (
    <section className="rounded-xl border border-obsidian-700/80 bg-obsidian-900 p-4 shadow-lg space-y-4">
      {/* Control Header */}
      <div className="flex flex-wrap items-center justify-between gap-3 border-b border-obsidian-800 pb-3">
        <div>
          <h2 className="text-xs font-bold uppercase tracking-widest text-slate-100">
            Stream Soundboard (12 Pads)
          </h2>
          <p className="text-[11px] text-slate-400">
            8 built-in pro SFX + drag-and-drop any MP3/WAV/OGG/M4A • Hotkeys <span className="font-mono text-cyan-300">1–9, 0, -, =</span> • Works even when mic is muted
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <button
            onClick={() => onChangeConfig({ ...config, route_to_mic: !config.route_to_mic })}
            className={`flex items-center gap-1.5 rounded-lg px-2.5 py-1.5 text-xs font-semibold ring-1 transition ${
              config.route_to_mic
                ? 'bg-emerald-500/15 text-emerald-300 ring-emerald-500/40'
                : 'bg-obsidian-850 text-slate-400 ring-obsidian-700'
            }`}
            title="Play sound effects into your virtual microphone (Discord / OBS)"
          >
            <Mic className="h-3.5 w-3.5" /> To Mic
          </button>

          <button
            onClick={() =>
              onChangeConfig({ ...config, route_to_monitor: !config.route_to_monitor })
            }
            className={`flex items-center gap-1.5 rounded-lg px-2.5 py-1.5 text-xs font-semibold ring-1 transition ${
              config.route_to_monitor
                ? 'bg-cyan-500/15 text-cyan-300 ring-cyan-500/40'
                : 'bg-obsidian-850 text-slate-400 ring-obsidian-700'
            }`}
            title="Hear sound effects in your headphones"
          >
            <Headphones className="h-3.5 w-3.5" /> To Headphones
          </button>

          <div className="flex items-center gap-2 rounded-lg bg-obsidian-850 px-2.5 py-1.5 ring-1 ring-obsidian-700">
            <Volume2 className="h-3.5 w-3.5 text-slate-400" />
            <input
              type="range"
              min={0}
              max={1.5}
              step={0.05}
              value={config.master_volume}
              onChange={(e) =>
                onChangeConfig({ ...config, master_volume: parseFloat(e.target.value) })
              }
              className="studio-slider w-24"
              aria-label="Soundboard master volume"
            />
            <span className="font-mono text-[11px] text-slate-200 w-9 text-right">
              {Math.round(config.master_volume * 100)}%
            </span>
          </div>

          <button
            onClick={onStopAll}
            className="flex items-center gap-1.5 rounded-lg bg-rose-500/20 px-3 py-1.5 text-xs font-bold text-rose-200 ring-1 ring-rose-500/50 hover:bg-rose-500/30 transition"
            title="Stop all playing sounds (Esc)"
          >
            <Square className="h-3 w-3 fill-current" /> Stop All
          </button>
        </div>
      </div>

      {errorMsg && (
        <div className="rounded-lg bg-rose-500/10 px-3 py-2 text-xs text-rose-300 ring-1 ring-rose-500/30">
          {errorMsg}
        </div>
      )}

      {/* 12-Pad Stream Deck-style Grid */}
      <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-4 gap-3">
        {pads.map((pad) => {
          const isPlaying = activePads.includes(pad.id);
          const isDrag = dragOverPad === pad.id;
          const isBusy = busyPad === pad.id;

          return (
            <div
              key={pad.id}
              onDragOver={(e) => {
                e.preventDefault();
                setDragOverPad(pad.id);
              }}
              onDragLeave={() => setDragOverPad(null)}
              onDrop={(e) => {
                e.preventDefault();
                setDragOverPad(null);
                const file = e.dataTransfer.files?.[0];
                if (file) void handleUploadFile(pad, file);
              }}
              className={`relative flex flex-col justify-between gap-2.5 rounded-xl p-3 ring-1 transition select-none ${
                isDrag
                  ? 'bg-cyan-500/15 ring-2 ring-cyan-400'
                  : isPlaying
                  ? 'bg-obsidian-750 ring-2'
                  : 'bg-obsidian-850 ring-obsidian-700 hover:bg-obsidian-800'
              }`}
              style={
                isPlaying
                  ? {
                      borderColor: pad.color,
                      boxShadow: `0 0 22px ${pad.color}55`,
                    }
                  : undefined
              }
            >
              {/* Main trigger area */}
              <button
                onClick={() => (pad.has_audio ? onTrigger(pad.id) : fileRefs.current[pad.id]?.click())}
                disabled={isBusy}
                className="flex flex-col items-start gap-2 text-left w-full"
              >
                <div className="flex w-full items-center justify-between gap-2">
                  <span
                    className="rounded px-1.5 py-0.5 text-[10px] font-mono font-bold text-obsidian-950"
                    style={{ backgroundColor: pad.has_audio ? pad.color : '#475569' }}
                  >
                    {pad.hotkey}
                  </span>
                  <span className="text-[10px] font-mono text-slate-400">
                    {isBusy
                      ? 'Loading...'
                      : pad.has_audio
                      ? `${pad.duration_seconds.toFixed(1)}s`
                      : 'Empty'}
                  </span>
                </div>

                <div className="text-sm font-bold text-slate-100 leading-tight truncate w-full">
                  {pad.name}
                </div>
                <div className="text-[10px] text-slate-500">
                  {pad.has_audio
                    ? isPlaying
                      ? 'Playing now...'
                      : 'Click to trigger or drop file'
                    : 'Click or drop MP3 / WAV / OGG'}
                </div>
              </button>

              {/* Pad mini-controls */}
              <div className="flex items-center gap-2 pt-2 border-t border-obsidian-700/60">
                <input
                  type="range"
                  min={0}
                  max={1.5}
                  step={0.05}
                  value={pad.volume}
                  onChange={(e) =>
                    onUpdatePad(pad.id, { volume: parseFloat(e.target.value) })
                  }
                  className="studio-slider flex-1"
                  style={
                    {
                      '--thumb-color': pad.color,
                      '--thumb-glow': `${pad.color}66`,
                    } as React.CSSProperties
                  }
                  aria-label={`${pad.name} volume`}
                />
                <button
                  onClick={() => fileRefs.current[pad.id]?.click()}
                  className="rounded p-1 text-slate-400 hover:bg-obsidian-750 hover:text-cyan-300 transition"
                  title="Upload custom audio file (MP3, WAV, OGG, M4A)"
                >
                  <Upload className="h-3.5 w-3.5" />
                </button>
                <button
                  onClick={() => onClearPad(pad.id)}
                  className="rounded p-1 text-slate-400 hover:bg-obsidian-750 hover:text-amber-300 transition"
                  title={pad.builtin ? 'Restore built-in SFX' : 'Clear custom pad'}
                >
                  <RotateCcw className="h-3.5 w-3.5" />
                </button>
                <input
                  ref={(el) => {
                    fileRefs.current[pad.id] = el;
                  }}
                  type="file"
                  accept="audio/*,.mp3,.wav,.ogg,.m4a,.flac,.webm"
                  className="hidden"
                  onChange={(e) => {
                    const f = e.target.files?.[0];
                    if (f) void handleUploadFile(pad, f);
                    e.target.value = '';
                  }}
                />
              </div>
            </div>
          );
        })}
      </div>
    </section>
  );
}
