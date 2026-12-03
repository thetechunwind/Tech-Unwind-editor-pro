use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use image::codecs::png::PngEncoder;
use image::{ColorType, ImageEncoder};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

use crate::audio::{mixdown_pcm, write_wav_file};
use crate::media::{find_ffmpeg, AssetStore};
use crate::model::{CanvasBg, Project};
use crate::render::compose_frame;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Mp4WithAudio,
    Mp4SeparateWav,
    PngZipAndWav,
}

impl ExportFormat {
    pub fn label(self) -> &'static str {
        match self {
            Self::Mp4WithAudio => "MP4 Video with Synced Audio (H.264 + AAC)",
            Self::Mp4SeparateWav => "MP4 Video + separate WAV (for DaVinci Resolve)",
            Self::PngZipAndWav => "PNG sequence in a ZIP (+ WAV)",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ExportProgress {
    pub running: bool,
    pub frame: usize,
    pub total: usize,
    pub status: String,
    pub finished_ok: Option<String>,
    pub error: Option<String>,
}

impl Default for ExportProgress {
    fn default() -> Self {
        Self {
            running: false,
            frame: 0,
            total: 0,
            status: String::new(),
            finished_ok: None,
            error: None,
        }
    }
}

pub struct ExportHandle {
    pub progress: Arc<Mutex<ExportProgress>>,
    pub cancel: Arc<AtomicBool>,
}

impl ExportHandle {
    pub fn new() -> Self {
        Self {
            progress: Arc::new(Mutex::new(ExportProgress::default())),
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }
}

/// Convert premultiplied RGBA (`tiny-skia`) to straight RGBA for PNG / FFmpeg.
fn unpremultiply_rgba(premul: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(premul.len());
    for px in premul.chunks_exact(4) {
        let a = px[3];
        if a == 255 || a == 0 {
            out.extend_from_slice(px);
        } else {
            let af = a as f32 / 255.0;
            out.push(((px[0] as f32 / af).round().clamp(0.0, 255.0)) as u8);
            out.push(((px[1] as f32 / af).round().clamp(0.0, 255.0)) as u8);
            out.push(((px[2] as f32 / af).round().clamp(0.0, 255.0)) as u8);
            out.push(a);
        }
    }
    out
}

pub fn start_export(
    handle: &ExportHandle,
    prj: Project,
    assets: AssetStore,
    scale: u32,
    format: ExportFormat,
    out_path: PathBuf,
) {
    let progress = Arc::clone(&handle.progress);
    let cancel = Arc::clone(&handle.cancel);
    cancel.store(false, Ordering::Relaxed);

    {
        let mut p = progress.lock().unwrap();
        p.running = true;
        p.frame = 0;
        p.total = 0;
        p.status = "Preparing export…".into();
        p.finished_ok = None;
        p.error = None;
    }

    std::thread::spawn(move || {
        let res = run_export_blocking(&progress, &cancel, &prj, &assets, scale, format, &out_path);
        let mut p = progress.lock().unwrap();
        p.running = false;
        match res {
            Ok(msg) => {
                p.status = msg.clone();
                p.finished_ok = Some(msg);
            }
            Err(err) => {
                p.status = err.clone();
                p.error = Some(err);
            }
        }
    });
}

fn set_status(progress: &Arc<Mutex<ExportProgress>>, frame: usize, total: usize, msg: String) {
    if let Ok(mut p) = progress.lock() {
        p.frame = frame;
        p.total = total;
        p.status = msg;
    }
}

fn run_export_blocking(
    progress: &Arc<Mutex<ExportProgress>>,
    cancel: &Arc<AtomicBool>,
    prj: &Project,
    assets: &AssetStore,
    scale: u32,
    format: ExportFormat,
    out_path: &PathBuf,
) -> Result<String, String> {
    let dur = prj.duration();
    if dur <= 0.0 {
        return Err("Timeline is empty — add clips before exporting.".into());
    }
    let w = (prj.w * scale).max(2);
    let h = (prj.h * scale).max(2);
    let fps = prj.fps.max(1);
    let total_frames = ((dur * fps as f64).round() as usize).max(1);

    set_status(progress, 0, total_frames, "Mixing audio track…".into());
    let mixed_pcm = mixdown_pcm(prj, assets, dur);

    if format == ExportFormat::PngZipAndWav {
        let file = std::fs::File::create(out_path)
            .map_err(|e| format!("Could not create ZIP '{}': {e}", out_path.display()))?;
        let mut zip = ZipWriter::new(file);
        let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

        for i in 0..total_frames {
            if cancel.load(Ordering::Relaxed) {
                return Err("Export cancelled.".into());
            }
            let t = i as f64 * dur / total_frames as f64;
            set_status(
                progress,
                i + 1,
                total_frames,
                format!("Rendering PNG frame {} of {} ({}×{})…", i + 1, total_frames, w, h),
            );
            let pm = compose_frame(prj, assets, w, h, t, None, false);
            let straight = unpremultiply_rgba(pm.data());
            let mut png_bytes = Vec::new();
            PngEncoder::new(&mut png_bytes)
                .write_image(&straight, w, h, ColorType::Rgba8.into())
                .map_err(|e| format!("PNG encode failed: {e}"))?;

            let entry_name = format!("tech-unwind-edit_{:05}.png", i + 1);
            zip.start_file(entry_name, opts)
                .map_err(|e| format!("ZIP write failed: {e}"))?;
            zip.write_all(&png_bytes)
                .map_err(|e| format!("ZIP write failed: {e}"))?;
        }

        zip.finish().map_err(|e| format!("ZIP finalize failed: {e}"))?;

        if let Some(ref pcm) = mixed_pcm {
            let wav_path = out_path.with_extension("wav");
            write_wav_file(&wav_path, pcm)?;
            return Ok(format!(
                "Exported PNG sequence ZIP and audio WAV to {}",
                out_path.display()
            ));
        }
        return Ok(format!("Exported PNG sequence ZIP to {}", out_path.display()));
    }

    // MP4 export via FFmpeg
    let ffmpeg = find_ffmpeg().ok_or_else(|| {
        "FFmpeg binary not found. Install FFmpeg (or download the bundled macOS release from GitHub) to export H.264 MP4, or use PNG sequence ZIP.".to_string()
    })?;

    let mut temp_wav: Option<PathBuf> = None;
    let separate_wav = format == ExportFormat::Mp4SeparateWav;

    if let Some(ref pcm) = mixed_pcm {
        if separate_wav {
            let wav_out = out_path.with_extension("wav");
            write_wav_file(&wav_out, pcm)?;
        } else {
            let tw = std::env::temp_dir().join(format!("tu_exp_{}.wav", std::process::id()));
            write_wav_file(&tw, pcm)?;
            temp_wav = Some(tw);
        }
    }

    let bg_mode = if prj.bg == CanvasBg::Clear {
        Some(CanvasBg::Chroma)
    } else {
        None
    };

    // Ensure even dimensions for H.264 yuv420p
    let enc_w = w & !1;
    let enc_h = h & !1;

    let mut cmd = Command::new(&ffmpeg);
    cmd.arg("-y")
        .args(["-f", "rawvideo"])
        .args(["-pixel_format", "rgba"])
        .args(["-video_size", &format!("{enc_w}x{enc_h}")])
        .args(["-framerate", &fps.to_string()])
        .args(["-i", "-"]);

    if let Some(ref tw) = temp_wav {
        cmd.arg("-i").arg(tw);
    }

    cmd.args(["-c:v", "libx264"])
        .args(["-pix_fmt", "yuv420p"])
        .args(["-preset", "medium"])
        .args(["-crf", "18"])
        .args(["-movflags", "+faststart"]);

    if temp_wav.is_some() {
        cmd.args(["-c:a", "aac"]).args(["-b:a", "192k"]).arg("-shortest");
    }

    cmd.arg(out_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to launch FFmpeg: {e}"))?;

    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| "Failed to open FFmpeg stdin".to_string())?;

    for i in 0..total_frames {
        if cancel.load(Ordering::Relaxed) {
            drop(stdin);
            let _ = child.kill();
            if let Some(ref tw) = temp_wav {
                let _ = std::fs::remove_file(tw);
            }
            return Err("Export cancelled.".into());
        }
        let t = i as f64 * dur / total_frames as f64;
        set_status(
            progress,
            i + 1,
            total_frames,
            format!("Encoding frame {} of {} at {}×{}…", i + 1, total_frames, enc_w, enc_h),
        );
        let pm = compose_frame(prj, assets, enc_w, enc_h, t, bg_mode, false);
        let straight = unpremultiply_rgba(pm.data());
        if let Err(e) = stdin.write_all(&straight) {
            drop(stdin);
            let output = child.wait_with_output().ok();
            let err_txt = output
                .map(|o| String::from_utf8_lossy(&o.stderr).to_string())
                .unwrap_or_default();
            if let Some(ref tw) = temp_wav {
                let _ = std::fs::remove_file(tw);
            }
            return Err(format!("FFmpeg pipe error: {e}\n{err_txt}"));
        }
    }

    drop(stdin);
    set_status(progress, total_frames, total_frames, "Finalizing MP4 container…".into());
    let output = child
        .wait_with_output()
        .map_err(|e| format!("FFmpeg wait error: {e}"))?;

    if let Some(ref tw) = temp_wav {
        let _ = std::fs::remove_file(tw);
    }

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("FFmpeg failed:\n{stderr}"));
    }

    if separate_wav && mixed_pcm.is_some() {
        Ok(format!(
            "Exported MP4 + separate WAV to {}",
            out_path.display()
        ))
    } else {
        Ok(format!("Export complete: {}", out_path.display()))
    }
}
