import { Flame, Megaphone, Radio, RotateCcw, Sparkles, Timer, Waves } from 'lucide-react';
import type { DelayParams, DspParams, ReverbParams, VoiceFxParams } from '../types';

interface VoiceFxPanelProps {
  params: DspParams;
  onChangeParams: (next: DspParams) => void;
}

interface CharacterPreset {
  id: string;
  name: string;
  tag: string;
  desc: string;
  color: string;
  fx: VoiceFxParams;
  reverb?: Partial<ReverbParams>;
}

const CHARACTER_PRESETS: CharacterPreset[] = [
  {
    id: 'natural',
    name: 'Natural',
    tag: 'Off',
    desc: 'Clean studio voice',
    color: '#94a3b8',
    fx: {
      enabled: false,
      preset: 'natural',
      pitch_semitones: 0,
      sub_octave_mix: 0,
      drive: 0,
      ring_mod_hz: 110,
      ring_mod_mix: 0,
      bitcrush: 0,
      wobble_hz: 4.5,
      wobble_depth: 0,
      radio_filter: false,
      mix: 1,
    },
  },
  {
    id: 'demonic',
    name: 'DemonicFX',
    tag: 'Elgato $14.99 → Free',
    desc: 'Deep underworld monster',
    color: '#fb7185',
    fx: {
      enabled: true,
      preset: 'demonic',
      pitch_semitones: -4.5,
      sub_octave_mix: 0.72,
      drive: 0.48,
      ring_mod_hz: 58,
      ring_mod_mix: 0.16,
      bitcrush: 0.08,
      wobble_hz: 2.8,
      wobble_depth: 0.18,
      radio_filter: false,
      mix: 1,
    },
    reverb: { enabled: true, space: 'cathedral', room_size: 0.86, damping: 0.35, pre_delay_ms: 28, mix: 0.28 },
  },
  {
    id: 'radio',
    name: 'Tactical Radio',
    tag: 'Comms',
    desc: 'Military / CoD headset',
    color: '#fbbf24',
    fx: {
      enabled: true,
      preset: 'radio',
      pitch_semitones: 0,
      sub_octave_mix: 0,
      drive: 0.38,
      ring_mod_hz: 120,
      ring_mod_mix: 0,
      bitcrush: 0.22,
      wobble_hz: 4,
      wobble_depth: 0,
      radio_filter: true,
      mix: 1,
    },
  },
  {
    id: 'robot',
    name: 'Cyber Robot',
    tag: 'Synth',
    desc: 'Metallic android ring mod',
    color: '#22d3ee',
    fx: {
      enabled: true,
      preset: 'robot',
      pitch_semitones: -0.5,
      sub_octave_mix: 0.12,
      drive: 0.15,
      ring_mod_hz: 145,
      ring_mod_mix: 0.65,
      bitcrush: 0.32,
      wobble_hz: 6,
      wobble_depth: 0,
      radio_filter: false,
      mix: 0.95,
    },
  },
  {
    id: 'megaphone',
    name: 'Megaphone',
    tag: 'PA',
    desc: 'Driven crowd bullhorn',
    color: '#f97316',
    fx: {
      enabled: true,
      preset: 'megaphone',
      pitch_semitones: 0.5,
      sub_octave_mix: 0,
      drive: 0.72,
      ring_mod_hz: 110,
      ring_mod_mix: 0,
      bitcrush: 0.14,
      wobble_hz: 4,
      wobble_depth: 0,
      radio_filter: true,
      mix: 1,
    },
  },
  {
    id: 'titan',
    name: 'Titan Giant',
    tag: 'Deep',
    desc: 'Huge cinematic colossus',
    color: '#a78bfa',
    fx: {
      enabled: true,
      preset: 'titan',
      pitch_semitones: -6.5,
      sub_octave_mix: 0.45,
      drive: 0.18,
      ring_mod_hz: 80,
      ring_mod_mix: 0,
      bitcrush: 0,
      wobble_hz: 2,
      wobble_depth: 0,
      radio_filter: false,
      mix: 1,
    },
    reverb: { enabled: true, space: 'hall', room_size: 0.78, damping: 0.42, pre_delay_ms: 22, mix: 0.24 },
  },
  {
    id: 'helium',
    name: 'Helium',
    tag: 'High',
    desc: 'Playful chipmunk pitch',
    color: '#34d399',
    fx: {
      enabled: true,
      preset: 'helium',
      pitch_semitones: 7.5,
      sub_octave_mix: 0,
      drive: 0,
      ring_mod_hz: 110,
      ring_mod_mix: 0,
      bitcrush: 0,
      wobble_hz: 5,
      wobble_depth: 0.08,
      radio_filter: false,
      mix: 1,
    },
  },
  {
    id: 'alien',
    name: 'Alien Space',
    tag: 'Sci-Fi',
    desc: 'Warped cosmic transmission',
    color: '#e879f9',
    fx: {
      enabled: true,
      preset: 'alien',
      pitch_semitones: 2.5,
      sub_octave_mix: 0.18,
      drive: 0.1,
      ring_mod_hz: 72,
      ring_mod_mix: 0.32,
      bitcrush: 0,
      wobble_hz: 7.2,
      wobble_depth: 0.65,
      radio_filter: false,
      mix: 0.92,
    },
  },
  {
    id: '8bit',
    name: 'Retro 8-Bit',
    tag: 'Lo-Fi',
    desc: 'Classic arcade console',
    color: '#38bdf8',
    fx: {
      enabled: true,
      preset: '8bit',
      pitch_semitones: 1.5,
      sub_octave_mix: 0,
      drive: 0.25,
      ring_mod_hz: 100,
      ring_mod_mix: 0.08,
      bitcrush: 0.82,
      wobble_hz: 4,
      wobble_depth: 0,
      radio_filter: false,
      mix: 1,
    },
  },
];

const REVERB_SPACES: Array<{ id: string; name: string; params: Partial<ReverbParams> }> = [
  { id: 'booth', name: 'Studio Booth', params: { room_size: 0.24, damping: 0.72, pre_delay_ms: 4, mix: 0.14 } },
  { id: 'warm_room', name: 'Warm Room', params: { room_size: 0.45, damping: 0.55, pre_delay_ms: 14, mix: 0.20 } },
  { id: 'plate', name: 'Vocal Plate', params: { room_size: 0.64, damping: 0.25, pre_delay_ms: 18, mix: 0.24 } },
  { id: 'hall', name: 'Concert Hall', params: { room_size: 0.80, damping: 0.42, pre_delay_ms: 28, mix: 0.30 } },
  { id: 'cathedral', name: 'Cathedral', params: { room_size: 0.93, damping: 0.32, pre_delay_ms: 42, mix: 0.36 } },
  { id: 'bathroom', name: 'Tile Room', params: { room_size: 0.58, damping: 0.12, pre_delay_ms: 6, mix: 0.32 } },
];

function SliderRow({
  label,
  value,
  min,
  max,
  step,
  display,
  color,
  disabled,
  onChange,
}: {
  label: string;
  value: number;
  min: number;
  max: number;
  step: number;
  display: string;
  color: string;
  disabled?: boolean;
  onChange: (v: number) => void;
}) {
  return (
    <div className="space-y-1">
      <div className="flex items-center justify-between text-[11px]">
        <span className="text-slate-400 font-medium">{label}</span>
        <span className="font-mono text-slate-200 tabular-nums">{display}</span>
      </div>
      <input
        type="range"
        min={min}
        max={max}
        step={step}
        value={value}
        disabled={disabled}
        onChange={(e) => onChange(parseFloat(e.target.value))}
        className="studio-slider"
        style={
          {
            '--thumb-color': color,
            '--thumb-glow': `${color}77`,
          } as React.CSSProperties
        }
      />
    </div>
  );
}

export function VoiceFxPanel({ params, onChangeParams }: VoiceFxPanelProps) {
  const fx = params.voice_fx;
  const rev = params.reverb;
  const dly = params.delay;

  const setFx = (patch: Partial<VoiceFxParams>) =>
    onChangeParams({ ...params, voice_fx: { ...fx, ...patch } });
  const setRev = (patch: Partial<ReverbParams>) =>
    onChangeParams({ ...params, reverb: { ...rev, ...patch } });
  const setDly = (patch: Partial<DelayParams>) =>
    onChangeParams({ ...params, delay: { ...dly, ...patch } });

  const resetAllCreativeFx = () => {
    onChangeParams({
      ...params,
      voice_fx: CHARACTER_PRESETS[0].fx,
      reverb: { ...rev, enabled: false },
      delay: { ...dly, enabled: false },
    });
  };

  return (
    <div className="flex flex-col gap-3">
      {/* Character Voice Presets Grid */}
      <section className="rounded-xl border border-obsidian-700/80 bg-obsidian-900 p-4 shadow-lg">
        <div className="flex flex-wrap items-center justify-between gap-2 mb-3">
          <div className="flex items-center gap-2">
            <Flame className="h-4 w-4 text-rose-400" />
            <div>
              <h2 className="text-xs font-bold uppercase tracking-widest text-slate-100">
                Voice Changer &amp; Character FX
              </h2>
              <p className="text-[11px] text-slate-400">
                Free replacements for Elgato DemonicFX ($14.99), Morphento ($34.99), Just Pitch ($14.99) &amp; Radio Mods
              </p>
            </div>
          </div>
          <button
            onClick={resetAllCreativeFx}
            className="flex items-center gap-1.5 rounded-lg bg-obsidian-800 px-3 py-1.5 text-xs font-semibold text-slate-200 ring-1 ring-obsidian-600 hover:bg-obsidian-750 hover:text-cyan-300 transition"
          >
            <RotateCcw className="h-3.5 w-3.5" /> Reset All FX Off
          </button>
        </div>

        <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-5 xl:grid-cols-9 gap-2">
          {CHARACTER_PRESETS.map((p) => {
            const active =
              (p.id === 'natural' && !fx.enabled) ||
              (fx.enabled && fx.preset === p.id);
            return (
              <button
                key={p.id}
                onClick={() =>
                  onChangeParams({
                    ...params,
                    voice_fx: p.fx,
                    reverb: p.reverb ? { ...rev, ...p.reverb } : rev,
                  })
                }
                className={`flex flex-col items-start gap-1 rounded-xl p-2.5 text-left ring-1 transition ${
                  active
                    ? 'bg-obsidian-750 ring-2 shadow-lg'
                    : 'bg-obsidian-850/90 ring-obsidian-800 hover:bg-obsidian-800 hover:ring-obsidian-600'
                }`}
                style={
                  active
                    ? {
                        borderColor: p.color,
                        boxShadow: `0 0 18px ${p.color}33`,
                      }
                    : undefined
                }
              >
                <div className="flex w-full items-center justify-between gap-1">
                  <span
                    className="h-2.5 w-2.5 rounded-full shrink-0"
                    style={{ backgroundColor: active ? p.color : '#475569' }}
                  />
                  <span className="text-[9px] font-mono text-slate-500 truncate">{p.tag}</span>
                </div>
                <div className="text-xs font-bold text-slate-100 leading-tight">{p.name}</div>
                <div className="text-[10px] text-slate-400 leading-tight line-clamp-1">{p.desc}</div>
              </button>
            );
          })}
        </div>
      </section>

      {/* Detail Controls: Pitch/Morph | ReverbFX | Echo Delay */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-3">
        {/* Pitch & Modulator */}
        <section className="rounded-xl border border-obsidian-700/80 bg-obsidian-900 p-4 shadow-lg flex flex-col gap-3">
          <div className="flex items-center justify-between border-b border-obsidian-800 pb-2.5">
            <div className="flex items-center gap-2">
              <Sparkles className="h-4 w-4 text-cyan-300" />
              <div>
                <h3 className="text-xs font-bold uppercase tracking-wider text-slate-100">
                  Pitch &amp; Voice Morpher
                </h3>
                <p className="text-[10px] text-slate-500">Dual-tap Hann pitch shift + modulators</p>
              </div>
            </div>
            <button
              onClick={() => setFx({ enabled: !fx.enabled })}
              className={`h-5 w-9 rounded-full p-0.5 transition ring-1 ${
                fx.enabled
                  ? 'bg-emerald-500/25 ring-emerald-400/50'
                  : 'bg-obsidian-950 ring-obsidian-700'
              }`}
            >
              <div
                className={`h-3.5 w-3.5 rounded-full transition-transform ${
                  fx.enabled ? 'translate-x-4 bg-emerald-400' : 'translate-x-0 bg-slate-500'
                }`}
              />
            </button>
          </div>

          <div className="grid grid-cols-2 gap-x-4 gap-y-2.5">
            <SliderRow
              label="Pitch Shift"
              value={fx.pitch_semitones}
              min={-12}
              max={12}
              step={0.5}
              display={`${fx.pitch_semitones > 0 ? '+' : ''}${fx.pitch_semitones.toFixed(1)} st`}
              color="#22d3ee"
              disabled={!fx.enabled}
              onChange={(v) => setFx({ pitch_semitones: v, preset: 'custom' })}
            />
            <SliderRow
              label="Sub-Octave (-12)"
              value={fx.sub_octave_mix * 100}
              min={0}
              max={100}
              step={1}
              display={`${Math.round(fx.sub_octave_mix * 100)}%`}
              color="#fb7185"
              disabled={!fx.enabled}
              onChange={(v) => setFx({ sub_octave_mix: v / 100, preset: 'custom' })}
            />
            <SliderRow
              label="Drive / Grit"
              value={fx.drive * 100}
              min={0}
              max={100}
              step={1}
              display={`${Math.round(fx.drive * 100)}%`}
              color="#f97316"
              disabled={!fx.enabled}
              onChange={(v) => setFx({ drive: v / 100, preset: 'custom' })}
            />
            <SliderRow
              label="Ring Mod Mix"
              value={fx.ring_mod_mix * 100}
              min={0}
              max={100}
              step={1}
              display={`${Math.round(fx.ring_mod_mix * 100)}%`}
              color="#38bdf8"
              disabled={!fx.enabled}
              onChange={(v) => setFx({ ring_mod_mix: v / 100, preset: 'custom' })}
            />
            <SliderRow
              label="Ring Mod Freq"
              value={fx.ring_mod_hz}
              min={20}
              max={400}
              step={1}
              display={`${Math.round(fx.ring_mod_hz)} Hz`}
              color="#38bdf8"
              disabled={!fx.enabled}
              onChange={(v) => setFx({ ring_mod_hz: v, preset: 'custom' })}
            />
            <SliderRow
              label="8-Bit Crush"
              value={fx.bitcrush * 100}
              min={0}
              max={100}
              step={1}
              display={`${Math.round(fx.bitcrush * 100)}%`}
              color="#a78bfa"
              disabled={!fx.enabled}
              onChange={(v) => setFx({ bitcrush: v / 100, preset: 'custom' })}
            />
            <SliderRow
              label="Wobble Depth"
              value={fx.wobble_depth * 100}
              min={0}
              max={100}
              step={1}
              display={`${Math.round(fx.wobble_depth * 100)}%`}
              color="#e879f9"
              disabled={!fx.enabled}
              onChange={(v) => setFx({ wobble_depth: v / 100, preset: 'custom' })}
            />
            <SliderRow
              label="FX Wet/Dry Mix"
              value={fx.mix * 100}
              min={0}
              max={100}
              step={1}
              display={`${Math.round(fx.mix * 100)}%`}
              color="#34d399"
              disabled={!fx.enabled}
              onChange={(v) => setFx({ mix: v / 100 })}
            />
          </div>

          <button
            onClick={() => setFx({ radio_filter: !fx.radio_filter, preset: 'custom' })}
            disabled={!fx.enabled}
            className={`mt-auto flex items-center justify-center gap-2 rounded-lg py-2 text-xs font-semibold ring-1 transition ${
              fx.radio_filter && fx.enabled
                ? 'bg-amber-500/20 text-amber-200 ring-amber-400/60'
                : 'bg-obsidian-850 text-slate-400 ring-obsidian-700 hover:text-slate-200'
            } disabled:opacity-40`}
          >
            {fx.radio_filter ? <Radio className="h-3.5 w-3.5" /> : <Megaphone className="h-3.5 w-3.5" />}
            Tactical Radio / Megaphone Bandpass Filter: {fx.radio_filter ? 'ON' : 'OFF'}
          </button>
        </section>

        {/* ReverbFX */}
        <section className="rounded-xl border border-obsidian-700/80 bg-obsidian-900 p-4 shadow-lg flex flex-col gap-3">
          <div className="flex items-center justify-between border-b border-obsidian-800 pb-2.5">
            <div className="flex items-center gap-2">
              <Waves className="h-4 w-4 text-purple-300" />
              <div>
                <h3 className="text-xs font-bold uppercase tracking-wider text-slate-100">
                  ReverbFX Space
                </h3>
                <p className="text-[10px] text-slate-500">Free replacement for Elgato ReverbFX ($14.99)</p>
              </div>
            </div>
            <button
              onClick={() => setRev({ enabled: !rev.enabled })}
              className={`h-5 w-9 rounded-full p-0.5 transition ring-1 ${
                rev.enabled
                  ? 'bg-emerald-500/25 ring-emerald-400/50'
                  : 'bg-obsidian-950 ring-obsidian-700'
              }`}
            >
              <div
                className={`h-3.5 w-3.5 rounded-full transition-transform ${
                  rev.enabled ? 'translate-x-4 bg-emerald-400' : 'translate-x-0 bg-slate-500'
                }`}
              />
            </button>
          </div>

          <div className="grid grid-cols-3 gap-1.5">
            {REVERB_SPACES.map((sp) => (
              <button
                key={sp.id}
                onClick={() => setRev({ enabled: true, space: sp.id, ...sp.params })}
                className={`rounded-lg px-2 py-1.5 text-[11px] font-medium ring-1 transition ${
                  rev.enabled && rev.space === sp.id
                    ? 'bg-purple-500/20 text-purple-200 ring-purple-400/60'
                    : 'bg-obsidian-850 text-slate-400 ring-obsidian-800 hover:text-slate-200'
                }`}
              >
                {sp.name}
              </button>
            ))}
          </div>

          <div className="space-y-2.5 pt-1">
            <SliderRow
              label="Room Size / Decay"
              value={rev.room_size * 100}
              min={10}
              max={96}
              step={1}
              display={`${Math.round(rev.room_size * 100)}%`}
              color="#a78bfa"
              disabled={!rev.enabled}
              onChange={(v) => setRev({ room_size: v / 100 })}
            />
            <SliderRow
              label="HF Damping"
              value={rev.damping * 100}
              min={0}
              max={95}
              step={1}
              display={`${Math.round(rev.damping * 100)}%`}
              color="#a78bfa"
              disabled={!rev.enabled}
              onChange={(v) => setRev({ damping: v / 100 })}
            />
            <SliderRow
              label="Pre-Delay"
              value={rev.pre_delay_ms}
              min={0}
              max={120}
              step={1}
              display={`${Math.round(rev.pre_delay_ms)} ms`}
              color="#a78bfa"
              disabled={!rev.enabled}
              onChange={(v) => setRev({ pre_delay_ms: v })}
            />
            <SliderRow
              label="Reverb Mix"
              value={rev.mix * 100}
              min={0}
              max={100}
              step={1}
              display={`${Math.round(rev.mix * 100)}%`}
              color="#c084fc"
              disabled={!rev.enabled}
              onChange={(v) => setRev({ mix: v / 100 })}
            />
          </div>
        </section>

        {/* Echo / Slapback Delay */}
        <section className="rounded-xl border border-obsidian-700/80 bg-obsidian-900 p-4 shadow-lg flex flex-col gap-3">
          <div className="flex items-center justify-between border-b border-obsidian-800 pb-2.5">
            <div className="flex items-center gap-2">
              <Timer className="h-4 w-4 text-emerald-300" />
              <div>
                <h3 className="text-xs font-bold uppercase tracking-wider text-slate-100">
                  Echo / Slapback Delay
                </h3>
                <p className="text-[10px] text-slate-500">Warm analog-filtered repeats</p>
              </div>
            </div>
            <button
              onClick={() => setDly({ enabled: !dly.enabled })}
              className={`h-5 w-9 rounded-full p-0.5 transition ring-1 ${
                dly.enabled
                  ? 'bg-emerald-500/25 ring-emerald-400/50'
                  : 'bg-obsidian-950 ring-obsidian-700'
              }`}
            >
              <div
                className={`h-3.5 w-3.5 rounded-full transition-transform ${
                  dly.enabled ? 'translate-x-4 bg-emerald-400' : 'translate-x-0 bg-slate-500'
                }`}
              />
            </button>
          </div>

          <div className="space-y-3 pt-1">
            <SliderRow
              label="Delay Time"
              value={dly.delay_ms}
              min={20}
              max={600}
              step={5}
              display={`${Math.round(dly.delay_ms)} ms`}
              color="#34d399"
              disabled={!dly.enabled}
              onChange={(v) => setDly({ delay_ms: v })}
            />
            <SliderRow
              label="Feedback / Repeats"
              value={dly.feedback * 100}
              min={0}
              max={82}
              step={1}
              display={`${Math.round(dly.feedback * 100)}%`}
              color="#34d399"
              disabled={!dly.enabled}
              onChange={(v) => setDly({ feedback: v / 100 })}
            />
            <SliderRow
              label="Echo Tone (Warmth)"
              value={dly.tone_hz}
              min={800}
              max={12000}
              step={100}
              display={`${(dly.tone_hz / 1000).toFixed(1)} kHz`}
              color="#2dd4bf"
              disabled={!dly.enabled}
              onChange={(v) => setDly({ tone_hz: v })}
            />
            <SliderRow
              label="Echo Mix"
              value={dly.mix * 100}
              min={0}
              max={100}
              step={1}
              display={`${Math.round(dly.mix * 100)}%`}
              color="#34d399"
              disabled={!dly.enabled}
              onChange={(v) => setDly({ mix: v / 100 })}
            />
          </div>

          <div className="mt-auto flex flex-wrap gap-1.5 pt-2">
            {[
              { name: 'Slapback', delay_ms: 95, feedback: 0.22, tone_hz: 4200, mix: 0.24 },
              { name: 'Announcer', delay_ms: 260, feedback: 0.42, tone_hz: 3200, mix: 0.28 },
              { name: 'Canyon', delay_ms: 480, feedback: 0.62, tone_hz: 2400, mix: 0.34 },
            ].map((q) => (
              <button
                key={q.name}
                onClick={() =>
                  setDly({
                    enabled: true,
                    delay_ms: q.delay_ms,
                    feedback: q.feedback,
                    tone_hz: q.tone_hz,
                    mix: q.mix,
                  })
                }
                className="flex-1 rounded-lg bg-obsidian-850 py-1.5 text-[11px] font-medium text-slate-300 ring-1 ring-obsidian-800 hover:bg-obsidian-800 hover:text-emerald-300 transition"
              >
                {q.name}
              </button>
            ))}
          </div>
        </section>
      </div>
    </div>
  );
}
