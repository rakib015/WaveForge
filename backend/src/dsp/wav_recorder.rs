use std::fs::{self, File};
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::mpsc::{sync_channel, SyncSender};
use std::thread::{self, JoinHandle};
use std::time::{SystemTime, UNIX_EPOCH};

use directories::UserDirs;
use serde::{Deserialize, Serialize};

use super::params::{BLOCK_SIZE, SAMPLE_RATE_U32};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudioRecorderState {
    pub recording: bool,
    pub dual_track: bool,
    pub elapsed_seconds: f32,
    pub last_file: Option<String>,
    pub output_dir: String,
    pub error: Option<String>,
}

impl Default for StudioRecorderState {
    fn default() -> Self {
        Self {
            recording: false,
            dual_track: true,
            elapsed_seconds: 0.0,
            last_file: None,
            output_dir: recordings_dir().display().to_string(),
            error: None,
        }
    }
}

pub fn recordings_dir() -> PathBuf {
    if let Some(ud) = UserDirs::new() {
        let base = ud
            .document_dir()
            .unwrap_or_else(|| ud.home_dir());
        let dir = base.join("WaveForge Recordings");
        let _ = fs::create_dir_all(&dir);
        dir
    } else {
        let dir = PathBuf::from("WaveForge Recordings");
        let _ = fs::create_dir_all(&dir);
        dir
    }
}

enum RecMsg {
    Block {
        proc_samples: [f32; BLOCK_SIZE],
        raw_samples: Option<[f32; BLOCK_SIZE]>,
    },
    Stop,
}

fn write_wav_header(w: &mut BufWriter<File>, data_bytes: u32) -> std::io::Result<()> {
    let total_size = 36u32.saturating_add(data_bytes);
    w.write_all(b"RIFF")?;
    w.write_all(&total_size.to_le_bytes())?;
    w.write_all(b"WAVE")?;
    w.write_all(b"fmt ")?;
    w.write_all(&16u32.to_le_bytes())?;
    w.write_all(&1u16.to_le_bytes())?; // PCM
    w.write_all(&1u16.to_le_bytes())?; // Mono
    w.write_all(&SAMPLE_RATE_U32.to_le_bytes())?;
    w.write_all(&(SAMPLE_RATE_U32 * 2).to_le_bytes())?; // Byte rate
    w.write_all(&2u16.to_le_bytes())?; // Block align
    w.write_all(&16u16.to_le_bytes())?; // 16-bit
    w.write_all(b"data")?;
    w.write_all(&data_bytes.to_le_bytes())?;
    Ok(())
}

fn finalize_wav(mut w: BufWriter<File>, data_bytes: u32) {
    let _ = w.flush();
    if w.seek(SeekFrom::Start(0)).is_ok() {
        let _ = write_wav_header(&mut w, data_bytes);
    }
    let _ = w.flush();
}

/// Non-blocking unlimited streaming WAV voice recorder.
/// Disk I/O happens exclusively on a dedicated writer thread (zero real-time stalls).
pub struct StudioWavRecorder {
    tx: Option<SyncSender<RecMsg>>,
    handle: Option<JoinHandle<()>>,
    dual_track: bool,
    blocks_written: usize,
    last_file: Option<String>,
    output_dir: PathBuf,
    last_error: Option<String>,
}

impl Default for StudioWavRecorder {
    fn default() -> Self {
        Self::new(recordings_dir())
    }
}

impl StudioWavRecorder {
    pub fn new(output_dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&output_dir);
        Self {
            tx: None,
            handle: None,
            dual_track: true,
            blocks_written: 0,
            last_file: None,
            output_dir,
            last_error: None,
        }
    }

    pub fn start(&mut self, dual_track: bool) -> Result<String, String> {
        self.stop();
        let _ = fs::create_dir_all(&self.output_dir);

        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let base_name = format!("WaveForge_{ts}");
        let proc_path = self.output_dir.join(format!("{base_name}.wav"));
        let raw_path = self.output_dir.join(format!("{base_name}_raw.wav"));

        let proc_file = File::create(&proc_path)
            .map_err(|e| format!("Failed to create recording file: {e}"))?;
        let mut proc_writer = BufWriter::with_capacity(64 * 1024, proc_file);
        write_wav_header(&mut proc_writer, 0)
            .map_err(|e| format!("Failed to write WAV header: {e}"))?;

        let mut raw_writer = if dual_track {
            let rf = File::create(&raw_path)
                .map_err(|e| format!("Failed to create raw backup file: {e}"))?;
            let mut rw = BufWriter::with_capacity(64 * 1024, rf);
            write_wav_header(&mut rw, 0)
                .map_err(|e| format!("Failed to write raw WAV header: {e}"))?;
            Some(rw)
        } else {
            None
        };

        let (tx, rx) = sync_channel::<RecMsg>(256); // ~2.5s buffer
        let handle = thread::Builder::new()
            .name("waveforge-wav-writer".to_string())
            .spawn(move || {
                let mut proc_bytes = 0u32;
                let mut raw_bytes = 0u32;
                let mut pcm = [0u8; BLOCK_SIZE * 2];

                while let Ok(msg) = rx.recv() {
                    match msg {
                        RecMsg::Block {
                            proc_samples,
                            raw_samples,
                        } => {
                            for (i, &s) in proc_samples.iter().enumerate() {
                                let v = (s.clamp(-1.0, 1.0) * 32_767.0) as i16;
                                let b = v.to_le_bytes();
                                pcm[i * 2] = b[0];
                                pcm[i * 2 + 1] = b[1];
                            }
                            if proc_writer.write_all(&pcm).is_ok() {
                                proc_bytes = proc_bytes.saturating_add(pcm.len() as u32);
                            }

                            if let (Some(ref mut rw), Some(raw_s)) = (&mut raw_writer, raw_samples)
                            {
                                for (i, &s) in raw_s.iter().enumerate() {
                                    let v = (s.clamp(-1.0, 1.0) * 32_767.0) as i16;
                                    let b = v.to_le_bytes();
                                    pcm[i * 2] = b[0];
                                    pcm[i * 2 + 1] = b[1];
                                }
                                if rw.write_all(&pcm).is_ok() {
                                    raw_bytes = raw_bytes.saturating_add(pcm.len() as u32);
                                }
                            }
                        }
                        RecMsg::Stop => break,
                    }
                }

                finalize_wav(proc_writer, proc_bytes);
                if let Some(rw) = raw_writer {
                    finalize_wav(rw, raw_bytes);
                }
            })
            .map_err(|e| format!("Failed to spawn WAV writer thread: {e}"))?;

        let display_name = proc_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or(base_name);

        self.tx = Some(tx);
        self.handle = Some(handle);
        self.dual_track = dual_track;
        self.blocks_written = 0;
        self.last_file = Some(display_name.clone());
        self.last_error = None;
        Ok(display_name)
    }

    pub fn push_block(&mut self, proc_samples: &[f32; BLOCK_SIZE], raw_samples: &[f32; BLOCK_SIZE]) {
        if let Some(ref tx) = self.tx {
            let msg = RecMsg::Block {
                proc_samples: *proc_samples,
                raw_samples: if self.dual_track {
                    Some(*raw_samples)
                } else {
                    None
                },
            };
            if tx.try_send(msg).is_ok() {
                self.blocks_written += 1;
            }
        }
    }

    pub fn stop(&mut self) {
        if let Some(tx) = self.tx.take() {
            let _ = tx.send(RecMsg::Stop);
        }
        if let Some(jh) = self.handle.take() {
            let _ = jh.join();
        }
    }

    pub fn state(&self) -> StudioRecorderState {
        StudioRecorderState {
            recording: self.tx.is_some(),
            dual_track: self.dual_track,
            elapsed_seconds: (self.blocks_written * BLOCK_SIZE) as f32 / SAMPLE_RATE_U32 as f32,
            last_file: self.last_file.clone(),
            output_dir: self.output_dir.display().to_string(),
            error: self.last_error.clone(),
        }
    }
}

impl Drop for StudioWavRecorder {
    fn drop(&mut self) {
        self.stop();
    }
}
