import { useEffect, useRef, useState } from 'react';
import { compositeResponseDb, fmtDb, fmtFreq } from '../api';
import type { DspParams, TelemetryFrame } from '../types';

interface EqSpectrumCanvasProps {
  params: DspParams;
  telemetryRef: React.MutableRefObject<TelemetryFrame>;
  onChangeParams: (next: DspParams) => void;
}

const F_MIN = 20;
const F_MAX = 20000;
const DB_MIN = -18;
const DB_MAX = 18;
const SPEC_MIN = -84;
const SPEC_MAX = 0;

const BAND_COLORS = ['#38bdf8', '#22d3ee', '#34d399', '#a78bfa', '#fbbf24'];
const BAND_LABELS = ['Low Shelf', 'Low Mid', 'Mid', 'Presence', 'Air Shelf'];

const GRID_FREQS = [30, 50, 100, 200, 500, 1000, 2000, 5000, 10000, 18000];
const GRID_DBS = [-12, -6, 0, 6, 12];

export function EqSpectrumCanvas({
  params,
  telemetryRef,
  onChangeParams,
}: EqSpectrumCanvasProps) {
  const containerRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const paramsRef = useRef(params);
  paramsRef.current = params;

  const [selectedBand, setSelectedBand] = useState<number>(0); // 0..4 or -1 for HPF
  const dragRef = useRef<{ index: number; active: boolean }>({ index: -99, active: false });

  const pad = { left: 44, right: 16, top: 18, bottom: 26 };

  const freqToX = (f: number, w: number) => {
    const plotW = w - pad.left - pad.right;
    return pad.left + (Math.log(f / F_MIN) / Math.log(F_MAX / F_MIN)) * plotW;
  };

  const xToFreq = (x: number, w: number) => {
    const plotW = w - pad.left - pad.right;
    const t = Math.min(Math.max((x - pad.left) / plotW, 0), 1);
    return F_MIN * Math.pow(F_MAX / F_MIN, t);
  };

  const dbToY = (db: number, h: number) => {
    const plotH = h - pad.top - pad.bottom;
    const t = (db - DB_MIN) / (DB_MAX - DB_MIN);
    return pad.top + (1 - t) * plotH;
  };

  const yToDb = (y: number, h: number) => {
    const plotH = h - pad.top - pad.bottom;
    const t = 1 - Math.min(Math.max((y - pad.top) / plotH, 0), 1);
    return DB_MIN + t * (DB_MAX - DB_MIN);
  };

  const specDbToY = (db: number, h: number) => {
    const plotH = h - pad.top - pad.bottom;
    const t = Math.min(Math.max((db - SPEC_MIN) / (SPEC_MAX - SPEC_MIN), 0), 1);
    return pad.top + (1 - t) * plotH;
  };

  // 60 FPS Canvas render loop
  useEffect(() => {
    let rafId = 0;

    const render = () => {
      const canvas = canvasRef.current;
      const container = containerRef.current;
      if (canvas && container) {
        const dpr = Math.min(window.devicePixelRatio || 1, 2);
        const w = container.clientWidth;
        const h = container.clientHeight;
        if (w > 10 && h > 10) {
          if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
            canvas.width = Math.round(w * dpr);
            canvas.height = Math.round(h * dpr);
          }

          const ctx = canvas.getContext('2d');
          if (ctx) {
            ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
            ctx.clearRect(0, 0, w, h);

            const p = paramsRef.current;
            const tel = telemetryRef.current;
            const plotW = w - pad.left - pad.right;
            const plotH = h - pad.top - pad.bottom;

            // Background panel
            const bgGrad = ctx.createLinearGradient(0, 0, 0, h);
            bgGrad.addColorStop(0, '#0a0e15');
            bgGrad.addColorStop(1, '#070a10');
            ctx.fillStyle = bgGrad;
            ctx.fillRect(0, 0, w, h);

            // Clip to plot area for curves/spectrum
            ctx.save();
            ctx.beginPath();
            ctx.rect(pad.left, pad.top, plotW, plotH);
            ctx.clip();

            // Grid lines (Frequency)
            ctx.lineWidth = 1;
            for (const f of GRID_FREQS) {
              const x = freqToX(f, w);
              ctx.strokeStyle = 'rgba(51, 65, 85, 0.28)';
              ctx.beginPath();
              ctx.moveTo(x, pad.top);
              ctx.lineTo(x, pad.top + plotH);
              ctx.stroke();
            }

            // Grid lines (Gain dB)
            for (const db of GRID_DBS) {
              const y = dbToY(db, h);
              ctx.strokeStyle =
                db === 0 ? 'rgba(100, 116, 139, 0.45)' : 'rgba(51, 65, 85, 0.25)';
              ctx.beginPath();
              ctx.moveTo(pad.left, y);
              ctx.lineTo(pad.left + plotW, y);
              ctx.stroke();
            }

            // Draw Pre-FX FFT spectrum (subtle slate)
            if (tel.pre_fft && tel.pre_fft.length > 1) {
              const n = tel.pre_fft.length;
              ctx.beginPath();
              ctx.moveTo(pad.left, pad.top + plotH);
              for (let i = 0; i < n; i++) {
                const t = (i + 0.5) / n;
                const f = F_MIN * Math.pow(F_MAX / F_MIN, t);
                const x = freqToX(f, w);
                const y = specDbToY(tel.pre_fft[i], h);
                if (i === 0) ctx.lineTo(x, y);
                else {
                  const pt = (i - 0.5) / n;
                  const pf = F_MIN * Math.pow(F_MAX / F_MIN, pt);
                  const px = freqToX(pf, w);
                  const py = specDbToY(tel.pre_fft[i - 1], h);
                  const cx = (px + x) * 0.5;
                  ctx.quadraticCurveTo(px, py, cx, (py + y) * 0.5);
                }
              }
              ctx.lineTo(pad.left + plotW, pad.top + plotH);
              ctx.closePath();
              ctx.fillStyle = 'rgba(148, 163, 184, 0.11)';
              ctx.fill();
              ctx.strokeStyle = 'rgba(148, 163, 184, 0.25)';
              ctx.lineWidth = 1;
              ctx.stroke();
            }

            // Draw Post-FX FFT spectrum (glowing cyan/emerald gradient)
            if (tel.post_fft && tel.post_fft.length > 1) {
              const n = tel.post_fft.length;
              ctx.beginPath();
              ctx.moveTo(pad.left, pad.top + plotH);
              for (let i = 0; i < n; i++) {
                const t = (i + 0.5) / n;
                const f = F_MIN * Math.pow(F_MAX / F_MIN, t);
                const x = freqToX(f, w);
                const y = specDbToY(tel.post_fft[i], h);
                if (i === 0) ctx.lineTo(x, y);
                else {
                  const pt = (i - 0.5) / n;
                  const pf = F_MIN * Math.pow(F_MAX / F_MIN, pt);
                  const px = freqToX(pf, w);
                  const py = specDbToY(tel.post_fft[i - 1], h);
                  const cx = (px + x) * 0.5;
                  ctx.quadraticCurveTo(px, py, cx, (py + y) * 0.5);
                }
              }
              ctx.lineTo(pad.left + plotW, pad.top + plotH);
              ctx.closePath();
              const specGrad = ctx.createLinearGradient(0, pad.top, 0, pad.top + plotH);
              specGrad.addColorStop(0, 'rgba(34, 211, 238, 0.34)');
              specGrad.addColorStop(0.55, 'rgba(52, 211, 153, 0.16)');
              specGrad.addColorStop(1, 'rgba(16, 185, 129, 0.02)');
              ctx.fillStyle = specGrad;
              ctx.fill();
              ctx.strokeStyle = 'rgba(34, 211, 238, 0.55)';
              ctx.lineWidth = 1.25;
              ctx.stroke();
            }

            // Draw composite EQ + HPF response curve
            const samples = 220;
            const zeroY = dbToY(0, h);
            ctx.beginPath();
            for (let i = 0; i <= samples; i++) {
              const t = i / samples;
              const f = F_MIN * Math.pow(F_MAX / F_MIN, t);
              const x = pad.left + t * plotW;
              const db = Math.max(DB_MIN - 2, Math.min(DB_MAX + 2, compositeResponseDb(p, f)));
              const y = dbToY(db, h);
              if (i === 0) ctx.moveTo(x, y);
              else ctx.lineTo(x, y);
            }

            // Fill area relative to 0 dB line
            const curvePath = new Path2D();
            for (let i = 0; i <= samples; i++) {
              const t = i / samples;
              const f = F_MIN * Math.pow(F_MAX / F_MIN, t);
              const x = pad.left + t * plotW;
              const db = Math.max(DB_MIN - 2, Math.min(DB_MAX + 2, compositeResponseDb(p, f)));
              const y = dbToY(db, h);
              if (i === 0) curvePath.moveTo(x, y);
              else curvePath.lineTo(x, y);
            }
            const fillPath = new Path2D(curvePath);
            fillPath.lineTo(pad.left + plotW, zeroY);
            fillPath.lineTo(pad.left, zeroY);
            fillPath.closePath();
            const curveFill = ctx.createLinearGradient(0, pad.top, 0, pad.top + plotH);
            curveFill.addColorStop(0, p.eq_enabled ? 'rgba(34, 211, 238, 0.22)' : 'rgba(100,116,139,0.12)');
            curveFill.addColorStop(0.5, 'rgba(34, 211, 238, 0.03)');
            curveFill.addColorStop(1, p.eq_enabled ? 'rgba(52, 211, 153, 0.14)' : 'rgba(100,116,139,0.08)');
            ctx.fillStyle = curveFill;
            ctx.fill(fillPath);

            ctx.strokeStyle = p.bypass
              ? 'rgba(251, 191, 36, 0.6)'
              : p.eq_enabled
              ? '#22d3ee'
              : '#64748b';
            ctx.lineWidth = 2.4;
            ctx.shadowColor = p.eq_enabled && !p.bypass ? 'rgba(34, 211, 238, 0.6)' : 'transparent';
            ctx.shadowBlur = 10;
            ctx.stroke(curvePath);
            ctx.shadowBlur = 0;

            // Draw De-Esser target frequency marker
            if (p.deesser.enabled) {
              const dx = freqToX(p.deesser.freq_hz, w);
              ctx.setLineDash([4, 4]);
              ctx.strokeStyle = 'rgba(251, 113, 133, 0.4)';
              ctx.lineWidth = 1;
              ctx.beginPath();
              ctx.moveTo(dx, pad.top);
              ctx.lineTo(dx, pad.top + plotH);
              ctx.stroke();
              ctx.setLineDash([]);
            }

            // Draw HPF handle
            const hpfX = freqToX(p.hpf.freq_hz, w);
            const hpfY = dbToY(0, h);
            ctx.beginPath();
            ctx.arc(hpfX, hpfY, selectedBand === -1 ? 8 : 6, 0, Math.PI * 2);
            ctx.fillStyle = p.hpf.enabled ? '#0f172a' : '#1e293b';
            ctx.fill();
            ctx.lineWidth = selectedBand === -1 ? 2.5 : 1.8;
            ctx.strokeStyle = p.hpf.enabled ? '#f472b6' : '#475569';
            ctx.stroke();
            ctx.fillStyle = p.hpf.enabled ? '#fbcfe8' : '#64748b';
            ctx.font = 'bold 8px Inter, sans-serif';
            ctx.textAlign = 'center';
            ctx.textBaseline = 'middle';
            ctx.fillText('HP', hpfX, hpfY + 0.5);

            // Draw 5 EQ band handles
            p.eq_bands.forEach((band, idx) => {
              const bx = freqToX(band.freq_hz, w);
              const by = dbToY(band.gain_db, h);
              const active = p.eq_enabled && band.enabled;
              const isSelected = selectedBand === idx;
              const color = BAND_COLORS[idx];

              if (isSelected && active) {
                ctx.beginPath();
                ctx.arc(bx, by, 14, 0, Math.PI * 2);
                ctx.fillStyle = `${color}22`;
                ctx.fill();
              }

              ctx.beginPath();
              ctx.arc(bx, by, isSelected ? 9.5 : 7.5, 0, Math.PI * 2);
              ctx.fillStyle = active ? '#0b1019' : '#1e293b';
              ctx.fill();
              ctx.lineWidth = isSelected ? 2.6 : 1.8;
              ctx.strokeStyle = active ? color : '#475569';
              ctx.stroke();

              ctx.fillStyle = active ? '#f8fafc' : '#64748b';
              ctx.font = 'bold 9px Inter, sans-serif';
              ctx.textAlign = 'center';
              ctx.textBaseline = 'middle';
              ctx.fillText(`${idx + 1}`, bx, by + 0.5);
            });

            ctx.restore();

            // Axes Labels
            ctx.font = '10px JetBrains Mono, monospace';
            ctx.fillStyle = '#64748b';
            ctx.textAlign = 'center';
            ctx.textBaseline = 'top';
            for (const f of GRID_FREQS) {
              const x = freqToX(f, w);
              const label = f >= 1000 ? `${f / 1000}k` : `${f}`;
              ctx.fillText(label, x, pad.top + plotH + 7);
            }

            ctx.textAlign = 'right';
            ctx.textBaseline = 'middle';
            for (const db of GRID_DBS) {
              const y = dbToY(db, h);
              ctx.fillText(`${db > 0 ? '+' : ''}${db}`, pad.left - 8, y);
            }
          }
        }
      }

      rafId = requestAnimationFrame(render);
    };

    rafId = requestAnimationFrame(render);
    return () => cancelAnimationFrame(rafId);
  }, [selectedBand, telemetryRef]);

  const handlePointerDown = (e: React.PointerEvent<HTMLCanvasElement>) => {
    const rect = e.currentTarget.getBoundingClientRect();
    const x = e.clientX - rect.left;
    const y = e.clientY - rect.top;
    const w = rect.width;
    const h = rect.height;

    // Hit-test 5 EQ bands first
    let bestIdx = -99;
    let bestDist = 20;
    params.eq_bands.forEach((b, i) => {
      const dist = Math.hypot(x - freqToX(b.freq_hz, w), y - dbToY(b.gain_db, h));
      if (dist < bestDist) {
        bestDist = dist;
        bestIdx = i;
      }
    });

    // Hit-test HPF node
    const hpfDist = Math.hypot(x - freqToX(params.hpf.freq_hz, w), y - dbToY(0, h));
    if (hpfDist < bestDist) {
      bestDist = hpfDist;
      bestIdx = -1;
    }

    if (bestIdx !== -99) {
      setSelectedBand(bestIdx);
      dragRef.current = { index: bestIdx, active: true };
      e.currentTarget.setPointerCapture(e.pointerId);
    }
  };

  const handlePointerMove = (e: React.PointerEvent<HTMLCanvasElement>) => {
    if (!dragRef.current.active) return;
    const rect = e.currentTarget.getBoundingClientRect();
    const x = e.clientX - rect.left;
    const y = e.clientY - rect.top;
    const freq = xToFreq(x, rect.width);
    const db = yToDb(y, rect.height);

    const idx = dragRef.current.index;
    if (idx === -1) {
      const clampedFreq = Math.min(Math.max(freq, 20), 250);
      onChangeParams({ ...params, hpf: { ...params.hpf, freq_hz: Math.round(clampedFreq) } });
    } else if (idx >= 0 && idx < 5) {
      const bands = [...params.eq_bands] as DspParams['eq_bands'];
      bands[idx] = {
        ...bands[idx],
        freq_hz: Math.round(Math.min(Math.max(freq, 20), 20000)),
        gain_db: Math.round(Math.min(Math.max(db, -18), 18) * 10) / 10,
      };
      onChangeParams({ ...params, eq_bands: bands });
    }
  };

  const handlePointerUp = (e: React.PointerEvent<HTMLCanvasElement>) => {
    if (dragRef.current.active) {
      dragRef.current.active = false;
      e.currentTarget.releasePointerCapture(e.pointerId);
    }
  };

  const handleWheel = (e: React.WheelEvent<HTMLCanvasElement>) => {
    if (selectedBand < 0 || selectedBand > 4) return;
    e.preventDefault();
    const bands = [...params.eq_bands] as DspParams['eq_bands'];
    const delta = e.deltaY < 0 ? 0.15 : -0.15;
    bands[selectedBand] = {
      ...bands[selectedBand],
      q: Math.round(Math.min(Math.max(bands[selectedBand].q + delta, 0.25), 10) * 100) / 100,
    };
    onChangeParams({ ...params, eq_bands: bands });
  };

  const handleDoubleClick = (e: React.MouseEvent<HTMLCanvasElement>) => {
    const rect = e.currentTarget.getBoundingClientRect();
    const x = e.clientX - rect.left;
    const y = e.clientY - rect.top;
    params.eq_bands.forEach((b, i) => {
      const dist = Math.hypot(x - freqToX(b.freq_hz, rect.width), y - dbToY(b.gain_db, rect.height));
      if (dist < 18) {
        const bands = [...params.eq_bands] as DspParams['eq_bands'];
        bands[i] = { ...bands[i], gain_db: 0 };
        onChangeParams({ ...params, eq_bands: bands });
      }
    });
  };

  const sel = selectedBand >= 0 ? params.eq_bands[selectedBand] : null;

  return (
    <section className="flex flex-col rounded-xl border border-obsidian-700/80 bg-obsidian-900 shadow-lg overflow-hidden">
      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-2 border-b border-obsidian-800 px-4 py-2">
        <div className="flex items-center gap-3">
          <h2 className="text-xs font-bold uppercase tracking-widest text-slate-200">
            5-Band Parametric EQ &amp; Live Spectrum
          </h2>
          <div className="hidden sm:flex items-center gap-3 text-[10px] text-slate-400">
            <span className="flex items-center gap-1">
              <span className="h-2 w-2 rounded-sm bg-slate-400/40" /> Pre-FX
            </span>
            <span className="flex items-center gap-1">
              <span className="h-2 w-2 rounded-sm bg-cyan-400/80" /> Post-FX
            </span>
            <span className="text-slate-500">Drag nodes • Wheel = Q • Dbl-click = 0 dB</span>
          </div>
        </div>
        <button
          onClick={() => onChangeParams({ ...params, eq_enabled: !params.eq_enabled })}
          className={`rounded-full px-2.5 py-0.5 text-[10px] font-semibold uppercase tracking-wider ring-1 transition ${
            params.eq_enabled
              ? 'bg-cyan-500/15 text-cyan-300 ring-cyan-500/40'
              : 'bg-obsidian-800 text-slate-500 ring-obsidian-700'
          }`}
        >
          {params.eq_enabled ? 'EQ Active' : 'EQ Bypassed'}
        </button>
      </div>

      {/* Interactive Canvas */}
      <div ref={containerRef} className="relative h-[265px] w-full select-none cursor-crosshair">
        <canvas
          ref={canvasRef}
          className="h-full w-full block touch-none"
          onPointerDown={handlePointerDown}
          onPointerMove={handlePointerMove}
          onPointerUp={handlePointerUp}
          onWheel={handleWheel}
          onDoubleClick={handleDoubleClick}
        />
      </div>

      {/* Selected Band Quick Strip */}
      <div className="flex flex-wrap items-center justify-between gap-3 border-t border-obsidian-800 bg-obsidian-850/90 px-3 py-2">
        <div className="flex items-center gap-1">
          {params.eq_bands.map((band, idx) => (
            <button
              key={idx}
              onClick={() => setSelectedBand(idx)}
              className={`flex items-center gap-1.5 rounded-md px-2 py-1 text-[11px] font-medium transition ring-1 ${
                selectedBand === idx
                  ? 'bg-obsidian-750 text-slate-100 ring-cyan-400/50'
                  : 'bg-obsidian-900/60 text-slate-400 ring-obsidian-800 hover:text-slate-200'
              }`}
            >
              <span
                className="h-2 w-2 rounded-full"
                style={{
                  backgroundColor: band.enabled && params.eq_enabled ? BAND_COLORS[idx] : '#475569',
                }}
              />
              <span>B{idx + 1}</span>
              <span className="hidden md:inline text-[10px] text-slate-500 font-mono">
                {fmtFreq(band.freq_hz)}
              </span>
            </button>
          ))}
        </div>

        {sel && selectedBand >= 0 && (
          <div className="flex flex-wrap items-center gap-4 text-[11px]">
            <label className="flex items-center gap-1.5 text-slate-300 cursor-pointer">
              <input
                type="checkbox"
                checked={sel.enabled}
                onChange={(e) => {
                  const bands = [...params.eq_bands] as DspParams['eq_bands'];
                  bands[selectedBand] = { ...sel, enabled: e.target.checked };
                  onChangeParams({ ...params, eq_bands: bands });
                }}
                className="accent-cyan-400"
              />
              <span className="font-semibold" style={{ color: BAND_COLORS[selectedBand] }}>
                {BAND_LABELS[selectedBand]}
              </span>
            </label>

            <div className="flex items-center gap-2">
              <span className="text-slate-500">Freq</span>
              <input
                type="range"
                min={20}
                max={16000}
                step={10}
                value={sel.freq_hz}
                onChange={(e) => {
                  const bands = [...params.eq_bands] as DspParams['eq_bands'];
                  bands[selectedBand] = { ...sel, freq_hz: parseFloat(e.target.value) };
                  onChangeParams({ ...params, eq_bands: bands });
                }}
                className="studio-slider w-20"
              />
              <span className="font-mono text-slate-200 w-14">{fmtFreq(sel.freq_hz)}</span>
            </div>

            <div className="flex items-center gap-2">
              <span className="text-slate-500">Gain</span>
              <input
                type="range"
                min={-18}
                max={18}
                step={0.1}
                value={sel.gain_db}
                onChange={(e) => {
                  const bands = [...params.eq_bands] as DspParams['eq_bands'];
                  bands[selectedBand] = { ...sel, gain_db: parseFloat(e.target.value) };
                  onChangeParams({ ...params, eq_bands: bands });
                }}
                className="studio-slider w-20"
              />
              <span className="font-mono text-slate-200 w-14">{fmtDb(sel.gain_db)}</span>
            </div>

            <div className="flex items-center gap-2">
              <span className="text-slate-500">Q</span>
              <input
                type="range"
                min={0.25}
                max={10}
                step={0.05}
                value={sel.q}
                onChange={(e) => {
                  const bands = [...params.eq_bands] as DspParams['eq_bands'];
                  bands[selectedBand] = { ...sel, q: parseFloat(e.target.value) };
                  onChangeParams({ ...params, eq_bands: bands });
                }}
                className="studio-slider w-16"
              />
              <span className="font-mono text-slate-200 w-9">{sel.q.toFixed(2)}</span>
            </div>
          </div>
        )}
      </div>
    </section>
  );
}
