import {
  Cable,
  CheckCircle2,
  ExternalLink,
  Headphones,
  Mic,
  RefreshCw,
  Rocket,
  X,
} from 'lucide-react';
import { openVbCableDownload } from '../api';
import type { DeviceList, RoutingConfig, TelemetryFrame } from '../types';

interface RoutingModalProps {
  open: boolean;
  routing: RoutingConfig;
  devices: DeviceList;
  telemetry: TelemetryFrame;
  autostartEnabled: boolean;
  portableMode?: boolean;
  dataDir?: string;
  onToggleAutostart: (next: boolean) => void;
  onClose: () => void;
  onRefreshDevices: () => void;
  onApplyRouting: (next: RoutingConfig) => void;
}

export function RoutingModal({
  open,
  routing,
  devices,
  telemetry,
  autostartEnabled,
  portableMode,
  dataDir,
  onToggleAutostart,
  onClose,
  onRefreshDevices,
  onApplyRouting,
}: RoutingModalProps) {
  if (!open) return null;

  const isMac = devices.platform === 'macos';
  const isLinux = devices.platform === 'linux';
  const cableName = isMac
    ? 'BlackHole 2ch'
    : isLinux
    ? 'PipeWire / PulseAudio Virtual Mic'
    : 'VB-Audio Virtual Cable';
  const cableOut = isMac
    ? 'BlackHole 2ch'
    : isLinux
    ? 'WaveForgeMic'
    : 'CABLE Output';

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 backdrop-blur-sm p-4">
      <div className="w-full max-w-2xl rounded-2xl border border-obsidian-700 bg-obsidian-900 shadow-2xl overflow-hidden">
        <div className="flex items-center justify-between border-b border-obsidian-800 px-5 py-3.5">
          <div className="flex items-center gap-2.5">
            <Cable className="h-4.5 w-4.5 text-cyan-300" />
            <div>
              <h2 className="text-sm font-bold text-slate-100">
                Audio Routing &amp; Virtual Microphone Setup
              </h2>
              <p className="text-[11px] text-slate-400">
                {isMac
                  ? 'macOS CoreAudio + BlackHole virtual mic routing'
                  : isLinux
                  ? 'Linux ALSA / PipeWire / PulseAudio virtual mic routing'
                  : 'Windows WASAPI + free VB-Cable routing (replaces Elgato Wave Link)'}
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

        <div className="space-y-4 p-5">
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
                  <Cable className="h-3.5 w-3.5 text-cyan-400" /> Virtual Mic Output (Discord / OBS / Zoom)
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
                <option value="">-- None (Monitor / Record Only) --</option>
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
                  {routing.monitor_enabled ? 'MIC SIDETONE ON' : 'MIC SIDETONE OFF'}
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

          {!isMac && !isLinux && (
            <div className="flex items-center justify-between rounded-xl bg-obsidian-850 px-3.5 py-2.5 ring-1 ring-obsidian-700">
              <div className="flex items-center gap-2.5 text-xs">
                <Rocket className="h-4 w-4 text-cyan-300" />
                <div>
                  <div className="font-semibold text-slate-200">
                    Start with Windows {portableMode ? '(Disabled in Portable)' : ''}
                  </div>
                  <div className="text-[10px] text-slate-400">
                    {portableMode
                      ? 'Zero registry footprint — all settings stay inside WaveForgeData'
                      : (
                        <>
                          Global mute hotkey <span className="font-mono text-cyan-300">Ctrl+Shift+M</span> works in every game &amp; app
                        </>
                      )}
                  </div>
                </div>
              </div>
              <button
                onClick={() => !portableMode && onToggleAutostart(!autostartEnabled)}
                disabled={portableMode}
                className={`h-5 w-9 rounded-full p-0.5 transition ring-1 disabled:opacity-40 disabled:cursor-not-allowed ${
                  autostartEnabled && !portableMode
                    ? 'bg-emerald-500/25 ring-emerald-400/50'
                    : 'bg-obsidian-950 ring-obsidian-700'
                }`}
              >
                <div
                  className={`h-3.5 w-3.5 rounded-full transition-transform ${
                    autostartEnabled && !portableMode ? 'translate-x-4 bg-emerald-400' : 'translate-x-0 bg-slate-500'
                  }`}
                />
              </button>
            </div>
          )}

          {dataDir && (
            <div className="rounded-xl bg-obsidian-950/90 px-3.5 py-2 ring-1 ring-obsidian-800 text-[10.5px] flex items-center justify-between gap-2">
              <span className="text-slate-400 shrink-0">
                {portableMode ? 'Portable Data Folder:' : 'Data Folder:'}
              </span>
              <span className="font-mono text-cyan-300 truncate">{dataDir}</span>
            </div>
          )}

          {devices.vb_cable_installed ? (
            <div className="flex items-center gap-3 rounded-xl bg-emerald-500/10 p-3.5 ring-1 ring-emerald-500/30">
              <CheckCircle2 className="h-5 w-5 text-emerald-400 shrink-0" />
              <div className="text-xs text-emerald-200">
                <div className="font-semibold">{cableName} Detected!</div>
                <div className="text-emerald-300/80">
                  Route output to <span className="font-mono">{devices.vb_cable_output_name}</span>, then choose{' '}
                  <span className="font-mono">{cableOut}</span> as your microphone in Discord, OBS, or Zoom.
                </div>
              </div>
            </div>
          ) : (
            <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl bg-amber-500/10 p-3.5 ring-1 ring-amber-500/30">
              <div className="space-y-0.5 text-xs">
                <div className="font-semibold text-amber-200">
                  {isLinux ? 'No Linux Virtual Mic Sink detected yet' : `Free ${cableName} not installed yet`}
                </div>
                <div className="text-amber-300/80">
                  {isLinux
                    ? 'Run pactl load-module module-null-sink sink_name=WaveForgeSink to create a free virtual mic for Discord, OBS, and Zoom.'
                    : 'One-time free install so Discord, OBS, Zoom, and games see WaveForge as a microphone.'}
                </div>
              </div>
              <button
                onClick={() => void openVbCableDownload()}
                className="flex items-center gap-1.5 rounded-lg bg-amber-400 px-3 py-1.5 text-xs font-bold text-obsidian-950 hover:bg-amber-300 transition shrink-0"
              >
                {isLinux ? 'PipeWire Guide' : `Download ${isMac ? 'BlackHole' : 'VB-Cable'}`} <ExternalLink className="h-3.5 w-3.5" />
              </button>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
