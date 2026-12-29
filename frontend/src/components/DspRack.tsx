import type { ReactNode } from 'react';
import {
  Activity,
  Ear,
  Filter,
  Gauge,
  Shield,
  Sparkles,
  Volume1,
} from 'lucide-react';
import type { DspParams, TelemetryFrame } from '../types';

interface DspRackProps {
  params: DspParams;
  telemetry: TelemetryFrame;
  onChangeParams: (next: DspParams) => void;
}

function ModuleCard({
  title,
  subtitle,
  icon,
  enabled,
  accentColor,
  badge,
  onToggle,
  children,
}: {
  title: string;
  subtitle: string;
  icon: ReactNode;
  enabled: boolean;
  accentColor: string;
  badge?: ReactNode;
  onToggle?: () => void;
  children: ReactNode;
}) {
  return (
    <div
      className={`flex flex-col rounded-xl border bg-obsidian-900/95 p-3 shadow-md transition ${
        enabled
          ? 'border-obsidian-700 hover:border-obsidian-600'
          : 'border-obsidian-800/80 opacity-70'
      }`}
    >
      <div className="flex items-start justify-between gap-2 mb-2.5 pb-2 border-b border-obsidian-800">
        <div className="flex items-center gap-2 min-w-0">
          <div
            className="flex h-7 w-7 shrink-0 items-center justify-center rounded-lg bg-obsidian-850 ring-1 ring-obsidian-700"
            style={{ color: enabled ? accentColor : '#64748b' }}
          >
            {icon}
          </div>
          <div className="leading-tight min-w-0">
            <div className="text-xs font-bold tracking-wide text-slate-100 truncate">{title}</div>
            <div className="text-[10px] text-slate-500 truncate">{subtitle}</div>
          </div>
        </div>
        <div className="flex items-center gap-1.5 shrink-0">
          {badge}
          {onToggle && (
            <button
              onClick={onToggle}
              className={`h-5 w-9 rounded-full p-0.5 transition ring-1 ${
                enabled
                  ? 'bg-emerald-500/25 ring-emerald-400/50'
                  : 'bg-obsidian-950 ring-obsidian-700'
              }`}
              aria-label={`Toggle ${title}`}
            >
              <div
                className={`h-3.5 w-3.5 rounded-full transition-transform ${
                  enabled
                    ? 'translate-x-4 bg-emerald-400 shadow-[0_0_6px_#34d399]'
                    : 'translate-x-0 bg-slate-500'
                }`}
              />
            </button>
          )}
        </div>
      </div>
      <div className="flex flex-col gap-2 flex-1">{children}</div>
    </div>
  );
}

function ParamSlider({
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
  color?: string;
  disabled?: boolean;
  onChange: (val: number) => void;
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
          color
            ? ({
                '--thumb-color': color,
                '--thumb-glow': `${color}77`,
              } as React.CSSProperties)
            : undefined
        }
      />
    </div>
  );
}

export function DspRack({ params, telemetry, onChangeParams }: DspRackProps) {
  const vf = params.voice_focus;
  return (
    <section className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 2xl:grid-cols-6 gap-3">
      {/* 1. Input & High-Pass Filter */}
      <ModuleCard
        title="Input & HPF"
        subtitle="Pre-gain & rumble cut"
        icon={<Filter className="h-3.5 w-3.5" />}
        enabled={true}
        accentColor="#f472b6"
        badge={
          <button
            onClick={() => onChangeParams({ ...params, polarity_invert: !params.polarity_invert })}
            className={`rounded px-1.5 py-0.5 text-[10px] font-mono ring-1 transition ${
              params.polarity_invert
                ? 'bg-pink-500/20 text-pink-300 ring-pink-400/50'
                : 'bg-obsidian-850 text-slate-500 ring-obsidian-700 hover:text-slate-300'
            }`}
            title="Invert phase / polarity"
          >
            Ø
          </button>
        }
      >
        <ParamSlider
          label="Input Trim"
          value={params.input_gain_db}
          min={-24}
          max={24}
          step={0.5}
          display={`${params.input_gain_db > 0 ? '+' : ''}${params.input_gain_db.toFixed(1)} dB`}
          color="#f472b6"
          onChange={(v) => onChangeParams({ ...params, input_gain_db: v })}
        />
        <div className="flex items-center justify-between pt-0.5">
          <label className="flex items-center gap-1.5 text-[11px] text-slate-300 cursor-pointer">
            <input
              type="checkbox"
              checked={params.hpf.enabled}
              onChange={(e) =>
                onChangeParams({ ...params, hpf: { ...params.hpf, enabled: e.target.checked } })
              }
              className="accent-pink-400"
            />
            Low Cut HPF
          </label>
          <div className="flex rounded bg-obsidian-950 p-0.5 ring-1 ring-obsidian-800">
            {[12, 24].map((slope) => (
              <button
                key={slope}
                onClick={() =>
                  onChangeParams({ ...params, hpf: { ...params.hpf, slope_db: slope } })
                }
                className={`rounded px-1.5 py-0.5 text-[9px] font-mono transition ${
                  params.hpf.slope_db === slope
                    ? 'bg-pink-500/25 text-pink-200'
                    : 'text-slate-500 hover:text-slate-300'
                }`}
              >
                {slope}dB
              </button>
            ))}
          </div>
        </div>
        <ParamSlider
          label="HPF Cutoff"
          value={params.hpf.freq_hz}
          min={20}
          max={250}
          step={1}
          display={`${Math.round(params.hpf.freq_hz)} Hz`}
          color="#f472b6"
          disabled={!params.hpf.enabled}
          onChange={(v) => onChangeParams({ ...params, hpf: { ...params.hpf, freq_hz: v } })}
        />
        <ParamSlider
          label="Output Gain"
          value={params.output_gain_db}
          min={-24}
          max={24}
          step={0.5}
          display={`${params.output_gain_db > 0 ? '+' : ''}${params.output_gain_db.toFixed(1)} dB`}
          color="#34d399"
          onChange={(v) => onChangeParams({ ...params, output_gain_db: v })}
        />
      </ModuleCard>

      {/* 2. Voice Focus Pro (FREE $49.99 Elgato Voice Focus Equivalent) */}
      <ModuleCard
        title="Voice Focus Pro"
        subtitle="AI Denoise + De-Reverb"
        icon={<Sparkles className="h-3.5 w-3.5" />}
        enabled={params.denoise.enabled || vf.enabled}
        accentColor="#22d3ee"
        onToggle={() => {
          const nextOn = !(params.denoise.enabled || vf.enabled);
          onChangeParams({
            ...params,
            denoise: { ...params.denoise, enabled: nextOn },
            voice_focus: { ...vf, enabled: nextOn },
          });
        }}
      >
        <ParamSlider
          label="AI Denoise"
          value={params.denoise.strength * 100}
          min={0}
          max={100}
          step={1}
          display={`${Math.round(params.denoise.strength * 100)}%`}
          color="#22d3ee"
          disabled={!params.denoise.enabled}
          onChange={(v) =>
            onChangeParams({ ...params, denoise: { ...params.denoise, strength: v / 100 } })
          }
        />
        <ParamSlider
          label="Room De-Reverb"
          value={vf.dereverb_amount * 100}
          min={0}
          max={100}
          step={1}
          display={`${Math.round(vf.dereverb_amount * 100)}%`}
          color="#2dd4bf"
          disabled={!vf.enabled}
          onChange={(v) =>
            onChangeParams({ ...params, voice_focus: { ...vf, dereverb_amount: v / 100 } })
          }
        />
        <ParamSlider
          label="Clarity / Air"
          value={vf.clarity * 100}
          min={0}
          max={100}
          step={1}
          display={`${Math.round(vf.clarity * 100)}%`}
          color="#22d3ee"
          disabled={!vf.enabled}
          onChange={(v) =>
            onChangeParams({ ...params, voice_focus: { ...vf, clarity: v / 100 } })
          }
        />
        <ParamSlider
          label="Warmth"
          value={vf.warmth * 100}
          min={0}
          max={100}
          step={1}
          display={`${Math.round(vf.warmth * 100)}%`}
          color="#f59e0b"
          disabled={!vf.enabled}
          onChange={(v) =>
            onChangeParams({ ...params, voice_focus: { ...vf, warmth: v / 100 } })
          }
        />
        <div className="flex items-center justify-between text-[10px] pt-0.5">
          <label className="flex items-center gap-1.5 text-slate-300 cursor-pointer">
            <input
              type="checkbox"
              checked={vf.auto_level_enabled}
              disabled={!vf.enabled}
              onChange={(e) =>
                onChangeParams({
                  ...params,
                  voice_focus: { ...vf, auto_level_enabled: e.target.checked },
                })
              }
              className="accent-cyan-400"
            />
            Auto-Leveler
          </label>
          <span className="font-mono text-cyan-300">
            {vf.auto_level_target_db.toFixed(0)} dB
          </span>
        </div>
      </ModuleCard>

      {/* 3. Noise Gate / Expander */}
      <ModuleCard
        title="Noise Gate"
        subtitle="Smooth hysteresis"
        icon={<Volume1 className="h-3.5 w-3.5" />}
        enabled={params.gate.enabled}
        accentColor="#38bdf8"
        badge={
          <span
            className={`h-2 w-2 rounded-full ${
              params.gate.enabled
                ? telemetry.gate_open
                  ? 'bg-emerald-400 shadow-[0_0_6px_#34d399]'
                  : 'bg-slate-600'
                : 'bg-obsidian-700'
            }`}
            title={telemetry.gate_open ? 'Gate Open' : 'Gate Closed'}
          />
        }
        onToggle={() =>
          onChangeParams({ ...params, gate: { ...params.gate, enabled: !params.gate.enabled } })
        }
      >
        <ParamSlider
          label="Threshold"
          value={params.gate.threshold_db}
          min={-70}
          max={-10}
          step={0.5}
          display={`${params.gate.threshold_db.toFixed(1)} dB`}
          color="#38bdf8"
          disabled={!params.gate.enabled}
          onChange={(v) => onChangeParams({ ...params, gate: { ...params.gate, threshold_db: v } })}
        />
        <ParamSlider
          label="Floor Range"
          value={params.gate.range_db}
          min={-80}
          max={0}
          step={1}
          display={`${Math.round(params.gate.range_db)} dB`}
          color="#38bdf8"
          disabled={!params.gate.enabled}
          onChange={(v) => onChangeParams({ ...params, gate: { ...params.gate, range_db: v } })}
        />
        <ParamSlider
          label="Hold"
          value={params.gate.hold_ms}
          min={0}
          max={500}
          step={5}
          display={`${Math.round(params.gate.hold_ms)} ms`}
          color="#38bdf8"
          disabled={!params.gate.enabled}
          onChange={(v) => onChangeParams({ ...params, gate: { ...params.gate, hold_ms: v } })}
        />
        <ParamSlider
          label="Release"
          value={params.gate.release_ms}
          min={10}
          max={1000}
          step={5}
          display={`${Math.round(params.gate.release_ms)} ms`}
          color="#38bdf8"
          disabled={!params.gate.enabled}
          onChange={(v) => onChangeParams({ ...params, gate: { ...params.gate, release_ms: v } })}
        />
      </ModuleCard>

      {/* 4. Split-Band De-Esser */}
      <ModuleCard
        title="De-Esser"
        subtitle="Tames harsh S/T sounds"
        icon={<Activity className="h-3.5 w-3.5" />}
        enabled={params.deesser.enabled}
        accentColor="#fb7185"
        badge={
          <button
            onClick={() =>
              onChangeParams({
                ...params,
                deesser: {
                  ...params.deesser,
                  listen_sibilance: !params.deesser.listen_sibilance,
                },
              })
            }
            className={`flex items-center justify-center rounded p-1 ring-1 transition ${
              params.deesser.listen_sibilance
                ? 'bg-rose-500/25 text-rose-200 ring-rose-400/60'
                : 'bg-obsidian-850 text-slate-500 ring-obsidian-700 hover:text-slate-200'
            }`}
            title="Solo sibilance band to dial in frequency"
          >
            <Ear className="h-3 w-3" />
          </button>
        }
        onToggle={() =>
          onChangeParams({
            ...params,
            deesser: { ...params.deesser, enabled: !params.deesser.enabled },
          })
        }
      >
        <ParamSlider
          label="Target Freq"
          value={params.deesser.freq_hz}
          min={4000}
          max={10000}
          step={50}
          display={`${(params.deesser.freq_hz / 1000).toFixed(2)} kHz`}
          color="#fb7185"
          disabled={!params.deesser.enabled}
          onChange={(v) =>
            onChangeParams({ ...params, deesser: { ...params.deesser, freq_hz: v } })
          }
        />
        <ParamSlider
          label="Threshold"
          value={params.deesser.threshold_db}
          min={-50}
          max={0}
          step={0.5}
          display={`${params.deesser.threshold_db.toFixed(1)} dB`}
          color="#fb7185"
          disabled={!params.deesser.enabled}
          onChange={(v) =>
            onChangeParams({ ...params, deesser: { ...params.deesser, threshold_db: v } })
          }
        />
        <ParamSlider
          label="Max Cut"
          value={params.deesser.max_reduction_db}
          min={0}
          max={24}
          step={0.5}
          display={`${params.deesser.max_reduction_db.toFixed(1)} dB`}
          color="#fb7185"
          disabled={!params.deesser.enabled}
          onChange={(v) =>
            onChangeParams({ ...params, deesser: { ...params.deesser, max_reduction_db: v } })
          }
        />
      </ModuleCard>

      {/* 5. Broadcast Compressor */}
      <ModuleCard
        title="Compressor"
        subtitle="Consistent broadcast punch"
        icon={<Gauge className="h-3.5 w-3.5" />}
        enabled={params.compressor.enabled}
        accentColor="#fbbf24"
        onToggle={() =>
          onChangeParams({
            ...params,
            compressor: { ...params.compressor, enabled: !params.compressor.enabled },
          })
        }
      >
        <ParamSlider
          label="Threshold"
          value={params.compressor.threshold_db}
          min={-45}
          max={0}
          step={0.5}
          display={`${params.compressor.threshold_db.toFixed(1)} dB`}
          color="#fbbf24"
          disabled={!params.compressor.enabled}
          onChange={(v) =>
            onChangeParams({ ...params, compressor: { ...params.compressor, threshold_db: v } })
          }
        />
        <ParamSlider
          label="Ratio"
          value={params.compressor.ratio}
          min={1}
          max={20}
          step={0.1}
          display={`${params.compressor.ratio.toFixed(1)}:1`}
          color="#fbbf24"
          disabled={!params.compressor.enabled}
          onChange={(v) =>
            onChangeParams({ ...params, compressor: { ...params.compressor, ratio: v } })
          }
        />
        <ParamSlider
          label="Attack"
          value={params.compressor.attack_ms}
          min={0.5}
          max={100}
          step={0.5}
          display={`${params.compressor.attack_ms.toFixed(1)} ms`}
          color="#fbbf24"
          disabled={!params.compressor.enabled}
          onChange={(v) =>
            onChangeParams({ ...params, compressor: { ...params.compressor, attack_ms: v } })
          }
        />
        <ParamSlider
          label={params.compressor.auto_makeup ? 'Makeup (Auto)' : 'Makeup Gain'}
          value={params.compressor.makeup_db}
          min={-6}
          max={24}
          step={0.5}
          display={`${params.compressor.makeup_db > 0 ? '+' : ''}${params.compressor.makeup_db.toFixed(1)} dB`}
          color="#fbbf24"
          disabled={!params.compressor.enabled || params.compressor.auto_makeup}
          onChange={(v) =>
            onChangeParams({ ...params, compressor: { ...params.compressor, makeup_db: v } })
          }
        />
        <label className="flex items-center gap-1.5 text-[10px] text-slate-400 cursor-pointer pt-0.5">
          <input
            type="checkbox"
            checked={params.compressor.auto_makeup}
            onChange={(e) =>
              onChangeParams({
                ...params,
                compressor: { ...params.compressor, auto_makeup: e.target.checked },
              })
            }
            className="accent-amber-400"
          />
          Auto Makeup Gain
        </label>
      </ModuleCard>

      {/* 6. ClipGuard Lookahead Limiter */}
      <ModuleCard
        title="ClipGuard"
        subtitle="3ms true-peak limiter"
        icon={<Shield className="h-3.5 w-3.5" />}
        enabled={params.limiter.enabled}
        accentColor="#a78bfa"
        onToggle={() =>
          onChangeParams({
            ...params,
            limiter: { ...params.limiter, enabled: !params.limiter.enabled },
          })
        }
      >
        <ParamSlider
          label="Ceiling"
          value={params.limiter.ceiling_db}
          min={-6.0}
          max={-0.1}
          step={0.1}
          display={`${params.limiter.ceiling_db.toFixed(1)} dBFS`}
          color="#a78bfa"
          disabled={!params.limiter.enabled}
          onChange={(v) =>
            onChangeParams({ ...params, limiter: { ...params.limiter, ceiling_db: v } })
          }
        />
        <ParamSlider
          label="Release"
          value={params.limiter.release_ms}
          min={10}
          max={500}
          step={5}
          display={`${Math.round(params.limiter.release_ms)} ms`}
          color="#a78bfa"
          disabled={!params.limiter.enabled}
          onChange={(v) =>
            onChangeParams({ ...params, limiter: { ...params.limiter, release_ms: v } })
          }
        />
        <div
          className={`mt-auto rounded-lg p-2.5 ring-1 transition ${
            telemetry.clip_prevented
              ? 'bg-amber-500/15 ring-amber-400/50 text-amber-200'
              : 'bg-obsidian-950/90 ring-obsidian-800 text-slate-400'
          }`}
        >
          <div className="text-[10px] font-bold uppercase tracking-wider">
            {telemetry.clip_prevented ? 'Peak Caught!' : 'Brickwall Armed'}
          </div>
          <p className="mt-0.5 text-[10px] leading-snug text-slate-500">
            Zero-distortion safety net for loud screams, laughs, and sudden spikes.
          </p>
        </div>
      </ModuleCard>
    </section>
  );
}
