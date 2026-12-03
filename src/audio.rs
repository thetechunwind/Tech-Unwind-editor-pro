use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use hound::{SampleFormat, WavSpec, WavWriter};

use crate::media::{AssetStore, DecodedAudio};
use crate::model::Project;

#[derive(Clone)]
struct ActiveAudioClip {
    start: f64,
    dur: f64,
    trim: f64,
    vol: f32,
    fade_in: f64,
    fade_out: f64,
    audio: DecodedAudio,
}

#[derive(Default)]
struct MixerSnapshot {
    clips: Vec<ActiveAudioClip>,
}

pub struct AudioEngine {
    playing: Arc<AtomicBool>,
    /// Current sample position at 48,000 Hz
    sample_pos: Arc<AtomicU64>,
    snapshot: Arc<Mutex<MixerSnapshot>>,
    _stream: Option<cpal::Stream>,
    device_sr: u32,
}

impl AudioEngine {
    pub fn new() -> Self {
        let playing = Arc::new(AtomicBool::new(false));
        let sample_pos = Arc::new(AtomicU64::new(0));
        let snapshot = Arc::new(Mutex::new(MixerSnapshot::default()));

        let (stream, device_sr) = Self::init_stream(
            Arc::clone(&playing),
            Arc::clone(&sample_pos),
            Arc::clone(&snapshot),
        );

        Self {
            playing,
            sample_pos,
            snapshot,
            _stream: stream,
            device_sr,
        }
    }

    fn init_stream(
        playing: Arc<AtomicBool>,
        sample_pos: Arc<AtomicU64>,
        snapshot: Arc<Mutex<MixerSnapshot>>,
    ) -> (Option<cpal::Stream>, u32) {
        let host = cpal::default_host();
        let Some(device) = host.default_output_device() else {
            return (None, 48000);
        };
        let Ok(supported) = device.default_output_config() else {
            return (None, 48000);
        };
        let config: cpal::StreamConfig = supported.into();
        let sr = config.sample_rate.0.max(8000);
        let channels = config.channels as usize;

        let stream = device.build_output_stream(
            &config,
            move |data: &mut [f32], _| {
                if !playing.load(Ordering::Relaxed) {
                    data.fill(0.0);
                    return;
                }
                let snap = snapshot.lock().ok();
                let mut pos = sample_pos.load(Ordering::Relaxed);
                let dt_per_frame = 1.0 / sr as f64;

                for frame in data.chunks_mut(channels) {
                    let t = pos as f64 * dt_per_frame;
                    let mut sum_l = 0.0_f32;
                    let mut sum_r = 0.0_f32;
                    if let Some(ref s) = snap {
                        for c in &s.clips {
                            if t >= c.start && t < c.start + c.dur {
                                let lt = t - c.start;
                                let src_t = c.trim + lt;
                                let src_idx = (src_t * 48000.0).floor() as isize;
                                let max_frames = (c.audio.samples_stereo_48k.len() / 2) as isize;
                                if src_idx >= 0 && src_idx < max_frames {
                                    let mut gain = c.vol;
                                    if c.fade_in > 0.0 && lt < c.fade_in {
                                        gain *= (lt / c.fade_in).clamp(0.0, 1.0) as f32;
                                    }
                                    if c.fade_out > 0.0 && lt > c.dur - c.fade_out {
                                        gain *= ((c.dur - lt) / c.fade_out).clamp(0.0, 1.0) as f32;
                                    }
                                    let i = src_idx as usize * 2;
                                    sum_l += c.audio.samples_stereo_48k[i] * gain;
                                    sum_r += c.audio.samples_stereo_48k[i + 1] * gain;
                                }
                            }
                        }
                    }
                    let l = sum_l.clamp(-1.0, 1.0);
                    let r = sum_r.clamp(-1.0, 1.0);
                    if channels == 1 {
                        frame[0] = (l + r) * 0.5;
                    } else {
                        frame[0] = l;
                        frame[1] = r;
                        for ch in frame.iter_mut().skip(2) {
                            *ch = 0.0;
                        }
                    }
                    pos += 1;
                }
                sample_pos.store(pos, Ordering::Relaxed);
            },
            |err| {
                eprintln!("cpal stream error: {err}");
            },
            None,
        );

        match stream {
            Ok(s) => {
                let _ = s.play();
                (Some(s), sr)
            }
            Err(_) => (None, sr),
        }
    }

    pub fn sync_project(&self, prj: &Project, assets: &AssetStore) {
        let mut active = Vec::new();
        for c in &prj.clips {
            if c.mute {
                continue;
            }
            if let Some(trk) = prj.track_by_id(c.track) {
                if trk.mute {
                    continue;
                }
            }
            let Some(aid) = c.asset_id else { continue };
            let Some(audio) = assets.audios.get(&aid) else { continue };
            let trk_vol = prj.track_by_id(c.track).map(|t| t.vol).unwrap_or(1.0);
            let vol = (c.vol * trk_vol).max(0.0);
            active.push(ActiveAudioClip {
                start: c.start,
                dur: c.dur,
                trim: c.trim,
                vol,
                fade_in: c.fade_in,
                fade_out: c.fade_out,
                audio: audio.clone(),
            });
        }
        if let Ok(mut snap) = self.snapshot.lock() {
            snap.clips = active;
        }
    }

    pub fn set_playing(&self, play: bool, at_time_sec: f64) {
        self.seek(at_time_sec);
        self.playing.store(play, Ordering::Relaxed);
    }

    pub fn seek(&self, time_sec: f64) {
        let pos = (time_sec.max(0.0) * self.device_sr as f64).round() as u64;
        self.sample_pos.store(pos, Ordering::Relaxed);
    }
}

/// Mixdown all audible clips on timeline into 48kHz interleaved stereo PCM (`f32`).
pub fn mixdown_pcm(prj: &Project, assets: &AssetStore, duration_sec: f64) -> Option<Vec<f32>> {
    let sr = 48000usize;
    let total_frames = (duration_sec.max(0.0) * sr as f64).ceil() as usize;
    if total_frames == 0 {
        return None;
    }

    let mut active = Vec::new();
    for c in &prj.clips {
        if c.mute {
            continue;
        }
        if let Some(trk) = prj.track_by_id(c.track) {
            if trk.mute {
                continue;
            }
        }
        let Some(aid) = c.asset_id else { continue };
        let Some(audio) = assets.audios.get(&aid) else { continue };
        let trk_vol = prj.track_by_id(c.track).map(|t| t.vol).unwrap_or(1.0);
        let vol = (c.vol * trk_vol).max(0.0);
        active.push(ActiveAudioClip {
            start: c.start,
            dur: c.dur,
            trim: c.trim,
            vol,
            fade_in: c.fade_in,
            fade_out: c.fade_out,
            audio: audio.clone(),
        });
    }
    if active.is_empty() {
        return None;
    }

    let mut out = vec![0.0_f32; total_frames * 2];
    for c in &active {
        let f_start = ((c.start.max(0.0) * sr as f64).floor() as usize).min(total_frames);
        let f_end = (((c.start + c.dur).max(0.0) * sr as f64).ceil() as usize).min(total_frames);
        let src_max = c.audio.samples_stereo_48k.len() / 2;
        for f in f_start..f_end {
            let t = f as f64 / sr as f64;
            let lt = t - c.start;
            let src_t = c.trim + lt;
            let src_idx = (src_t * sr as f64).floor() as isize;
            if src_idx < 0 || src_idx as usize >= src_max {
                continue;
            }
            let mut gain = c.vol;
            if c.fade_in > 0.0 && lt < c.fade_in {
                gain *= (lt / c.fade_in).clamp(0.0, 1.0) as f32;
            }
            if c.fade_out > 0.0 && lt > c.dur - c.fade_out {
                gain *= ((c.dur - lt) / c.fade_out).clamp(0.0, 1.0) as f32;
            }
            let si = src_idx as usize * 2;
            out[f * 2] += c.audio.samples_stereo_48k[si] * gain;
            out[f * 2 + 1] += c.audio.samples_stereo_48k[si + 1] * gain;
        }
    }
    for s in &mut out {
        *s = s.clamp(-1.0, 1.0);
    }
    Some(out)
}

pub fn write_wav_file(path: &Path, stereo_48k: &[f32]) -> Result<(), String> {
    let spec = WavSpec {
        channels: 2,
        sample_rate: 48000,
        bits_per_sample: 16,
        sample_format: SampleFormat::Int,
    };
    let mut writer = WavWriter::create(path, spec).map_err(|e| format!("WAV create error: {e}"))?;
    for &s in stereo_48k {
        let v = (s.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        writer
            .write_sample(v)
            .map_err(|e| format!("WAV write error: {e}"))?;
    }
    writer.finalize().map_err(|e| format!("WAV finalize error: {e}"))?;
    Ok(())
}

pub fn write_wav_bytes(stereo_48k: &[f32]) -> Result<Vec<u8>, String> {
    let spec = WavSpec {
        channels: 2,
        sample_rate: 48000,
        bits_per_sample: 16,
        sample_format: SampleFormat::Int,
    };
    let mut cursor = std::io::Cursor::new(Vec::new());
    {
        let mut writer =
            WavWriter::new(&mut cursor, spec).map_err(|e| format!("WAV mem error: {e}"))?;
        for &s in stereo_48k {
            let v = (s.clamp(-1.0, 1.0) * 32767.0).round() as i16;
            writer
                .write_sample(v)
                .map_err(|e| format!("WAV write error: {e}"))?;
        }
        writer
            .finalize()
            .map_err(|e| format!("WAV finalize error: {e}"))?;
    }
    Ok(cursor.into_inner())
}
