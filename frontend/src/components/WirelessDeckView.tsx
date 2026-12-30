import {
  Disc,
  Flame,
  Mic,
  MicOff,
  Music,
  Pause,
  Play,
  Power,
  Square,
  X,
} from 'lucide-react';
import {
  applyPreset,
  musicPause,
  musicPlay,
  putParams,
  stopSoundboard,
  studioRecordStart,
  studioRecordStop,
  triggerSoundboard,
} from '../api';
import type { DspParams, Preset, SoundboardPadInfo, TelemetryFrame } from '../types';

interface WirelessDeckViewProps {
  params: DspParams;
  presets: Preset[];
  activePresetId: string;
  pads: SoundboardPadInfo[];
  telemetry: TelemetryFrame;
  onParamsUpdated: (next: DspParams) => void;
  onPresetApplied: (id: string, next: DspParams) => void;
}

/** Touch-optimized full-screen Wireless Stream Deck view served at `#deck`. */
export function WirelessDeckView({
  params,
  presets,
  activePresetId,
  pads,
  telemetry,
  onParamsUpdated,
  onPresetApplied,
}: WirelessDeckViewProps) {
  const creativeOn = params.voice_fx.enabled || params.reverb.enabled || params.delay.enabled;
  const meterPct = Math.min(Math.max(((telemetry.output_peak_db + 60) / 60) * 100, 0), 100);

  const toggleMute = () => {
    const next = { ...params, mute: !params.mute };
    onParamsUpdated(next);
    void putParams(next);
  };

  const toggleBypass = () => {
    const next = { ...params, bypass: !params.bypass };
    onParamsUpdated(next);
    void putParams(next);
  };

  const killFx = () => {
    const next = {
      ...params,
      voice_fx: { ...params.voice_fx, enabled: false, preset: 'natural' },
      reverb: { ...params.reverb, enabled: false },
      delay: { ...params.delay, enabled: false },
    };
    onParamsUpdated(next);
    void putParams(next);
  };

  const toggleDemonic = () => {
    const on = !(params.voice_fx.enabled && params.voice_fx.preset === 'demonic');
    const next: DspParams = {
      ...params,
      voice_fx: {
        ...params.voice_fx,
        enabled: on,
        preset: on ? 'demonic' : 'natural',
        pitch_semitones: on ? -4.5 : 0,
        sub_octave_mix: on ? 0.72 : 0,
        drive: on ? 0.48 : 0,
        ring_mod_hz: 58,
        ring_mod_mix: on ? 0.16 : 0,
      },
    };
    onParamsUpdated(next);
    void putParams(next);
  };

  return (
    <div className="min-h-screen bg-obsidian-950 text-slate-100 p-3 flex flex-col gap-3 max-w-lg mx-auto">
      {/* Compact Header + Live Meter Strip */}
      <div className="rounded-xl bg-obsidian-900 p-3 ring-1 ring-obsidian-700 space-y-2">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            <span className="h-2.5 w-2.5 rounded-full bg-emerald-400 shadow-[0_0_8px_#34d399]" />
            <span className="text-sm font-bold tracking-wide">WAVEFORGE DECK</span>
          </div>
          <span className="font-mono text-[11px] text-cyan-300">
            {telemetry.latency_ms > 0 ? `${telemetry.latency_ms.toFixed(0)}ms` : '--'}
          </span>
        </div>
        <div className="h-2 w-full rounded-full bg-obsidian-950 overflow-hidden">
          <div
            className="h-full rounded-full bg-gradient-to-r from-emerald-400 via-amber-400 to-rose-500 transition-all duration-75"
            style={{ width: `${meterPct}%` }}
          />
        </div>
      </div>

      {/* Primary Big Touch Tiles */}
      <div className="grid grid-cols-2 gap-2.5">
        <button
          onClick={toggleMute}
          className={`flex flex-col items-center justify-center gap-2 rounded-2xl py-5 text-sm font-bold ring-2 transition active:scale-95 ${
            params.mute
              ? 'bg-rose-500/25 text-rose-200 ring-rose-500 shadow-[0_0_24px_rgba(244,63,94,0.35)]'
              : 'bg-obsidian-900 text-emerald-300 ring-emerald-500/50'
          }`}
        >
          {params.mute ? <MicOff className="h-7 w-7" /> : <Mic className="h-7 w-7" />}
          <span>{params.mute ? 'MIC MUTED' : 'MIC LIVE'}</span>
        </button>

        <button
          onClick={() =>
            telemetry.studio_recorder.recording
              ? void studioRecordStop()
              : void studioRecordStart(true)
          }
          className={`flex flex-col items-center justify-center gap-2 rounded-2xl py-5 text-sm font-bold ring-2 transition active:scale-95 ${
            telemetry.studio_recorder.recording
              ? 'bg-rose-500/30 text-white ring-rose-400 animate-pulse'
              : 'bg-obsidian-900 text-purple-300 ring-purple-500/40'
          }`}
        >
          {telemetry.studio_recorder.recording ? (
            <Square className="h-7 w-7 fill-current" />
          ) : (
            <Disc className="h-7 w-7" />
          )}
          <span>{telemetry.studio_recorder.recording ? 'STOP REC' : 'STUDIO REC'}</span>
        </button>
      </div>

      {/* Secondary Quick Actions */}
      <div className="grid grid-cols-4 gap-2">
        <button
          onClick={toggleBypass}
          className={`flex flex-col items-center justify-center gap-1 rounded-xl py-3 text-[11px] font-bold ring-1 active:scale-95 transition ${
            params.bypass
              ? 'bg-amber-500/25 text-amber-200 ring-amber-400'
              : 'bg-obsidian-900 text-slate-300 ring-obsidian-700'
          }`}
        >
          <Power className="h-4 w-4" />
          {params.bypass ? 'BYP' : 'FX ON'}
        </button>
        <button
          onClick={toggleDemonic}
          className={`flex flex-col items-center justify-center gap-1 rounded-xl py-3 text-[11px] font-bold ring-1 active:scale-95 transition ${
            params.voice_fx.enabled && params.voice_fx.preset === 'demonic'
              ? 'bg-rose-500/25 text-rose-200 ring-rose-400'
              : 'bg-obsidian-900 text-slate-300 ring-obsidian-700'
          }`}
        >
          <Flame className="h-4 w-4" />
          Demon
        </button>
        <button
          onClick={() => (telemetry.music.playing ? void musicPause() : void musicPlay())}
          className={`flex flex-col items-center justify-center gap-1 rounded-xl py-3 text-[11px] font-bold ring-1 active:scale-95 transition ${
            telemetry.music.playing
              ? 'bg-cyan-500/25 text-cyan-200 ring-cyan-400'
              : 'bg-obsidian-900 text-slate-300 ring-obsidian-700'
          }`}
        >
          {telemetry.music.playing ? <Pause className="h-4 w-4" /> : <Music className="h-4 w-4" />}
          Music
        </button>
        <button
          onClick={killFx}
          disabled={!creativeOn}
          className="flex flex-col items-center justify-center gap-1 rounded-xl bg-obsidian-900 py-3 text-[11px] font-bold text-rose-300 ring-1 ring-obsidian-700 disabled:opacity-35 active:scale-95 transition"
        >
          <X className="h-4 w-4" />
          Kill FX
        </button>
      </div>

      {/* Presets Strip */}
      <div className="flex gap-1.5 overflow-x-auto pb-1">
        {presets.slice(0, 5).map((p) => (
          <button
            key={p.id}
            onClick={() => {
              applyPreset(p.id)
                .then((res) => onPresetApplied(res.id, res.params))
                .catch(() => {});
            }}
            className={`shrink-0 rounded-full px-3 py-1.5 text-[11px] font-semibold ring-1 transition ${
              activePresetId === p.id
                ? 'bg-cyan-500/20 text-cyan-200 ring-cyan-400/60'
                : 'bg-obsidian-900 text-slate-400 ring-obsidian-700'
            }`}
          >
            {p.name}
          </button>
        ))}
      </div>

      {/* 12 Soundboard Touch Pads */}
      <div className="flex items-center justify-between">
        <span className="text-[11px] font-bold uppercase tracking-widest text-slate-400">
          Soundboard Pads
        </span>
        <button
          onClick={() => void stopSoundboard()}
          className="flex items-center gap-1 rounded-md bg-rose-500/20 px-2.5 py-1 text-[10px] font-bold text-rose-200 ring-1 ring-rose-500/40"
        >
          <Square className="h-2.5 w-2.5 fill-current" /> Stop All
        </button>
      </div>

      <div className="grid grid-cols-3 gap-2 flex-1">
        {pads.map((pad) => {
          const active = telemetry.active_soundboard_pads?.includes(pad.id);
          return (
            <button
              key={pad.id}
              onClick={() => pad.has_audio && void triggerSoundboard(pad.id)}
              disabled={!pad.has_audio}
              className={`flex flex-col items-center justify-center gap-1 rounded-xl p-2.5 text-center ring-1 active:scale-95 transition min-h-[74px] ${
                active
                  ? 'bg-obsidian-750 ring-2'
                  : 'bg-obsidian-900 ring-obsidian-700 disabled:opacity-35'
              }`}
              style={
                active
                  ? { borderColor: pad.color, boxShadow: `0 0 18px ${pad.color}55` }
                  : { borderTop: `3px solid ${pad.has_audio ? pad.color : '#334155'}` }
              }
            >
              <Play className="h-3.5 w-3.5" style={{ color: pad.has_audio ? pad.color : '#475569' }} />
              <span className="text-[11px] font-bold leading-tight text-slate-100 line-clamp-2">
                {pad.name}
              </span>
            </button>
          );
        })}
      </div>
    </div>
  );
}
