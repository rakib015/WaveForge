import { useEffect, useRef, useState } from 'react';
import { RotateCcw, ShieldCheck } from 'lucide-react';
import { fmtDb, resetLufs } from '../api';
import type { TelemetryFrame } from '../types';

interface MeterRackProps {
  telemetry: TelemetryFrame;
}

const SEGMENTS = 20;

function dbToNorm(db: number): number {
  return Math.min(Math.max((db + 60) / 60, 0), 1);
}

function LedVuMeter({
  label,
  rmsDb,
  peakDb,
  peakHoldDb,
}: {
  label: string;
  rmsDb: number;
  peakDb: number;
  peakHoldDb: number;
}) {
  const rmsNorm = dbToNorm(rmsDb);
  const peakNorm = dbToNorm(peakDb);
  const holdIdx = Math.min(SEGMENTS - 1, Math.floor(dbToNorm(peakHoldDb) * SEGMENTS));

  return (
    <div className="flex flex-col items-center gap-1 flex-1">
      <span className="text-[10px] font-bold uppercase tracking-wider text-slate-400">{label}</span>
      <div className="flex flex-col-reverse gap-[2.5px] w-7 rounded-md bg-obsidian-950 p-1.5 ring-1 ring-obsidian-800">
        {Array.from({ length: SEGMENTS }).map((_, i) => {
          const frac = (i + 1) / SEGMENTS;
          const lit = rmsNorm >= frac - 0.02 || peakNorm >= frac;
          const isHold = peakHoldDb > -59 && i === holdIdx;

          let color = 'bg-obsidian-800/80';
          if (lit || isHold) {
            if (i >= 17) color = 'bg-rose-500 shadow-[0_0_6px_rgba(244,63,94,0.65)]';
            else if (i >= 14) color = 'bg-amber-400 shadow-[0_0_5px_rgba(251,191,36,0.5)]';
            else color = 'bg-emerald-400 shadow-[0_0_4px_rgba(52,211,153,0.45)]';
          }

          return (
            <div key={i} className={`h-[4px] w-full rounded-[1px] transition-colors duration-75 ${color}`} />
          );
        })}
      </div>
      <span className="font-mono text-[9.5px] text-slate-300 tabular-nums">{fmtDb(peakDb)}</span>
    </div>
  );
}

function GrBar({ label, grDb, color }: { label: string; grDb: number; color: string }) {
  const pct = Math.min(Math.max((Math.abs(grDb) / 24) * 100, 0), 100);
  return (
    <div className="space-y-0.5">
      <div className="flex items-center justify-between text-[9.5px]">
        <span className="text-slate-400 font-medium">{label}</span>
        <span className="font-mono text-slate-300 tabular-nums">
          {grDb < -0.1 ? `${grDb.toFixed(1)} dB` : '0.0 dB'}
        </span>
      </div>
      <div className="h-1.5 w-full rounded-sm bg-obsidian-950 ring-1 ring-obsidian-800 overflow-hidden flex justify-end">
        <div
          className="h-full transition-all duration-75 rounded-sm"
          style={{ width: `${pct}%`, backgroundColor: color }}
        />
      </div>
    </div>
  );
}

function fmtLufs(v: number | undefined): string {
  if (v === undefined || v <= -69) return '-∞';
  return v.toFixed(1);
}

export function MeterRack({ telemetry }: MeterRackProps) {
  const [inHold, setInHold] = useState(-90);
  const [outHold, setOutHold] = useState(-90);
  const inHoldRef = useRef(-90);
  const outHoldRef = useRef(-90);

  useEffect(() => {
    if (telemetry.input_peak_db >= inHoldRef.current) {
      inHoldRef.current = telemetry.input_peak_db;
    } else {
      inHoldRef.current = Math.max(-90, inHoldRef.current - 0.8);
    }
    if (telemetry.output_peak_db >= outHoldRef.current) {
      outHoldRef.current = telemetry.output_peak_db;
    } else {
      outHoldRef.current = Math.max(-90, outHoldRef.current - 0.8);
    }
    setInHold(inHoldRef.current);
    setOutHold(outHoldRef.current);
  }, [telemetry.input_peak_db, telemetry.output_peak_db]);

  const vadPct = Math.round(Math.min(Math.max(telemetry.vad_probability * 100, 0), 100));
  const stLufs = telemetry.short_term_lufs ?? -70;
  const intLufs = telemetry.integrated_lufs ?? -70;
  const lufsColor =
    intLufs > -12 ? 'text-rose-300' : intLufs >= -17 ? 'text-emerald-300' : 'text-cyan-300';

  return (
    <aside className="flex flex-col justify-between gap-2 rounded-xl border border-obsidian-700/80 bg-obsidian-900 p-3 shadow-lg">
      <div className="flex items-center justify-between border-b border-obsidian-800 pb-1.5">
        <h2 className="text-[10.5px] font-bold uppercase tracking-widest text-slate-200">
          Meters &amp; LUFS
        </h2>
        <div
          className={`flex items-center gap-1 rounded px-1.5 py-0.5 text-[9px] font-bold uppercase tracking-wider ring-1 transition ${
            telemetry.clip_prevented
              ? 'bg-amber-500/25 text-amber-300 ring-amber-400/60'
              : 'bg-obsidian-850 text-slate-500 ring-obsidian-700'
          }`}
        >
          <ShieldCheck className="h-2.5 w-2.5" />
          Clip
        </div>
      </div>

      {/* Dual Vertical LED Meters */}
      <div className="flex items-start justify-around gap-2">
        <LedVuMeter
          label="IN"
          rmsDb={telemetry.input_rms_db}
          peakDb={telemetry.input_peak_db}
          peakHoldDb={inHold}
        />
        <LedVuMeter
          label="OUT"
          rmsDb={telemetry.output_rms_db}
          peakDb={telemetry.output_peak_db}
          peakHoldDb={outHold}
        />
      </div>

      {/* ITU-R BS.1770-4 Broadcast Loudness (LUFS) */}
      <div className="rounded-lg bg-obsidian-950/90 p-2 ring-1 ring-obsidian-800 space-y-1">
        <div className="flex items-center justify-between">
          <span className="text-[9.5px] font-bold uppercase tracking-wider text-purple-300">
            LUFS (-14 tgt)
          </span>
          <button
            onClick={() => void resetLufs()}
            className="text-slate-500 hover:text-cyan-300 transition"
            title="Reset integrated loudness meter"
          >
            <RotateCcw className="h-2.5 w-2.5" />
          </button>
        </div>
        <div className="grid grid-cols-2 gap-1 text-center">
          <div>
            <div className="text-[8.5px] uppercase text-slate-500">Short</div>
            <div className="font-mono text-[11px] font-bold text-slate-200 tabular-nums">
              {fmtLufs(stLufs)}
            </div>
          </div>
          <div>
            <div className="text-[8.5px] uppercase text-slate-500">Integ</div>
            <div className={`font-mono text-[11px] font-bold tabular-nums ${lufsColor}`}>
              {fmtLufs(intLufs)}
            </div>
          </div>
        </div>
      </div>

      {/* AI Voice VAD */}
      <div className="space-y-1 border-t border-obsidian-800 pt-1.5">
        <div className="flex items-center justify-between text-[9.5px]">
          <span className="font-semibold text-cyan-300 uppercase tracking-wider">AI Voice</span>
          <span className="font-mono text-slate-300">{vadPct}%</span>
        </div>
        <div className="h-1.5 w-full rounded-full bg-obsidian-950 ring-1 ring-obsidian-800 overflow-hidden">
          <div
            className="h-full rounded-full bg-gradient-to-r from-cyan-500 to-emerald-400 transition-all duration-75"
            style={{ width: `${vadPct}%` }}
          />
        </div>
      </div>

      {/* Gain Reduction Stack */}
      <div className="space-y-1 border-t border-obsidian-800 pt-1.5">
        <GrBar label="De-Reverb" grDb={telemetry.dereverb_gr_db ?? 0} color="#2dd4bf" />
        <GrBar label="Gate" grDb={telemetry.gate_gr_db} color="#38bdf8" />
        <GrBar label="De-Esser" grDb={telemetry.deesser_gr_db} color="#fb7185" />
        <GrBar label="Comp" grDb={telemetry.comp_gr_db} color="#fbbf24" />
        <GrBar label="Limiter" grDb={telemetry.limiter_gr_db} color="#a78bfa" />
      </div>
    </aside>
  );
}
