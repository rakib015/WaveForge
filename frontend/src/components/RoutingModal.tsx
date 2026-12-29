import { Cable, CheckCircle2, ExternalLink, Headphones, Mic, RefreshCw, X } from 'lucide-react';
import { openVbCableDownload } from '../api';
import type { DeviceList, RoutingConfig, TelemetryFrame } from '../types';

interface RoutingModalProps {
  open: boolean;
  routing: RoutingConfig;
  devices: DeviceList;
  telemetry: TelemetryFrame;
  onClose: () => void;
  onRefreshDevices: () => void;
  onApplyRouting: (next: RoutingConfig) => void;
}

export function RoutingModal({
  open,
  routing,
  devices,
  telemetry,
  onClose,
  onRefreshDevices,
  onApplyRouting,
}: RoutingModalProps) {
  if (!open) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 backdrop-blur-sm p-4">
      <div className="w-full max-w-2xl rounded-2xl border border-obsidian-700 bg-obsidian-900 shadow-2xl overflow-hidden">
        {/* Header */}
        <div className="flex items-center justify-between border-b border-obsidian-800 px-5 py-3.5">
          <div className="flex items-center gap-2.5">
            <Cable className="h-4.5 w-4.5 text-cyan-300" />
            <div>
              <h2 className="text-sm font-bold text-slate-100">
                Audio Routing &amp; Virtual Microphone Setup
              </h2>
              <p className="text-[11px] text-slate-400">
                Replace Elgato Wave Link completely using free VB-Cable routing
              </p>
            </div>
          </div>
          <div className="flex items-center gap-2">
            <button
              onClick={onRefreshDevices}
              className="flex items-center gap-1.5 rounded-md bg-obsidian-800 px-2.5 py-1.5 text-xs text-slate-300 ring-1 ring-obsidian-700 hover:text-cyan-300 transition"
            >
              <RefreshCw className="h-3.5 w-3.5" /> Refresh
            </button>
            <button
              onClick={onClose}
              className="rounded-md p-1.5 text-slate-400 hover:bg-obsidian-800 hover:text-slate-100"
            >
              <X className="h-4 w-4" />
            </button>
          </div>
        </div>

        {/* Body */}
        <div className="space-y-4 p-5">
          {/* Device selectors */}
          <div className="space-y-3">
            <label className="block space-y-1">
              <div className="flex items-center justify-between text-xs">
                <span className="flex items-center gap-1.5 font-semibold text-slate-200">
                  <Mic className="h-3.5 w-3.5 text-emerald-400" /> Physical Microphone Input
                </span>
                <span
                  className={`text-[10px] font-mono ${
                    telemetry.input_connected ? 'text-emerald-400' : 'text-rose-400'
                  }`}
                >
                  {telemetry.input_connected ? 'CONNECTED' : 'DISCONNECTED'}
                </span>
              </div>
              <select
                value={routing.input_device ?? ''}
                onChange={(e) =>
                  onApplyRouting({ ...routing, input_device: e.target.value || null })
                }
                className="h-9 w-full rounded-lg bg-obsidian-950 px-3 text-xs text-slate-100 ring-1 ring-obsidian-700 focus:outline-none focus:ring-cyan-400/60"
              >
                <option value="">-- Select Microphone --</option>
                {devices.inputs.map((name) => (
                  <option key={name} value={name}>
                    {name}
                  </option>
                ))}
              </select>
            </label>

            <label className="block space-y-1">
              <div className="flex items-center justify-between text-xs">
                <span className="flex items-center gap-1.5 font-semibold text-slate-200">
                  <Cable className="h-3.5 w-3.5 text-cyan-400" /> Virtual Mic Output (for Discord / OBS / Calls)
                </span>
                <span
                  className={`text-[10px] font-mono ${
                    telemetry.virtual_out_connected ? 'text-emerald-400' : 'text-amber-400'
                  }`}
                >
                  {telemetry.virtual_out_connected ? 'ACTIVE' : 'NOT SET'}
                </span>
              </div>
              <select
                value={routing.virtual_output_device ?? ''}
                onChange={(e) =>
                  onApplyRouting({ ...routing, virtual_output_device: e.target.value || null })
                }
                className="h-9 w-full rounded-lg bg-obsidian-950 px-3 text-xs text-slate-100 ring-1 ring-obsidian-700 focus:outline-none focus:ring-cyan-400/60"
              >
                <option value="">-- None (Monitor / Test Only) --</option>
                {devices.outputs.map((name) => (
                  <option key={name} value={name}>
                    {name}
                  </option>
                ))}
              </select>
            </label>

            <label className="block space-y-1">
              <div className="flex items-center justify-between text-xs">
                <span className="flex items-center gap-1.5 font-semibold text-slate-200">
                  <Headphones className="h-3.5 w-3.5 text-purple-400" /> Headphone Monitor Output
                </span>
                <span className="text-[10px] font-mono text-slate-400">
                  {routing.monitor_enabled ? 'MONITOR ON' : 'MONITOR OFF'}
                </span>
              </div>
              <select
                value={routing.monitor_output_device ?? ''}
                onChange={(e) =>
                  onApplyRouting({ ...routing, monitor_output_device: e.target.value || null })
                }
                className="h-9 w-full rounded-lg bg-obsidian-950 px-3 text-xs text-slate-100 ring-1 ring-obsidian-700 focus:outline-none focus:ring-cyan-400/60"
              >
                <option value="">-- None --</option>
                {devices.outputs.map((name) => (
                  <option key={name} value={name}>
                    {name}
                  </option>
                ))}
              </select>
            </label>
          </div>

          {/* VB-Cable Status Banner */}
          {devices.vb_cable_installed ? (
            <div className="flex items-center gap-3 rounded-xl bg-emerald-500/10 p-3.5 ring-1 ring-emerald-500/30">
              <CheckCircle2 className="h-5 w-5 text-emerald-400 shrink-0" />
              <div className="text-xs text-emerald-200">
                <div className="font-semibold">VB-Cable Detected!</div>
                <div className="text-emerald-300/80">
                  Select <span className="font-mono">{devices.vb_cable_output_name}</span> above, then pick{' '}
                  <span className="font-mono">CABLE Output</span> as your microphone in Discord, OBS, or Zoom.
                </div>
              </div>
            </div>
          ) : (
            <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl bg-amber-500/10 p-3.5 ring-1 ring-amber-500/30">
              <div className="space-y-0.5 text-xs">
                <div className="font-semibold text-amber-200">
                  Free VB-Cable not installed yet
                </div>
                <div className="text-amber-300/80">
                  Install the free VB-Audio Virtual Cable (one-time 2-minute setup) so Discord, OBS, and games see WaveForge as a microphone.
                </div>
              </div>
              <button
                onClick={() => void openVbCableDownload()}
                className="flex items-center gap-1.5 rounded-lg bg-amber-400 px-3 py-1.5 text-xs font-bold text-obsidian-950 hover:bg-amber-300 transition shrink-0"
              >
                Download VB-Cable <ExternalLink className="h-3.5 w-3.5" />
              </button>
            </div>
          )}

          {/* Setup Checklist */}
          <div className="rounded-xl bg-obsidian-950/90 p-3.5 ring-1 ring-obsidian-800 space-y-2 text-[11px] text-slate-300">
            <div className="font-bold uppercase tracking-wider text-slate-400 text-[10px]">
              Quick Setup Guide
            </div>
            <ol className="list-decimal list-inside space-y-1 text-slate-400">
              <li>
                In <strong className="text-slate-200">WaveForge</strong>, set Input to{' '}
                <span className="font-mono text-cyan-300">Mic In (Elgato Wave Neo)</span> and Virtual Output to{' '}
                <span className="font-mono text-cyan-300">CABLE Input (VB-Audio Virtual Cable)</span>.
              </li>
              <li>
                In <strong className="text-slate-200">Discord</strong> → Voice &amp; Video, set Input Device to{' '}
                <span className="font-mono text-emerald-300">CABLE Output</span> and turn off Discord Krisp/Noise Suppression (WaveForge already runs AI RNNoise!).
              </li>
              <li>
                In <strong className="text-slate-200">OBS / Zoom / Games</strong>, select{' '}
                <span className="font-mono text-emerald-300">CABLE Output</span> as your mic — every app gets your studio voice automatically.
              </li>
            </ol>
          </div>
        </div>
      </div>
    </div>
  );
}
