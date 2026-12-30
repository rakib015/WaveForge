<div align="center">

<img src="./docs/banner.svg" alt="WaveForge Studio v1.5.2 — Free Cross-Platform Studio Microphone Processor" width="100%"/>

<br/>

[![Release v1.5.2](https://img.shields.io/github/v/release/rakib015/WaveForge?style=for-the-badge&color=22d3ee&label=Release)](https://github.com/rakib015/WaveForge/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/rakib015/WaveForge/total?style=for-the-badge&color=34d399)](https://github.com/rakib015/WaveForge/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-a78bfa?style=for-the-badge)](./LICENSE)
[![Built with Rust](https://img.shields.io/badge/Built%20With-Rust%20%2B%20React%20%2B%20Kotlin-f97316?style=for-the-badge&logo=rust)](#architecture)
[![Price: $0 Forever](https://img.shields.io/badge/Price-%240%20Forever-fbbf24?style=for-the-badge)](#-why-waveforge)

**One tiny, open-source, zero-paywall app that replaces Elgato Wave Link, paid Marketplace plugins, and even your Stream Deck — across Windows, macOS, Linux, and Android.**

[⬇️ **Download v1.5.2**](#-downloads-windows-macos-linux--android) · [📸 **Screenshots**](#-screenshots) · [✨ **Features**](#-whats-inside-v150) · [🔄 **Signal Flow**](#-real-time-signal-flow) · [📱 **Wireless Stream Deck**](#-wireless-stream-deck--android) · [🔌 **Discord / OBS Setup**](#-virtual-mic-setup)

</div>

---

## ⬇️ Downloads (Windows, macOS, Linux & Android)

Every release is automatically compiled and published by **GitHub Actions** with verified `SHA256SUMS.txt`.

| Platform | Standard Build | Portable Edition *(USB / Zero-Footprint)* |
| :--- | :--- | :--- |
| **Windows 10 / 11 (x64)** | [`WaveForge-v1.5.2-Windows-x64.exe`](https://github.com/rakib015/WaveForge/releases/latest) | [`WaveForge-v1.5.2-Windows-x64-Portable.zip`](https://github.com/rakib015/WaveForge/releases/latest) |
| **macOS Apple Silicon (M1–M4)** | [`WaveForge-v1.5.2-macOS-AppleSilicon.tar.gz`](https://github.com/rakib015/WaveForge/releases/latest) | [`WaveForge-v1.5.2-macOS-AppleSilicon-Portable.zip`](https://github.com/rakib015/WaveForge/releases/latest) |
| **macOS Intel (x64)** | [`WaveForge-v1.5.2-macOS-Intel.tar.gz`](https://github.com/rakib015/WaveForge/releases/latest) | [`WaveForge-v1.5.2-macOS-Intel-Portable.zip`](https://github.com/rakib015/WaveForge/releases/latest) |
| **Linux (Ubuntu / Debian / Mint)** | [`WaveForge-v1.5.2-Linux-amd64.deb`](https://github.com/rakib015/WaveForge/releases/latest) | [`WaveForge-v1.5.2-Linux-x64-Portable.tar.gz`](https://github.com/rakib015/WaveForge/releases/latest) |
| **Linux (Universal x64)** | [`WaveForge-v1.5.2-Linux-x64.tar.gz`](https://github.com/rakib015/WaveForge/releases/latest) | [`WaveForge-v1.5.2-Linux-x64-Portable.tar.gz`](https://github.com/rakib015/WaveForge/releases/latest) |
| **Android 8.0+ (APK)** | [`WaveForge-v1.5.2-Android.apk`](https://github.com/rakib015/WaveForge/releases/latest) | Wireless Stream Deck + USB-C/Phone Mic Studio |

> [!TIP]
> **True Zero-Footprint Portable Mode:** Unzip the Portable edition onto a USB stick or any folder and launch it — **all settings, presets, soundboard SFX, music beds, WAV recordings, and UI profiles stay strictly inside `./WaveForgeData/`** (zero `%APPDATA%`, zero `~/Documents`, zero Windows Registry entries). You can also enable Portable Mode on any standard binary by placing an empty `portable.txt` file next to it or passing `--portable`.

---

## 📸 Screenshots

### 1. Studio Voice — Interactive 5-Band EQ, 60 FPS FFT Spectrum & BS.1770 LUFS Meter
<img src="./docs/screenshots/studio-voice.png" alt="WaveForge Studio Voice Tab" width="100%"/>

<br/>

<table>
  <tr>
    <td width="50%" align="center">
      <b>2. Voice FX & Space</b> *(DemonicFX, Pitch, Reverb, Echo)*<br/><br/>
      <img src="./docs/screenshots/voice-fx.png" alt="WaveForge Voice FX and ReverbFX Tab" width="100%"/>
    </td>
    <td width="50%" align="center">
      <b>3. 12-Pad Stream Soundboard</b> *(Hotkeys + Drag & Drop)*<br/><br/>
      <img src="./docs/screenshots/soundboard.png" alt="WaveForge 12-Pad Soundboard Tab" width="100%"/>
    </td>
  </tr>
  <tr>
    <td width="65%" align="center">
      <b>4. Music Bed + Auto-Ducking & Unlimited WAV Recorder</b><br/><br/>
      <img src="./docs/screenshots/music-recorder.png" alt="WaveForge Music Deck and Studio WAV Recorder" width="100%"/>
    </td>
    <td width="35%" align="center">
      <b>5. Wireless Mobile Stream Deck (QR)</b><br/><br/>
      <img src="./docs/screenshots/mobile-deck.png" alt="WaveForge Wireless Mobile Stream Deck" width="76%"/>
    </td>
  </tr>
</table>

---

## 💎 Why WaveForge?

Instead of spending **$265+** on separate subscriptions, Marketplace plugins, and hardware controllers, WaveForge Studio ships **everything built in — 100% free, local, and open source.**

| Feature | Paid Commercial Equivalent | **WaveForge Studio v1.5.0** |
| :--- | :--- | :---: |
| **AI Noise Removal + De-Reverb + Clarity** | Elgato Voice Focus — **$49.99** | **Included — $0** |
| **Real-Time Pitch Shifter & Morpher** | Morphento **$34.99** + Just Pitch **$14.99** | **Included — $0** |
| **Demon / Character Voice Changer** | DemonicFX — **$14.99** + Mods | **9 Presets — $0** |
| **Studio Reverb & Echo Delay** | ReverbFX — **$14.99** | **6 Spaces + Analog Delay — $0** |
| **Stream Soundboard** | Paid SFX packs + Hardware | **12 Pads (8 built-in + custom) — $0** |
| **Wireless Touch Stream Deck** | Stream Deck Mini/Mobile — **$59.99+** | **QR LAN Deck + Android App — $0** |
| **Broadcast LUFS Loudness Meter** | Paid DAW metering VST — **$29+** | **ITU-R BS.1770-4 — $0** |
| **Auto-Ducking Music Bed + WAV Recorder** | Paid broadcast mixer | **Built-in Lo-Fi + Sidechain — $0** |
| **5-Second Auto-Tune Mic Calibration** | Manual tuning / paid wizards | **One-Click Wizard — $0** |
| **Accounts / Telemetry / DRM / Cloud** | Required for Marketplace | **None — 100% Offline** |

---

## ✨ What's Inside v1.5.0

- **🎙️ Voice Focus Pro** — Local pure-Rust **RNNoise** neural denoising + dual-envelope **Room De-Reverb** + **Studio Clarity Exciter** + **Vocal Warmth** + VAD-gated **Broadcast Auto-Leveler**.
- **📊 ITU-R BS.1770-4 Broadcast LUFS Meter** — Real K-weighted **Short-Term (3 s)** and **Integrated** loudness meters targeting YouTube/Twitch (`-14 LUFS`) & Podcasts (`-16 LUFS`).
- **🪄 5-Second "Auto-Tune My Mic" Wizard** — Measures 2 s of ambient room noise + 3 s of your voice, then automatically sets Input Trim, Noise Gate threshold, RNNoise strength, Compressor, and Auto-Leveler.
- **🎛️ Interactive 5-Band Parametric EQ & 60 FPS Dual FFT Spectrum** — Pre-FX & Post-FX 2048-pt Hann FFT, drag nodes for frequency/gain, scroll wheel for Q, double-click to reset, plus draggable HPF node.
- **🛡️ Precision Dynamics** — High-Pass Filter (12/24 dB/oct), Hysteresis Noise Gate, Split-Band De-Esser (w/ solo sibilance listen), Soft-Knee Broadcast Compressor (w/ auto-makeup), and **3 ms ClipGuard Lookahead Limiter**.
- **👹 Voice FX & Space** — Dual-tap Hann Pitch Shifter (±12 st), Sub-Octave (−12 st) blend, Drive/Grit, Ring Mod, 8-Bit Crusher, LFO Wobble, Tactical Radio Bandpass, **9 instant presets** (*DemonicFX*, *Tactical Radio*, *Cyber Robot*, *Megaphone*, *Titan Giant*, *Helium*, *Alien Space*, *Retro 8-Bit*), **ReverbFX** (6 spaces), **Echo Delay**, and a top-bar **`Kill FX`** panic button.
- **🎵 Background Music Bed + Sidechain Auto-Ducking** — Includes a built-in warm **Lo-Fi Ambient Chill** loop ready immediately + drag-and-drop custom MP3/WAV/OGG/M4A (up to 3 min). Smoothly ducks music (−3 to −24 dB) whenever you speak, then glides back up during pauses!
- **🔴 Unlimited 48 kHz Studio WAV Voice Recorder** — Non-blocking disk-streaming 16-bit lossless PCM recording saved to `~/Documents/WaveForge Recordings/` with optional `_raw.wav` unprocessed backup track.
- **🎹 12-Pad Polyphonic Stream Soundboard** — 8 synthesized pro SFX (*Airhorn*, *Censor Beep*, *Ba-Dum-Tss*, *Sad Trombone*, *Dramatic Boom*, *Ding!*, *Buzzer*, *Level Up*) + 4 custom pads, drag-and-drop any audio file, hotkeys `1–9, 0, -, =`, `Esc` to Stop All, works even while mic is muted!
- **📱 Wireless Stream Deck (`#deck` + QR Code)** — Scan a QR code from your desktop app with any phone/tablet on your Wi-Fi for instant touch control of Mute, Studio Record, Voice FX, Presets, Music Bed, and all 12 Soundboard pads.
- **⌨️ Global Windows Mute Hotkey (`Ctrl+Shift+M`) + Start with Windows** — Works inside full-screen games, Discord, and OBS.

---

## 🔄 Real-Time Signal Flow

```mermaid
flowchart LR
    MIC["🎙️ Mic In\n(Wave Neo / Any Mic)"] --> TRIM["Trim & Ø"]
    TRIM --> HPF["HPF\n12 / 24 dB"]
    HPF --> RNN["AI RNNoise\n+ VAD"]
    RNN --> VF["Voice Focus Pro\nDe-Reverb · Clarity\nWarmth · Auto-Level"]
    VF --> GATE["Noise Gate"]
    GATE --> EQ["5-Band EQ\n+ 60 FPS FFT"]
    EQ --> DEESS["Split-Band\nDe-Esser"]
    DEESS --> COMP["Broadcast\nCompressor"]
    COMP --> VFX["Voice FX\nPitch · Sub-Oct\n9 Presets"]
    VFX --> SPACE["ReverbFX\n+ Echo Delay"]
    SPACE --> LIM["ClipGuard\n3 ms Limiter"]
    LIM --> LUFS["BS.1770 LUFS\n+ Bypass / Mute"]

    LUFS --> VOUT["🔊 Virtual Mic\n(VB-Cable / BlackHole)"]
    LUFS -->|If Mon On| MON["🎧 Headphones"]
    LUFS -.-> WAV["🔴 Unlimited\nWAV Recorder"]
    SB["🎛️ 12-Pad\nSoundboard"] -.-> VOUT
    SB -.-> MON
    MUS["🎵 Music Bed\nAuto-Ducking"] -.-> VOUT
    MUS -.-> MON
```

---

## 📱 Wireless Stream Deck & Android

1. On your PC/Mac, click the **`Deck`** button in WaveForge's top bar.
2. Scan the **QR code** with your Android phone, iPhone, or tablet on the same Wi-Fi — **or** install **`WaveForge-v1.5.0-Android.apk`**.
3. The **Android app** includes **two full modes**:
   - **Stream Deck Remote:** Connects wirelessly to your PC/Mac WaveForge instance with keep-screen-on & remembered IP.
   - **Portable USB-C / Mic Studio:** Standalone 48 kHz Kotlin DSP engine supporting your **Elgato Wave Neo plugged directly into USB-C** or your phone mic (Gain, HPF, Gate, Compressor, DemonicFX, Reverb, ClipGuard + local `.wav` recording to `Music/WaveForge/`).

---

## 🔌 Virtual Mic Setup

<details>
<summary><b>Windows (VB-Audio Virtual Cable — Free)</b></summary>

1. Download & install [**VB-Audio Virtual Cable**](https://vb-audio.com/Cable/) *(one-time 2-min install)*.
2. In WaveForge → **Settings (gear)** → **Refresh**:
   - **Input:** `Mic In (Elgato Wave Neo)` *(or your mic)*
   - **Virtual Mic Output:** `CABLE Input (VB-Audio Virtual Cable)`
   - **Monitor Output:** `Headphones (Elgato Wave Neo)`
3. In **Discord** → *Voice & Video*: set Input Device to **`CABLE Output`** and turn off Discord Krisp / Noise Suppression.
4. In **OBS / Zoom / Games**: pick **`CABLE Output`** as your microphone.
</details>

<details>
<summary><b>macOS (BlackHole 2ch — Free & Open Source)</b></summary>

1. Install [**BlackHole 2ch**](https://existential.audio/blackhole/) (`brew install blackhole-2ch`).
2. Extract and open **`WaveForge Studio.app`** (grant Microphone permission when prompted).
3. In WaveForge → **Settings (gear)**: select your mic as Input and **`BlackHole 2ch`** as Virtual Mic Output.
4. In **Discord / OBS / Zoom**: select **`BlackHole 2ch`** as your microphone.
</details>

<details>
<summary><b>Linux (PipeWire / PulseAudio Virtual Mic — Free & Built-in)</b></summary>

1. Install **`WaveForge-v1.5.2-Linux-amd64.deb`** (`sudo dpkg -i WaveForge-*.deb`), extract **`WaveForge-v1.5.2-Linux-x64.tar.gz`** (`./install.sh`), or run the zero-footprint **`Portable.tar.gz`**.
2. Create a free virtual microphone sink (works on PipeWire & PulseAudio):
   ```bash
   pactl load-module module-null-sink sink_name=WaveForgeSink sink_properties=device.description=WaveForge_Virtual_Mic
   ```
3. In WaveForge → **Settings (gear)**: select your physical mic as Input and **`WaveForgeSink`** as Virtual Mic Output.
4. In **Discord / OBS / Zoom**: select **`Monitor of WaveForge_Virtual_Mic`** as your microphone.
</details>

---

## 🏗️ Architecture

| Layer | Technology |
| :--- | :--- |
| **Audio Engine** | Rust + `cpal` (Windows WASAPI / macOS CoreAudio / Linux ALSA & PipeWire) + lock-free `ringbuf` SPSC + `arc-swap` |
| **DSP Modules** | Pure Rust (`nnnoiseless` RNNoise, `rustfft`, RBJ `f64` biquads, ITU-R BS.1770 LUFS, dual-tap Hann pitch shifter, 8-comb Freeverb, sidechain music ducker, streaming WAV writer) |
| **API & Telemetry** | `axum` + `tokio` + WebSocket (30 FPS meters, FFT, LUFS, recorder & deck sync) |
| **Desktop Shell** | `rust-embed` single binary + Edge/Chrome App Mode + Win32 System Tray & `Ctrl+Shift+M` global hotkey |
| **Studio UI** | React 18 + TypeScript + Vite + Tailwind CSS + `qrcode` |
| **Android App** | Kotlin + Material 3 + real-time `AudioRecord`/`AudioTrack` 48 kHz DSP + Stream Deck WebView |
| **CI / Releases** | GitHub Actions multi-platform matrix (Windows x64, macOS arm64 + x64, Linux `.deb` + `.tar.gz`, Android APK + SHA256SUMS) |

---

<details>
<summary><b>🛠️ Build From Source & CLI Flags</b></summary>

```powershell
git clone https://github.com/rakib015/WaveForge.git
cd WaveForge

# 1. Build React Studio UI
cd frontend
pnpm install
pnpm build

# 2. Run all 15 Rust DSP, LUFS, Calibration, Music & WAV tests
cd ..\backend
cargo test

# 3. Build standalone release binary (embeds frontend/dist)
cargo build --release
```

**Optional CLI Flags:**
```text
waveforge.exe --port 17845     # Custom HTTP/WS port (default: 17845)
waveforge.exe --local-only     # Bind 127.0.0.1 only (disables LAN Wireless Deck)
waveforge.exe --no-browser     # Start engine & tray without opening UI window
waveforge.exe --no-tray        # Run headless without system tray icon
```
</details>

---

## 📄 License

Released under the [**MIT License**](./LICENSE) © 2026 [**rakib015**](https://github.com/rakib015).

*WaveForge Studio is an independent open-source project and is not affiliated with or endorsed by Corsair / Elgato.*
