import { CheckCircle2, Mic, Sparkles, Wand2, X } from 'lucide-react';
import { cancelCalibration, startCalibration } from '../api';
import type { TelemetryFrame } from '../types';

interface CalibrationModalProps {
  open: boolean;
  telemetry: TelemetryFrame;
  onClose: () => void;
  onRefreshState: () => void;
}

export function CalibrationModal({
  open,
  telemetry,
  onClose,
  onRefreshState,
}: CalibrationModalProps) {
  if (!open) return null;

  const cal = telemetry.calibration;
  const active = cal.stage === 'measuring_noise' || cal.stage === 'measuring_speech';
  const pct = Math.round(cal.progress * 100);

  const handleClose = () => {
    if (active) void cancelCalibration();
    if (cal.stage === 'complete') onRefreshState();
    onClose();
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/75 backdrop-blur-sm p-4">
      <div className="w-full max-w-md rounded-2xl border border-obsidian-700 bg-obsidian-900 shadow-2xl overflow-hidden">
        <div className="flex items-center justify-between border-b border-obsidian-800 px-5 py-3.5">
          <div className="flex items-center gap-2">
            <Wand2 className="h-4.5 w-4.5 text-cyan-300" />
            <h2 className="text-sm font-bold text-slate-100">Auto-Tune My Mic (5 Seconds)</h2>
          </div>
          <button
            onClick={handleClose}
            className="rounded-md p-1 text-slate-400 hover:bg-obsidian-800 hover:text-slate-100"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="p-6 space-y-5 text-center">
          <div className="mx-auto flex h-16 w-16 items-center justify-center rounded-2xl bg-gradient-to-br from-cyan-500/20 to-emerald-500/20 ring-1 ring-cyan-400/40">
            {cal.stage === 'complete' ? (
              <CheckCircle2 className="h-8 w-8 text-emerald-400" />
            ) : active ? (
              <Mic className="h-8 w-8 text-cyan-300 animate-pulse" />
            ) : (
              <Sparkles className="h-8 w-8 text-cyan-300" />
            )}
          </div>

          <div className="space-y-1.5">
            <div className="text-sm font-bold text-slate-100">
              {cal.stage === 'idle' && 'Instant Room & Voice Calibration'}
              {cal.stage === 'measuring_noise' && 'Step 1 of 2 — Stay Quiet'}
              {cal.stage === 'measuring_speech' && 'Step 2 of 2 — Speak Normally'}
              {cal.stage === 'complete' && 'Studio Tuning Applied!'}
            </div>
            <p className="text-xs text-slate-400 leading-relaxed">
              {cal.message ||
                'WaveForge measures 2 seconds of room noise and 3 seconds of your voice, then automatically sets Input Trim, Noise Gate, AI Denoise, Compressor, and Auto-Leveler.'}
            </p>
          </div>

          {(active || cal.stage === 'complete') && (
            <div className="space-y-2">
              <div className="h-2.5 w-full rounded-full bg-obsidian-950 ring-1 ring-obsidian-800 overflow-hidden">
                <div
                  className="h-full rounded-full bg-gradient-to-r from-cyan-400 to-emerald-400 transition-all duration-100"
                  style={{ width: `${pct}%` }}
                />
              </div>
              <div className="flex justify-between font-mono text-[10px] text-slate-400">
                <span>Floor: {cal.noise_floor_db > -89 ? `${cal.noise_floor_db.toFixed(1)} dB` : '--'}</span>
                <span>{active ? `${cal.remaining_seconds.toFixed(1)}s left` : '100%'}</span>
                <span>Voice: {cal.speech_rms_db > -89 ? `${cal.speech_rms_db.toFixed(1)} dB` : '--'}</span>
              </div>
            </div>
          )}

          <div className="flex items-center justify-center gap-2 pt-1">
            {cal.stage === 'idle' && (
              <button
                onClick={() => void startCalibration()}
                className="flex items-center gap-2 rounded-xl bg-gradient-to-r from-cyan-500 to-emerald-500 px-6 py-2.5 text-sm font-bold text-obsidian-950 hover:opacity-90 transition"
              >
                <Wand2 className="h-4 w-4" /> Start 5s Calibration
              </button>
            )}
            {active && (
              <button
                onClick={() => void cancelCalibration()}
                className="rounded-xl bg-obsidian-800 px-5 py-2 text-xs font-semibold text-slate-300 ring-1 ring-obsidian-700 hover:text-rose-300 transition"
              >
                Cancel
              </button>
            )}
            {cal.stage === 'complete' && (
              <>
                <button
                  onClick={() => void startCalibration()}
                  className="rounded-xl bg-obsidian-800 px-4 py-2 text-xs font-semibold text-slate-200 ring-1 ring-obsidian-600 hover:text-cyan-300 transition"
                >
                  Run Again
                </button>
                <button
                  onClick={handleClose}
                  className="rounded-xl bg-emerald-500 px-5 py-2 text-xs font-bold text-obsidian-950 hover:bg-emerald-400 transition"
                >
                  Done
                </button>
              </>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
