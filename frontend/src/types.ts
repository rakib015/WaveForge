export type EqFilterType = 'low_shelf' | 'bell' | 'high_shelf';

export interface EqBandParams {
  enabled: boolean;
  filter_type: EqFilterType;
  freq_hz: number;
  gain_db: number;
  q: number;
}

export interface HpfParams {
  enabled: boolean;
  freq_hz: number;
  slope_db: number;
}

export interface DenoiseParams {
  enabled: boolean;
  strength: number;
}

export interface VoiceFocusParams {
  enabled: boolean;
  dereverb_amount: number;
  clarity: number;
  warmth: number;
  auto_level_enabled: boolean;
  auto_level_target_db: number;
}

export interface GateParams {
  enabled: boolean;
  threshold_db: number;
  hysteresis_db: number;
  range_db: number;
  attack_ms: number;
  hold_ms: number;
  release_ms: number;
}

export interface DeEsserParams {
  enabled: boolean;
  freq_hz: number;
  threshold_db: number;
  max_reduction_db: number;
  listen_sibilance: boolean;
}

export interface CompressorParams {
  enabled: boolean;
  threshold_db: number;
  ratio: number;
  knee_db: number;
  attack_ms: number;
  release_ms: number;
  makeup_db: number;
  auto_makeup: boolean;
}

export interface VoiceFxParams {
  enabled: boolean;
  preset: string;
  pitch_semitones: number;
  sub_octave_mix: number;
  drive: number;
  ring_mod_hz: number;
  ring_mod_mix: number;
  bitcrush: number;
  wobble_hz: number;
  wobble_depth: number;
  radio_filter: boolean;
  mix: number;
}

export interface ReverbParams {
  enabled: boolean;
  space: string;
  room_size: number;
  damping: number;
  pre_delay_ms: number;
  mix: number;
}

export interface DelayParams {
  enabled: boolean;
  delay_ms: number;
  feedback: number;
  tone_hz: number;
  mix: number;
}

export interface LimiterParams {
  enabled: boolean;
  ceiling_db: number;
  release_ms: number;
}

export interface DspParams {
  input_gain_db: number;
  polarity_invert: boolean;
  hpf: HpfParams;
  denoise: DenoiseParams;
  voice_focus: VoiceFocusParams;
  gate: GateParams;
  eq_enabled: boolean;
  eq_bands: [EqBandParams, EqBandParams, EqBandParams, EqBandParams, EqBandParams];
  deesser: DeEsserParams;
  compressor: CompressorParams;
  voice_fx: VoiceFxParams;
  reverb: ReverbParams;
  delay: DelayParams;
  limiter: LimiterParams;
  output_gain_db: number;
  mute: boolean;
  bypass: boolean;
}

export interface Preset {
  id: string;
  name: string;
  description: string;
  builtin: boolean;
  params: DspParams;
}

export interface SoundboardConfig {
  master_volume: number;
  route_to_mic: boolean;
  route_to_monitor: boolean;
}

export interface SoundboardPadInfo {
  id: string;
  name: string;
  color: string;
  hotkey: string;
  volume: number;
  builtin: boolean;
  duration_seconds: number;
  has_audio: boolean;
}

export interface MusicDeckConfig {
  volume: number;
  loop_enabled: boolean;
  route_to_mic: boolean;
  route_to_monitor: boolean;
  ducking_enabled: boolean;
  duck_depth_db: number;
  duck_release_ms: number;
}

export interface MusicDeckState {
  playing: boolean;
  track_name: string;
  is_custom: boolean;
  position_seconds: number;
  duration_seconds: number;
  duck_gr_db: number;
}

export interface StudioRecorderState {
  recording: boolean;
  dual_track: boolean;
  elapsed_seconds: number;
  last_file: string | null;
  output_dir: string;
  error: string | null;
}

export type CalibrationStage = 'idle' | 'measuring_noise' | 'measuring_speech' | 'complete';

export interface CalibrationState {
  stage: CalibrationStage;
  progress: number;
  remaining_seconds: number;
  noise_floor_db: number;
  speech_rms_db: number;
  speech_peak_db: number;
  message: string;
}

export interface RoutingConfig {
  input_device: string | null;
  virtual_output_device: string | null;
  monitor_output_device: string | null;
  monitor_enabled: boolean;
  monitor_gain_db: number;
}

export interface DeviceList {
  platform: string;
  inputs: string[];
  outputs: string[];
  default_input: string | null;
  default_output: string | null;
  vb_cable_installed: boolean;
  vb_cable_output_name: string | null;
  elgato_mic_name: string | null;
  elgato_headphones_name: string | null;
}

export type TestRecorderMode = 'idle' | 'recording' | 'playing_processed' | 'playing_raw';

export interface TestRecorderState {
  mode: TestRecorderMode;
  recorded_seconds: number;
  playback_seconds: number;
  max_seconds: number;
  has_recording: boolean;
}

export interface TelemetryFrame {
  input_rms_db: number;
  input_peak_db: number;
  output_rms_db: number;
  output_peak_db: number;
  vad_probability: number;
  dereverb_gr_db: number;
  auto_level_gain_db: number;
  momentary_lufs: number;
  short_term_lufs: number;
  integrated_lufs: number;
  gate_open: boolean;
  gate_gr_db: number;
  deesser_gr_db: number;
  comp_gr_db: number;
  limiter_gr_db: number;
  clip_prevented: boolean;
  pre_fft: number[];
  post_fft: number[];
  latency_ms: number;
  engine_running: boolean;
  input_connected: boolean;
  virtual_out_connected: boolean;
  monitor_out_connected: boolean;
  last_error: string | null;
  recorder: TestRecorderState;
  active_soundboard_pads: string[];
  music: MusicDeckState;
  studio_recorder: StudioRecorderState;
  calibration: CalibrationState;
}

export interface NetworkInfo {
  lan_ip: string;
  port: number;
  deck_url: string;
}

export interface AppStateResponse {
  active_preset_id: string;
  params: DspParams;
  routing: RoutingConfig;
  presets: Preset[];
  devices: DeviceList;
  telemetry: TelemetryFrame;
  soundboard_config: SoundboardConfig;
  soundboard_pads: SoundboardPadInfo[];
  music_config: MusicDeckConfig;
  autostart_enabled: boolean;
  platform: string;
  portable_mode?: boolean;
  data_dir?: string;
}
