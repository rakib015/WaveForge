import { useRef, useState } from 'react';
import {
  Disc,
  FolderOpen,
  Headphones,
  Mic,
  Music,
  Pause,
  Play,
  Repeat,
  RotateCcw,
  Square,
  Upload,
  Volume2,
} from 'lucide-react';
import {
  decodeAudioFileTo48kWav,
  fmtDuration,
  musicPause,
  musicPlay,
  openRecordingsFolder,
  restoreMusicBuiltin,
  studioRecordStart,
  studioRecordStop,
  uploadMusicTrack,
} from '../api';
import type { MusicDeckConfig, TelemetryFrame } from '../types';

interface MixerRecorderPanelProps {
  musicConfig: MusicDeckConfig;
  telemetry: TelemetryFrame;
  onChangeMusicConfig: (next: MusicDeckConfig) => void;
}

export function MixerRecorderPanel({
  musicConfig,
  telemetry,
  onChangeMusicConfig,
}: MixerRecorderPanelProps) {
  const [dualTrack, setDualTrack] = useState(true);
  const [uploading, setUploading] = useState(false);
  const [dragOver, setDragOver] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const fileRef = useRef<HTMLInputElement>(null);

  const music = telemetry.music;
  const srec = telemetry.studio_recorder;
  const duckPct = Math.min(Math.max((Math.abs(music.duck_gr_db ?? 0) / 24) * 100, 0), 100);
  const progPct =
    music.duration_seconds > 0
      ? Math.min(100, (music.position_seconds / music.duration_seconds) * 100)
      : 0;

  const handleUpload = async (file: File) => {
    setErrorMsg(null);
    setUploading(true);
    try {
      const wav = await decodeAudioFileTo48kWav(file, 180.0);
      const baseName = file.name.replace(/\.[^.]+$/, '').slice(0, 42);
      await uploadMusicTrack(baseName || 'Custom Bed', wav);
    } catch (e) {
      setErrorMsg(`Could not load "${file.name}": ${String(e)}`);
    } finally {
      setUploading(false);
    }
  };

  return (
    <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
      {/* Background Music Bed + Sidechain Auto-Ducking */}
      <section
        onDragOver={(e) => {
          e.preventDefault();
          setDragOver(true);
        }}
        onDragLeave={() => setDragOver(false)}
        onDrop={(e) => {
          e.preventDefault();
          setDragOver(false);
          const f = e.dataTransfer.files?.[0];
          if (f) void handleUpload(f);
        }}
        className={`rounded-xl border bg-obsidian-900 p-5 shadow-lg flex flex-col gap-4 transition ${
          dragOver ? 'border-cyan-400 ring-2 ring-cyan-400/40' : 'border-obsidian-700/80'
        }`}
      >
        <div className="flex items-start justify-between gap-3 border-b border-obsidian-800 pb-3">
          <div className="flex items-center gap-2.5">
            <div className="flex h-9 w-9 items-center justify-center rounded-lg bg-cyan-500/15 text-cyan-300 ring-1 ring-cyan-400/40">
              <Music className="h-4.5 w-4.5" />
            </div>
            <div>
              <h2 className="text-xs font-bold uppercase tracking-widest text-slate-100">
                Background Music Bed &amp; Auto-Ducking
              </h2>
              <p className="text-[11px] text-slate-400">
                Automatically ducks music when you speak — built-in Lo-Fi bed or drop any track (up to 3 min)
              </p>
            </div>
          </div>
        </div>

        {/* Now Playing Deck */}
        <div className="rounded-xl bg-obsidian-950 p-4 ring-1 ring-obsidian-800 space-y-3">
          <div className="flex items-center justify-between gap-3">
            <div className="min-w-0">
              <div className="text-[10px] font-semibold uppercase tracking-wider text-cyan-300">
                {music.playing ? 'Now Playing' : 'Ready'}
              </div>
              <div className="text-sm font-bold text-slate-100 truncate">
                {uploading ? 'Decoding & uploading...' : music.track_name}
              </div>
            </div>
            <div className="flex items-center gap-2 shrink-0">
              <button
                onClick={() => (music.playing ? void musicPause() : void musicPlay())}
                className={`flex h-10 w-10 items-center justify-center rounded-full ring-1 transition ${
                  music.playing
                    ? 'bg-cyan-400 text-obsidian-950 ring-cyan-300 shadow-[0_0_18px_rgba(34,211,238,0.45)]'
                    : 'bg-obsidian-800 text-slate-100 ring-obsidian-600 hover:bg-obsidian-750'
                }`}
                title={music.playing ? 'Pause music bed' : 'Play music bed'}
              >
                {music.playing ? <Pause className="h-4 w-4 fill-current" /> : <Play className="h-4 w-4 fill-current ml-0.5" />}
              </button>
              <button
                onClick={() =>
                  onChangeMusicConfig({ ...musicConfig, loop_enabled: !musicConfig.loop_enabled })
                }
                className={`flex h-9 w-9 items-center justify-center rounded-lg ring-1 transition ${
                  musicConfig.loop_enabled
                    ? 'bg-emerald-500/20 text-emerald-300 ring-emerald-500/40'
                    : 'bg-obsidian-800 text-slate-500 ring-obsidian-700'
                }`}
                title="Loop music track"
              >
                <Repeat className="h-4 w-4" />
              </button>
            </div>
          </div>

          <div className="space-y-1">
            <div className="h-1.5 w-full rounded-full bg-obsidian-800 overflow-hidden">
              <div
                className="h-full rounded-full bg-gradient-to-r from-cyan-400 to-emerald-400 transition-all duration-150"
                style={{ width: `${progPct}%` }}
              />
            </div>
            <div className="flex justify-between font-mono text-[10px] text-slate-500">
              <span>{fmtDuration(music.position_seconds)}</span>
              <span>{fmtDuration(music.duration_seconds)}</span>
            </div>
          </div>

          <div className="flex flex-wrap gap-2">
            <button
              onClick={() => fileRef.current?.click()}
              disabled={uploading}
              className="flex items-center gap-1.5 rounded-lg bg-obsidian-800 px-3 py-1.5 text-xs font-semibold text-slate-200 ring-1 ring-obsidian-600 hover:text-cyan-300 transition"
            >
              <Upload className="h-3.5 w-3.5" /> Load MP3 / WAV / OGG / M4A
            </button>
            {music.is_custom && (
              <button
                onClick={() => void restoreMusicBuiltin()}
                className="flex items-center gap-1.5 rounded-lg bg-obsidian-800 px-3 py-1.5 text-xs text-slate-400 ring-1 ring-obsidian-700 hover:text-amber-300 transition"
              >
                <RotateCcw className="h-3.5 w-3.5" /> Use Built-In Lo-Fi
              </button>
            )}
            <input
              ref={fileRef}
              type="file"
              accept="audio/*,.mp3,.wav,.ogg,.m4a,.flac,.webm"
              className="hidden"
              onChange={(e) => {
                const f = e.target.files?.[0];
                if (f) void handleUpload(f);
                e.target.value = '';
              }}
            />
          </div>
        </div>

        {errorMsg && (
          <div className="rounded-lg bg-rose-500/10 px-3 py-2 text-xs text-rose-300 ring-1 ring-rose-500/30">
            {errorMsg}
          </div>
        )}

        {/* Routing & Volume */}
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <div className="space-y-1.5">
            <div className="flex items-center justify-between text-xs">
              <span className="flex items-center gap-1.5 text-slate-300 font-medium">
                <Volume2 className="h-3.5 w-3.5 text-cyan-300" /> Music Volume
              </span>
              <span className="font-mono text-slate-200">{Math.round(musicConfig.volume * 100)}%</span>
            </div>
            <input
              type="range"
              min={0}
              max={1.5}
              step={0.02}
              value={musicConfig.volume}
              onChange={(e) =>
                onChangeMusicConfig({ ...musicConfig, volume: parseFloat(e.target.value) })
              }
              className="studio-slider"
            />
          </div>
          <div className="flex items-end gap-2">
            <button
              onClick={() =>
                onChangeMusicConfig({ ...musicConfig, route_to_mic: !musicConfig.route_to_mic })
              }
              className={`flex-1 flex items-center justify-center gap-1.5 rounded-lg py-1.5 text-xs font-semibold ring-1 transition ${
                musicConfig.route_to_mic
                  ? 'bg-emerald-500/15 text-emerald-300 ring-emerald-500/40'
                  : 'bg-obsidian-850 text-slate-500 ring-obsidian-700'
              }`}
            >
              <Mic className="h-3.5 w-3.5" /> To Mic
            </button>
            <button
              onClick={() =>
                onChangeMusicConfig({
                  ...musicConfig,
                  route_to_monitor: !musicConfig.route_to_monitor,
                })
              }
              className={`flex-1 flex items-center justify-center gap-1.5 rounded-lg py-1.5 text-xs font-semibold ring-1 transition ${
                musicConfig.route_to_monitor
                  ? 'bg-cyan-500/15 text-cyan-300 ring-cyan-500/40'
                  : 'bg-obsidian-850 text-slate-500 ring-obsidian-700'
              }`}
            >
              <Headphones className="h-3.5 w-3.5" /> To Phones
            </button>
          </div>
        </div>

        {/* Sidechain Auto-Ducking */}
        <div className="rounded-xl bg-obsidian-850/90 p-3.5 ring-1 ring-obsidian-700 space-y-3">
          <div className="flex items-center justify-between">
            <div>
              <div className="text-xs font-bold text-slate-100">Sidechain Voice Auto-Ducking</div>
              <div className="text-[10px] text-slate-400">
                Smoothly lowers music while you speak, rises back during pauses
              </div>
            </div>
            <button
              onClick={() =>
                onChangeMusicConfig({
                  ...musicConfig,
                  ducking_enabled: !musicConfig.ducking_enabled,
                })
              }
              className={`h-5 w-9 rounded-full p-0.5 transition ring-1 ${
                musicConfig.ducking_enabled
                  ? 'bg-emerald-500/25 ring-emerald-400/50'
                  : 'bg-obsidian-950 ring-obsidian-700'
              }`}
            >
              <div
                className={`h-3.5 w-3.5 rounded-full transition-transform ${
                  musicConfig.ducking_enabled
                    ? 'translate-x-4 bg-emerald-400'
                    : 'translate-x-0 bg-slate-500'
                }`}
              />
            </button>
          </div>

          <div className="grid grid-cols-2 gap-4">
            <div className="space-y-1">
              <div className="flex justify-between text-[11px]">
                <span className="text-slate-400">Duck Depth</span>
                <span className="font-mono text-slate-200">
                  {musicConfig.duck_depth_db.toFixed(1)} dB
                </span>
              </div>
              <input
                type="range"
                min={-24}
                max={-3}
                step={0.5}
                value={musicConfig.duck_depth_db}
                disabled={!musicConfig.ducking_enabled}
                onChange={(e) =>
                  onChangeMusicConfig({
                    ...musicConfig,
                    duck_depth_db: parseFloat(e.target.value),
                  })
                }
                className="studio-slider"
              />
            </div>
            <div className="space-y-1">
              <div className="flex justify-between text-[11px]">
                <span className="text-slate-400">Return Speed</span>
                <span className="font-mono text-slate-200">
                  {Math.round(musicConfig.duck_release_ms)} ms
                </span>
              </div>
              <input
                type="range"
                min={120}
                max={1200}
                step={20}
                value={musicConfig.duck_release_ms}
                disabled={!musicConfig.ducking_enabled}
                onChange={(e) =>
                  onChangeMusicConfig({
                    ...musicConfig,
                    duck_release_ms: parseFloat(e.target.value),
                  })
                }
                className="studio-slider"
              />
            </div>
          </div>

          <div className="space-y-1">
            <div className="flex justify-between text-[10px]">
              <span className="text-slate-400">Live Ducking Reduction</span>
              <span className="font-mono text-amber-300">
                {(music.duck_gr_db ?? 0) < -0.1 ? `${music.duck_gr_db.toFixed(1)} dB` : '0.0 dB'}
              </span>
            </div>
            <div className="h-2 w-full rounded-sm bg-obsidian-950 ring-1 ring-obsidian-800 overflow-hidden flex justify-end">
              <div
                className="h-full bg-amber-400 transition-all duration-75"
                style={{ width: `${duckPct}%` }}
              />
            </div>
          </div>
        </div>
      </section>

      {/* Unlimited Studio WAV Voice Recorder */}
      <section className="rounded-xl border border-obsidian-700/80 bg-obsidian-900 p-5 shadow-lg flex flex-col gap-4">
        <div className="flex items-start justify-between gap-3 border-b border-obsidian-800 pb-3">
          <div className="flex items-center gap-2.5">
            <div
              className={`flex h-9 w-9 items-center justify-center rounded-lg ring-1 ${
                srec.recording
                  ? 'bg-rose-500/20 text-rose-300 ring-rose-400/60 animate-pulse'
                  : 'bg-purple-500/15 text-purple-300 ring-purple-400/40'
              }`}
            >
              <Disc className="h-4.5 w-4.5" />
            </div>
            <div>
              <h2 className="text-xs font-bold uppercase tracking-widest text-slate-100">
                Studio WAV Voice Recorder
              </h2>
              <p className="text-[11px] text-slate-400">
                Unlimited 48 kHz 16-bit lossless PCM recording directly to disk — ideal for podcasts &amp; voiceovers
              </p>
            </div>
          </div>
        </div>

        <div className="flex flex-col items-center justify-center rounded-xl bg-obsidian-950 p-6 ring-1 ring-obsidian-800 gap-4 flex-1">
          <div className="text-center">
            <div className="text-[10px] font-bold uppercase tracking-widest text-slate-500 mb-1">
              {srec.recording ? 'RECORDING LIVE' : 'STANDBY'}
            </div>
            <div
              className={`font-mono text-5xl font-bold tracking-tight tabular-nums ${
                srec.recording ? 'text-rose-400 drop-shadow-[0_0_16px_rgba(244,63,94,0.45)]' : 'text-slate-200'
              }`}
            >
              {fmtDuration(srec.elapsed_seconds)}
            </div>
          </div>

          <div className="flex items-center gap-3">
            {srec.recording ? (
              <button
                onClick={() => void studioRecordStop()}
                className="flex items-center gap-2 rounded-xl bg-rose-500 px-6 py-3 text-sm font-bold text-white shadow-[0_0_24px_rgba(244,63,94,0.4)] hover:bg-rose-400 transition"
              >
                <Square className="h-4 w-4 fill-current" /> Stop &amp; Save WAV
              </button>
            ) : (
              <button
                onClick={() => void studioRecordStart(dualTrack)}
                className="flex items-center gap-2 rounded-xl bg-gradient-to-r from-cyan-500 to-emerald-500 px-6 py-3 text-sm font-bold text-obsidian-950 shadow-[0_0_24px_rgba(34,211,238,0.3)] hover:opacity-90 transition"
              >
                <span className="h-3 w-3 rounded-full bg-rose-600 ring-2 ring-white/80" />
                Start Studio Recording
              </button>
            )}
          </div>

          <label className="flex items-center gap-2 text-xs text-slate-300 cursor-pointer">
            <input
              type="checkbox"
              checked={dualTrack}
              disabled={srec.recording}
              onChange={(e) => setDualTrack(e.target.checked)}
              className="accent-cyan-400"
            />
            Also save clean unprocessed <span className="font-mono text-cyan-300">_raw.wav</span> backup track
          </label>
        </div>

        <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl bg-obsidian-850/90 px-4 py-3 ring-1 ring-obsidian-700 text-xs">
          <div className="min-w-0">
            <div className="text-[10px] uppercase tracking-wider text-slate-500">Save Location</div>
            <div className="font-mono text-[11px] text-slate-300 truncate">{srec.output_dir}</div>
            {srec.last_file && (
              <div className="text-[10px] text-emerald-300 font-mono truncate mt-0.5">
                Last saved: {srec.last_file}
              </div>
            )}
          </div>
          <button
            onClick={() => void openRecordingsFolder()}
            className="flex items-center gap-1.5 rounded-lg bg-obsidian-800 px-3 py-1.5 text-xs font-semibold text-slate-200 ring-1 ring-obsidian-600 hover:text-cyan-300 transition shrink-0"
          >
            <FolderOpen className="h-3.5 w-3.5" /> Open Folder
          </button>
        </div>
      </section>
    </div>
  );
}
