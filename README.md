<div align="center">

# 🎙️ WaveForge Studio

**Free, zero-paywall, low-latency Windows studio microphone processor & Elgato Wave Link replacement.**

Engineered in **Rust + React** into a single **4.55 MB** portable executable — built for the **Elgato Wave Neo** and compatible with *any* Windows microphone.

[![Release v1.0.0](https://img.shields.io/badge/release-v1.0.0-22d3ee?style=for-the-badge&logo=github)](https://github.com/rakib015/WaveForge/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-34d399?style=for-the-badge)](./LICENSE)
[![Platform: Windows 10/11](https://img.shields.io/badge/platform-Windows%2010%2F11-0078D6?style=for-the-badge&logo=windows)](https://github.com/rakib015/WaveForge/releases/latest)
[![Latency: ~19ms](https://img.shields.io/badge/latency-~19%20ms-a78bfa?style=for-the-badge)](#architecture)
[![Price: Free & Local](https://img.shields.io/badge/price-%240%20Forever-fbbf24?style=for-the-badge)](#why-waveforge)

[![Rust](https://img.shields.io/badge/Rust-WASAPI%20%2B%20Lock--Free%20DSP-dea584?style=flat-square&logo=rust)](./backend)
[![React](https://img.shields.io/badge/React%2018-TypeScript%20%2B%20Tailwind-61dafb?style=flat-square&logo=react)](./frontend)
[![RNNoise](https://img.shields.io/badge/AI%20Denoise-RNNoise%20(Local)-2dd4bf?style=flat-square)](#1-studio-voice-tab)
[![Single Binary](https://img.shields.io/badge/Binary-4.55%20MB%20Portable-emerald?style=flat-square)](https://github.com/rakib015/WaveForge/releases/latest)

[⬇️ **Download v1.0.0 (`waveforge.exe`)**](https://github.com/rakib015/WaveForge/releases/latest) · [✨ Features](#-features) · [🔄 Signal Flow](#-real-time-signal-flow) · [🚀 Quick Start](#-quick-start) · [🔌 Discord & OBS Setup](#-virtual-mic-setup-discord--obs--zoom)

</div>

---

## Why WaveForge?

Elgato Wave Link locks key voice tools, creative FX, and plugins behind Marketplace paywalls, accounts, and license keys. **WaveForge Studio** gives you studio-grade vocal processing, real-time AI denoising, voice changing, reverb/echo, and a 12-pad soundboard in **one tiny local Windows app — completely free forever.**

| Capability | Elgato Ecosystem | **WaveForge Studio** |
| :--- | :---: | :---: |
| **AI Noise Removal + Room De-Reverb + Clarity** | Voice Focus — **$49.99** *(standalone)* | **Voice Focus Pro — $0** *(RNNoise + De-Reverb + Exciter + Auto-Leveler)* |
| **Real-Time Pitch Shifter & Voice Morpher** | Morphento **$34.99** / Just Pitch **$14.99** | **Dual-Tap Hann Pitch Shifter (±12 st) — $0** |
| **Demon / Character Voice Changer** | DemonicFX — **$14.99** | **9 Instant Character Presets — $0** |
| **Studio Reverb & Spatial Echo** | ReverbFX — **$14.99** | **Freeverb (6 spaces) + Analog Delay — $0** |
| **Stream Soundboard** | Paid Marketplace packs / hardware | **12-Pad Polyphonic Soundboard (8 built-in + custom MP3/WAV/OGG/M4A) — $0** |
| **5-Band Parametric EQ + Live Spectrum** | Separate plugins | **Interactive 60 FPS Dual Pre/Post FFT EQ — $0** |
| **De-Esser, Gate, Compressor & ClipGuard** | Separate VST chain | **Built-in 48 kHz Lock-Free DSP Chain — $0** |
| **Account / Cloud / Telemetry / DRM** | Required for Marketplace | **None — 100% Local & Offline** |
| **Footprint** | Multi-hundred MB installer + background services | **Single 4.55 MB portable `.exe`** |

---

## 🔄 Real-Time Signal Flow

Every audio sample runs locally at **48 kHz / 480-sample blocks (10 ms)** on a dedicated lock-free real-time thread using SPSC ring buffers (`ringbuf`) and atomic parameter snapshots (`arc-swap`) — zero mutexes or allocations in the DSP loop.

```mermaid
flowchart LR
    MIC["🎙️ Mic In\n(Elgato Wave Neo\nor any mic)"] --> TRIM["Input Trim\n& Polarity Ø"]
    TRIM --> HPF["HPF\n12 / 24 dB/oct"]
    HPF --> RNN["AI RNNoise\nDenoise + VAD"]
    RNN --> VF["Voice Focus Pro\nDe-Reverb · Clarity\nWarmth · Auto-Level"]
    VF --> GATE["Noise Gate\nHysteresis"]
    GATE --> EQ["5-Band\nParametric EQ"]
    EQ --> DEESS["Split-Band\nDe-Esser"]
    DEESS --> COMP["Broadcast\nCompressor"]
    COMP --> VFX["Voice FX\nPitch · Sub-Oct\nModulators"]
    VFX --> SPACE["ReverbFX\n+ Echo Delay"]
    SPACE --> LIM["ClipGuard\n3 ms Lookahead\nLimiter"]
    LIM --> MUTE["Click-Free\nBypass & Mute"]

    SB["🎛️ 12-Pad\nSoundboard\n(Post-Mute)"] -.->|To Mic| VOUT["🔊 Virtual Mic Output\n(VB-Cable → Discord / OBS)"]
    SB -.->|To Headphones| MON["🎧 Monitor Output\n(Headphones)"]
    MUTE --> VOUT
    MUTE -->|If Mon On| MON
    REC["⏺️ 10s Dual-Track\nA/B Mic Test"] -.->|Raw vs FX| MON
```

> **Note:** The Soundboard is intentionally mixed **after** RNNoise, the Noise Gate, and the Mic Mute button — so sound effects never get stripped out as "noise" and still play even while your microphone is muted.

---

## ✨ Features

### 1. Studio Voice Tab
- **Voice Focus Pro** *(replaces Voice Focus)*
  - Local pure-Rust **RNNoise** neural noise suppression with adjustable strength + live Voice Activity Detection meter.
  - Dual-envelope **Room De-Reverb / Echo Suppressor** that attenuates diffuse room tails without choking speech.
  - **Studio Clarity** upper-harmonic air exciter & **Vocal Warmth** low-end proximity shelf.
  - VAD-gated **Broadcast Auto-Leveler** that lifts quiet speech without ever boosting room silence.
- **Interactive 5-Band Parametric EQ & 60 FPS Live Spectrum**
  - Dual-layer Pre-FX & Post-FX **2048-point Hann FFT** spectrum analyzer (64 log-spaced bins, 20 Hz–20 kHz).
  - Drag handles for frequency/gain, scroll wheel to adjust Q, double-click to reset a band to 0 dB, plus a draggable HPF node.
- **Precision Broadcast Dynamics**
  - **High-Pass Filter** (20–250 Hz, 12 or 24 dB/oct Butterworth cascade).
  - **Smooth Noise Gate / Expander** (threshold, hysteresis, floor range, hold, release, live open/closed LED).
  - **Split-Band De-Esser** (4–10 kHz target frequency, threshold, max cut, and **solo sibilance listen** button).
  - **Soft-Knee Compressor** (threshold, ratio, attack, release, manual & auto-makeup gain).
  - **ClipGuard Lookahead Limiter** (3 ms true-peak brickwall limiter guaranteeing zero distortion on laughs or screams).
- **10-Second Dual-Track A/B Mic Test Recorder**
  - Records **Raw** and **Processed (FX)** audio simultaneously and loops playback in your headphones with instant A/B switching.
- **5 Factory Presets Tuned for Elgato Wave Neo**
  - *Broadcast Radio*, *Discord & Gaming Crisp*, *Podcast Warm*, *Streaming High-Energy*, and *Clean Natural* — plus Save, Delete, Import, and Export custom JSON presets.

### 2. Voice FX & Space Tab
- **9 One-Click Character Presets**
  - *Natural (Off)* · *DemonicFX* · *Tactical Radio* · *Cyber Robot* · *Megaphone* · *Titan Giant* · *Helium* · *Alien Space* · *Retro 8-Bit*
- **Pitch Shifter & Voice Morpher**
  - Dual-tap Hann-windowed overlap-add **Pitch Shifter** (−12 to +12 semitones) + dedicated **Sub-Octave (−12 st)** layer.
  - **Drive / Grit**, **Ring Modulator** (frequency & mix), **8-Bit Crusher / Decimator**, **LFO Wobble / Vibrato**, **Tactical Radio Bandpass**, and **Wet/Dry Mix**.
- **ReverbFX Space**
  - 8-comb / 4-allpass algorithmic **Freeverb** with 6 space presets: *Studio Booth*, *Warm Room*, *Vocal Plate*, *Concert Hall*, *Cathedral*, and *Tile Room*.
- **Echo / Slapback Delay**
  - 20–600 ms analog-filtered echo with *Slapback*, *Announcer*, and *Canyon* quick buttons.
- **Quick `Kill FX` Button** in the top bar whenever any creative effect is active so you never accidentally stay on DemonicFX in a serious call.

### 3. Soundboard Tab
- **12 Polyphonic Pads** (up to 6 simultaneous voices)
  - **8 synthesized pro SFX built right in:** *Airhorn*, *Censor Beep*, *Ba-Dum-Tss*, *Sad Trombone*, *Dramatic Boom*, *Ding!*, *Buzzer*, and *Level Up*.
  - **4 empty custom pads** — and any built-in pad can be replaced or restored anytime.
- **Drag-and-Drop Any Audio Format**
  - Drop **`.mp3`, `.wav`, `.ogg`, `.m4a`, `.flac`, or `.webm`** onto any pad — automatically decoded and resampled to 48 kHz mono WAV via Web Audio API and saved to `%APPDATA%\WaveForge\soundboard\`.
- **Independent Routing**
  - Toggle **To Mic** and **To Headphones** independently, adjust master & per-pad volume, and hit **Stop All** (`Esc`) anytime.

---

## 🚀 Quick Start

### Option A — Portable Executable (Recommended)
1. Download **`waveforge.exe`** (4.55 MB) from the [**Latest Release**](https://github.com/rakib015/WaveForge/releases/latest).
2. Double-click `waveforge.exe` — it opens as a clean standalone desktop app window and minimizes to your **Windows System Tray** (*Open Window*, *Mute Mic*, *Bypass FX*, *Quit*).
3. Click the **Settings (gear)** icon to confirm your microphone & headphones (Elgato Wave Neo is auto-detected automatically).

### Option B — Build From Source
Prerequisites: **Rust** (`stable-x86_64-pc-windows-gnu` or `msvc`), **Node.js 20+**, and **pnpm**.

```powershell
git clone https://github.com/rakib015/WaveForge.git
cd WaveForge

# 1. Build the React + Tailwind Studio UI
cd frontend
pnpm install
pnpm build

# 2. Run all DSP & Soundboard unit tests
cd ..\backend
cargo test

# 3. Compile the single-file release executable (embeds frontend/dist)
cargo build --release
```

Then double-click **`Launch WaveForge.bat`** (or run `backend\target\release\waveforge.exe`).

---

## 🔌 Virtual Mic Setup (Discord / OBS / Zoom)

To route your processed studio voice into **every** app without running Elgato Wave Link:

1. Install the free [**VB-Audio Virtual Cable**](https://vb-audio.com/Cable/) *(one-time 2-minute setup — also linked inside WaveForge's Routing modal)*.
2. In WaveForge → **Settings (gear)**, click **Refresh** and set:
   - **Physical Microphone Input:** `Mic In (Elgato Wave Neo)` *(or your mic)*
   - **Virtual Mic Output:** `CABLE Input (VB-Audio Virtual Cable)`
   - **Headphone Monitor Output:** `Headphones (Elgato Wave Neo)` *(or your headphones)*
3. In **Discord** → *Voice & Video*:
   - Set **Input Device** to `CABLE Output (VB-Audio Virtual Cable)`.
   - Disable Discord's Krisp / Noise Suppression (WaveForge already runs local AI RNNoise + De-Reverb).
4. In **OBS Studio / Zoom / Games**:
   - Select `CABLE Output (VB-Audio Virtual Cable)` as your microphone.

---

## ⌨️ Keyboard Shortcuts & CLI Flags

### Global Soundboard Hotkeys *(when not typing in a text field)*
| Key | Action |
| :--- | :--- |
| `1` – `8` | Trigger built-in SFX pads (*Airhorn*, *Censor Beep*, *Ba-Dum-Tss*, etc.) |
| `9`, `0`, `-`, `=` | Trigger custom pads 1–4 |
| `Esc` | **Stop All** playing soundboard clips |

### Optional CLI Flags
```text
waveforge.exe --port 17845     # Custom localhost HTTP/WebSocket port (default: 17845)
waveforge.exe --no-browser     # Start engine & tray without opening the UI window
waveforge.exe --no-tray        # Run headless without a Windows system tray icon
```

---

## 🏗️ Architecture

| Layer | Tech | Purpose |
| :--- | :--- | :--- |
| **Audio I/O** | `cpal` (WASAPI shared mode) | Dedicated thread for hot device switching, F32/I16/U16 conversion, linear resampling & drift trimming |
| **Real-Time DSP** | Pure Rust (`nnnoiseless`, `rustfft`, `ringbuf`, `arc-swap`) | Lock-free 48 kHz processing (~19 ms est. latency) with zero heap allocations inside the audio loop |
| **Local API & Telemetry** | `axum` + `tokio` + WebSocket | REST APIs for params/routing/presets/soundboard + 30 FPS FFT & meter telemetry stream |
| **Desktop Shell** | `rust-embed` + Edge App Mode + `tray-icon` | Single self-contained executable with borderless UI window and Win32 system tray controls |
| **Studio UI** | React 18 + TypeScript + Vite + Tailwind CSS | Hardware-console dark UI with interactive 60 FPS Canvas EQ/spectrum & drag-and-drop Soundboard |
| **Persistence** | `%APPDATA%\WaveForge\` | Auto-saves `config.json` (settings, routing, custom presets) and `soundboard/*.wav` clips |

---

## 🧪 Tests

`cargo test` runs **11 unit tests** covering biquad EQ/HPF accuracy, RNNoise scaling, noise gate hysteresis, de-esser attenuation, compressor gain reduction, lookahead limiter strict ceiling guarantee, Voice Focus de-reverb & AGC, DemonicFX/Radio stability, Reverb/Delay bounded decay, Soundboard synthesis + WAV roundtrip, and a full-chain realtime benchmark with every effect active simultaneously.

---

## 📄 License

Released under the [**MIT License**](./LICENSE). Built by [**rakib015**](https://github.com/rakib015).

*WaveForge Studio is an independent open-source project and is not affiliated with or endorsed by Corsair / Elgato.*
