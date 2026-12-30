import type {
  AppStateResponse,
  DeviceList,
  DspParams,
  MusicDeckConfig,
  NetworkInfo,
  Preset,
  RoutingConfig,
  SoundboardConfig,
  SoundboardPadInfo,
} from './types';

export async function fetchState(): Promise<AppStateResponse> {
  const res = await fetch('/api/state');
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json();
}

export async function fetchDevices(): Promise<DeviceList> {
  const res = await fetch('/api/devices');
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json();
}

export async function fetchNetworkInfo(): Promise<NetworkInfo> {
  const res = await fetch('/api/network');
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json();
}

export async function putAutostart(enabled: boolean): Promise<{ enabled: boolean }> {
  const res = await fetch('/api/autostart', {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ enabled }),
  });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json();
}

export async function putParams(params: DspParams): Promise<DspParams> {
  const res = await fetch('/api/params', {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(params),
  });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json();
}

export async function putRouting(routing: RoutingConfig): Promise<RoutingConfig> {
  const res = await fetch('/api/routing', {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(routing),
  });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json();
}

export async function resetLufs(): Promise<void> {
  await fetch('/api/lufs/reset', { method: 'POST' });
}

export async function startCalibration(): Promise<void> {
  await fetch('/api/calibrate/start', { method: 'POST' });
}

export async function cancelCalibration(): Promise<void> {
  await fetch('/api/calibrate/cancel', { method: 'POST' });
}

export async function savePreset(
  name: string,
  description: string,
  params: DspParams
): Promise<{ preset: Preset; presets: Preset[] }> {
  const res = await fetch('/api/presets', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ name, description, params }),
  });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json();
}

export async function deletePreset(id: string): Promise<{ presets: Preset[] }> {
  const res = await fetch(`/api/presets/${encodeURIComponent(id)}`, { method: 'DELETE' });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json();
}

export async function applyPreset(id: string): Promise<Preset> {
  const res = await fetch(`/api/presets/${encodeURIComponent(id)}/apply`, { method: 'POST' });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json();
}

export async function testRecordStart(): Promise<void> {
  await fetch('/api/test-record/start', { method: 'POST' });
}

export async function testRecordStop(): Promise<void> {
  await fetch('/api/test-record/stop', { method: 'POST' });
}

export async function testRecordPlay(mode: 'processed' | 'raw' | 'stop'): Promise<void> {
  await fetch('/api/test-record/play', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ mode }),
  });
}

export async function studioRecordStart(dualTrack: boolean): Promise<{ file: string }> {
  const res = await fetch('/api/studio-record/start', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ dual_track: dualTrack }),
  });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json();
}

export async function studioRecordStop(): Promise<void> {
  await fetch('/api/studio-record/stop', { method: 'POST' });
}

export async function openRecordingsFolder(): Promise<void> {
  await fetch('/api/studio-record/open-folder', { method: 'POST' });
}

export async function triggerSoundboard(id: string): Promise<void> {
  await fetch('/api/soundboard/trigger', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ id }),
  });
}

export async function stopSoundboard(): Promise<void> {
  await fetch('/api/soundboard/stop', { method: 'POST' });
}

export async function putSoundboardConfig(cfg: SoundboardConfig): Promise<SoundboardConfig> {
  const res = await fetch('/api/soundboard/config', {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(cfg),
  });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json();
}

export async function updateSoundboardPad(
  id: string,
  payload: { name?: string; volume?: number; color?: string }
): Promise<{ pads: SoundboardPadInfo[] }> {
  const res = await fetch(`/api/soundboard/pads/${encodeURIComponent(id)}`, {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(payload),
  });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json();
}

export async function uploadSoundboardPadAudio(
  id: string,
  name: string,
  wavBytes: ArrayBuffer
): Promise<{ pads: SoundboardPadInfo[] }> {
  const res = await fetch(
    `/api/soundboard/pads/${encodeURIComponent(id)}/audio?name=${encodeURIComponent(name)}`,
    {
      method: 'POST',
      headers: { 'Content-Type': 'audio/wav' },
      body: wavBytes,
    }
  );
  if (!res.ok) {
    const err = await res.json().catch(() => ({ error: `HTTP ${res.status}` }));
    throw new Error(err.error || `HTTP ${res.status}`);
  }
  return res.json();
}

export async function clearSoundboardPadAudio(id: string): Promise<{ pads: SoundboardPadInfo[] }> {
  const res = await fetch(`/api/soundboard/pads/${encodeURIComponent(id)}/audio`, {
    method: 'DELETE',
  });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json();
}

export async function musicPlay(): Promise<void> {
  await fetch('/api/music/play', { method: 'POST' });
}

export async function musicPause(): Promise<void> {
  await fetch('/api/music/pause', { method: 'POST' });
}

export async function putMusicConfig(cfg: MusicDeckConfig): Promise<MusicDeckConfig> {
  const res = await fetch('/api/music/config', {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(cfg),
  });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json();
}

export async function uploadMusicTrack(
  name: string,
  wavBytes: ArrayBuffer
): Promise<{ track_name: string }> {
  const res = await fetch(`/api/music/upload?name=${encodeURIComponent(name)}`, {
    method: 'POST',
    headers: { 'Content-Type': 'audio/wav' },
    body: wavBytes,
  });
  if (!res.ok) {
    const err = await res.json().catch(() => ({ error: `HTTP ${res.status}` }));
    throw new Error(err.error || `HTTP ${res.status}`);
  }
  return res.json();
}

export async function restoreMusicBuiltin(): Promise<void> {
  await fetch('/api/music/track', { method: 'DELETE' });
}

export async function openVbCableDownload(): Promise<void> {
  await fetch('/api/vbcable/download', { method: 'POST' });
}

/**
 * Decodes ANY browser-supported audio file (MP3, WAV, OGG, M4A, FLAC, WebM)
 * into a crisp 48 kHz mono 16-bit PCM WAV capped at `maxSeconds`.
 */
export async function decodeAudioFileTo48kWav(
  file: File,
  maxSeconds = 15.0
): Promise<ArrayBuffer> {
  const rawBuf = await file.arrayBuffer();
  const AudioCtx =
    window.AudioContext ||
    (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
  const ctx = new AudioCtx();
  try {
    const decoded = await ctx.decodeAudioData(rawBuf.slice(0));
    const targetRate = 48000;
    const duration = Math.min(decoded.duration, maxSeconds);
    const frameCount = Math.max(1, Math.ceil(duration * targetRate));
    const offline = new OfflineAudioContext(1, frameCount, targetRate);
    const src = offline.createBufferSource();
    src.buffer = decoded;
    src.connect(offline.destination);
    src.start(0);
    const rendered = await offline.startRendering();
    const samples = rendered.getChannelData(0);

    const dataLen = samples.length * 2;
    const buf = new ArrayBuffer(44 + dataLen);
    const view = new DataView(buf);
    const writeStr = (off: number, s: string) => {
      for (let i = 0; i < s.length; i++) view.setUint8(off + i, s.charCodeAt(i));
    };
    writeStr(0, 'RIFF');
    view.setUint32(4, 36 + dataLen, true);
    writeStr(8, 'WAVE');
    writeStr(12, 'fmt ');
    view.setUint32(16, 16, true);
    view.setUint16(20, 1, true);
    view.setUint16(22, 1, true);
    view.setUint32(24, targetRate, true);
    view.setUint32(28, targetRate * 2, true);
    view.setUint16(32, 2, true);
    view.setUint16(34, 16, true);
    writeStr(36, 'data');
    view.setUint32(40, dataLen, true);
    for (let i = 0; i < samples.length; i++) {
      const s = Math.max(-1, Math.min(1, samples[i]));
      view.setInt16(44 + i * 2, Math.round(s * 32767), true);
    }
    return buf;
  } finally {
    await ctx.close().catch(() => {});
  }
}

export function biquadMagDb(
  kind: 'high_pass' | 'low_shelf' | 'bell' | 'high_shelf',
  sampleRate: number,
  f0: number,
  q: number,
  gainDb: number,
  freqHz: number
): number {
  const clampedF0 = Math.min(Math.max(f0, 10), sampleRate * 0.49);
  const safeQ = Math.max(q, 0.05);
  const w0 = (2 * Math.PI * clampedF0) / sampleRate;
  const cosW0 = Math.cos(w0);
  const sinW0 = Math.sin(w0);
  const A = Math.pow(10, gainDb / 40);

  let b0 = 1,
    b1 = 0,
    b2 = 0,
    a0 = 1,
    a1 = 0,
    a2 = 0;

  if (kind === 'high_pass') {
    const alpha = sinW0 / (2 * safeQ);
    b0 = (1 + cosW0) * 0.5;
    b1 = -(1 + cosW0);
    b2 = (1 + cosW0) * 0.5;
    a0 = 1 + alpha;
    a1 = -2 * cosW0;
    a2 = 1 - alpha;
  } else if (kind === 'bell') {
    const alpha = sinW0 / (2 * safeQ);
    b0 = 1 + alpha * A;
    b1 = -2 * cosW0;
    b2 = 1 - alpha * A;
    a0 = 1 + alpha / A;
    a1 = -2 * cosW0;
    a2 = 1 - alpha / A;
  } else if (kind === 'low_shelf') {
    const alpha = sinW0 / (2 * safeQ);
    const tsa = 2 * Math.sqrt(A) * alpha;
    b0 = A * (A + 1 - (A - 1) * cosW0 + tsa);
    b1 = 2 * A * (A - 1 - (A + 1) * cosW0);
    b2 = A * (A + 1 - (A - 1) * cosW0 - tsa);
    a0 = A + 1 + (A - 1) * cosW0 + tsa;
    a1 = -2 * (A - 1 + (A + 1) * cosW0);
    a2 = A + 1 + (A - 1) * cosW0 - tsa;
  } else if (kind === 'high_shelf') {
    const alpha = sinW0 / (2 * safeQ);
    const tsa = 2 * Math.sqrt(A) * alpha;
    b0 = A * (A + 1 + (A - 1) * cosW0 + tsa);
    b1 = -2 * A * (A - 1 + (A + 1) * cosW0);
    b2 = A * (A + 1 + (A - 1) * cosW0 - tsa);
    a0 = A + 1 - (A - 1) * cosW0 + tsa;
    a1 = 2 * (A - 1 - (A + 1) * cosW0);
    a2 = A + 1 - (A - 1) * cosW0 - tsa;
  }

  const inv = 1 / a0;
  b0 *= inv;
  b1 *= inv;
  b2 *= inv;
  a1 *= inv;
  a2 *= inv;

  const w = (2 * Math.PI * freqHz) / sampleRate;
  const c1 = Math.cos(w);
  const s1 = Math.sin(w);
  const c2 = Math.cos(2 * w);
  const s2 = Math.sin(2 * w);

  const numRe = b0 + b1 * c1 + b2 * c2;
  const numIm = -(b1 * s1 + b2 * s2);
  const denRe = 1 + a1 * c1 + a2 * c2;
  const denIm = -(a1 * s1 + a2 * s2);

  const numSq = numRe * numRe + numIm * numIm;
  const denSq = Math.max(denRe * denRe + denIm * denIm, 1e-24);
  return 20 * Math.log10(Math.max(Math.sqrt(numSq / denSq), 1e-12));
}

export function compositeResponseDb(params: DspParams, freqHz: number): number {
  const sr = 48000;
  let db = 0;

  if (params.hpf.enabled) {
    const hpfDb = biquadMagDb('high_pass', sr, params.hpf.freq_hz, 0.7071, 0, freqHz);
    db += params.hpf.slope_db >= 24 ? hpfDb * 2 : hpfDb;
  }

  if (params.eq_enabled) {
    for (const band of params.eq_bands) {
      if (band.enabled && Math.abs(band.gain_db) > 0.01) {
        db += biquadMagDb(band.filter_type, sr, band.freq_hz, band.q, band.gain_db, freqHz);
      }
    }
  }

  return db;
}

export function fmtFreq(hz: number): string {
  if (hz >= 1000) return `${(hz / 1000).toFixed(hz >= 10000 ? 1 : 2)} kHz`;
  return `${Math.round(hz)} Hz`;
}

export function fmtDb(db: number): string {
  if (db <= -89) return '-∞ dB';
  return `${db > 0 ? '+' : ''}${db.toFixed(1)} dB`;
}

export function fmtDuration(sec: number): string {
  const s = Math.max(0, Math.floor(sec));
  const m = Math.floor(s / 60);
  const r = s % 60;
  return `${String(m).padStart(2, '0')}:${String(r).padStart(2, '0')}`;
}
