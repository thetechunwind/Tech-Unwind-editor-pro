use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use tiny_skia::{IntSize, Pixmap};

#[derive(Clone)]
pub struct DecodedImage {
    pub width: u32,
    pub height: u32,
    /// Premultiplied RGBA bytes ready for `tiny_skia::PixmapRef`
    pub premul_rgba: Arc<Vec<u8>>,
    /// Straight RGBA bytes for image processing / sampling
    pub straight_rgba: Arc<Vec<u8>>,
}

impl DecodedImage {
    pub fn from_rgba(width: u32, height: u32, straight: Vec<u8>) -> Self {
        let mut premul = straight.clone();
        for px in premul.chunks_exact_mut(4) {
            let a = px[3] as f32 / 255.0;
            px[0] = (px[0] as f32 * a).round().clamp(0.0, 255.0) as u8;
            px[1] = (px[1] as f32 * a).round().clamp(0.0, 255.0) as u8;
            px[2] = (px[2] as f32 * a).round().clamp(0.0, 255.0) as u8;
        }
        Self {
            width,
            height,
            premul_rgba: Arc::new(premul),
            straight_rgba: Arc::new(straight),
        }
    }

    pub fn as_pixmap_ref(&self) -> Option<tiny_skia::PixmapRef<'_>> {
        tiny_skia::PixmapRef::from_bytes(&self.premul_rgba, self.width, self.height)
    }

    pub fn to_pixmap(&self) -> Option<Pixmap> {
        let size = IntSize::from_wh(self.width, self.height)?;
        Pixmap::from_vec(self.premul_rgba.as_ref().clone(), size)
    }
}

#[derive(Clone)]
pub struct DecodedAudio {
    pub sample_rate: u32,
    pub channels: usize,
    /// Interleaved stereo 48kHz f32 samples (len = frames * 2)
    pub samples_stereo_48k: Arc<Vec<f32>>,
    pub duration: f64,
    pub peaks: Arc<Vec<f32>>,
}

#[derive(Clone)]
pub struct VideoAsset {
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub duration: f64,
    /// Quantized timestamp (ms / 33) -> decoded frame
    pub frame_cache: Arc<Mutex<HashMap<i64, DecodedImage>>>,
}

#[derive(Default)]
pub struct AssetStore {
    pub next_id: u64,
    pub images: HashMap<u64, DecodedImage>,
    pub audios: HashMap<u64, DecodedAudio>,
    pub videos: HashMap<u64, VideoAsset>,
    pub path_to_id: HashMap<PathBuf, u64>,
}

impl AssetStore {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            ..Default::default()
        }
    }

    pub fn alloc_id(&mut self) -> u64 {
        let id = self.next_id.max(1);
        self.next_id = id + 1;
        id
    }

    pub fn insert_image(&mut self, path: Option<&Path>, img: DecodedImage) -> u64 {
        let id = self.alloc_id();
        self.images.insert(id, img);
        if let Some(p) = path {
            self.path_to_id.insert(p.to_path_buf(), id);
        }
        id
    }

    pub fn insert_audio(&mut self, path: Option<&Path>, aud: DecodedAudio) -> u64 {
        let id = self.alloc_id();
        self.audios.insert(id, aud);
        if let Some(p) = path {
            self.path_to_id.insert(p.to_path_buf(), id);
        }
        id
    }

    pub fn insert_video(&mut self, path: &Path, vid: VideoAsset) -> u64 {
        let id = self.alloc_id();
        self.videos.insert(id, vid);
        self.path_to_id.insert(path.to_path_buf(), id);
        id
    }
}

/// Find `ffmpeg` binary across bundled `.app` Resources, local venv, Homebrew, and PATH.
pub fn find_ffmpeg() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(macos_dir) = exe.parent() {
            let res_ffmpeg = macos_dir.join("../Resources/ffmpeg");
            if res_ffmpeg.exists() {
                return Some(res_ffmpeg);
            }
            let sibling = macos_dir.join("ffmpeg");
            if sibling.exists() {
                return Some(sibling);
            }
        }
    }
    let candidates = [
        "whisper_env/bin/ffmpeg",
        "/opt/homebrew/bin/ffmpeg",
        "/usr/local/bin/ffmpeg",
        "/usr/bin/ffmpeg",
    ];
    for c in candidates {
        let p = PathBuf::from(c);
        if p.exists() {
            return Some(p);
        }
    }
    // Also check imageio-ffmpeg inside local whisper_env if present
    if let Ok(lib_entries) = std::fs::read_dir("whisper_env/lib") {
        for py_dir in lib_entries.flatten() {
            let bin_dir = py_dir.path().join("site-packages/imageio_ffmpeg/binaries");
            if let Ok(bins) = std::fs::read_dir(&bin_dir) {
                for b in bins.flatten() {
                    let p = b.path();
                    if p.is_file()
                        && p.file_name()
                            .and_then(|n| n.to_str())
                            .map(|s| s.starts_with("ffmpeg"))
                            .unwrap_or(false)
                    {
                        return Some(p);
                    }
                }
            }
        }
    }
    if let Ok(out) = Command::new("which").arg("ffmpeg").output() {
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !s.is_empty() {
                let p = PathBuf::from(s);
                if p.exists() {
                    return Some(p);
                }
            }
        }
    }
    None
}

pub fn find_ffprobe() -> Option<PathBuf> {
    if let Some(ff) = find_ffmpeg() {
        if let Some(dir) = ff.parent() {
            let fp = dir.join("ffprobe");
            if fp.exists() {
                return Some(fp);
            }
        }
    }
    for c in ["/opt/homebrew/bin/ffprobe", "/usr/local/bin/ffprobe"] {
        let p = PathBuf::from(c);
        if p.exists() {
            return Some(p);
        }
    }
    if let Ok(out) = Command::new("which").arg("ffprobe").output() {
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !s.is_empty() {
                return Some(PathBuf::from(s));
            }
        }
    }
    None
}

/// Resolve an asset file from workspace root or inside macOS `.app/Contents/Resources`.
pub fn resolve_resource_path(rel: &str) -> Option<PathBuf> {
    let p = PathBuf::from(rel);
    if p.exists() {
        return Some(p);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(macos_dir) = exe.parent() {
            let res = macos_dir.join("../Resources").join(rel);
            if res.exists() {
                return Some(res);
            }
        }
    }
    None
}

pub fn load_image_file(path: &Path) -> Result<DecodedImage, String> {
    // 1. Pure-Rust decode via `image` crate (PNG, JPEG, WebP, GIF, BMP, TIFF)
    if let Ok(dyn_img) = image::open(path) {
        let rgba = dyn_img.to_rgba8();
        let (w, h) = rgba.dimensions();
        return Ok(DecodedImage::from_rgba(w, h, rgba.into_raw()));
    }

    // 2. Fallback via macOS `sips` (for AVIF / HEIC / RAW)
    let tmp_png = std::env::temp_dir().join(format!(
        "tu_img_{}_{}.png",
        std::process::id(),
        path.file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("img")
            .replace(|c: char| !c.is_alphanumeric(), "_")
    ));
    if let Ok(out) = Command::new("sips")
        .arg("-s")
        .arg("format")
        .arg("png")
        .arg(path)
        .arg("--out")
        .arg(&tmp_png)
        .output()
    {
        if out.status.success() && tmp_png.exists() {
            let res = image::open(&tmp_png)
                .map_err(|e| format!("Failed reading converted PNG: {e}"))
                .map(|d| {
                    let rgba = d.to_rgba8();
                    let (w, h) = rgba.dimensions();
                    DecodedImage::from_rgba(w, h, rgba.into_raw())
                });
            let _ = std::fs::remove_file(&tmp_png);
            if res.is_ok() {
                return res;
            }
        }
    }

    // 3. Fallback via ffmpeg
    if let Some(ffmpeg) = find_ffmpeg() {
        let out = Command::new(ffmpeg)
            .args(["-y", "-i"])
            .arg(path)
            .args(["-frames:v", "1"])
            .arg(&tmp_png)
            .output()
            .map_err(|e| format!("ffmpeg error: {e}"))?;
        if out.status.success() && tmp_png.exists() {
            let res = image::open(&tmp_png)
                .map_err(|e| format!("Failed reading ffmpeg PNG: {e}"))
                .map(|d| {
                    let rgba = d.to_rgba8();
                    let (w, h) = rgba.dimensions();
                    DecodedImage::from_rgba(w, h, rgba.into_raw())
                });
            let _ = std::fs::remove_file(&tmp_png);
            return res;
        }
    }

    Err(format!(
        "Could not decode image '{}'. Supported: PNG, JPG, WebP, GIF, AVIF/HEIC (with macOS sips or ffmpeg).",
        path.display()
    ))
}

/// Decode any audio or video's audio track in pure Rust via Symphonia, resampled to 48kHz stereo.
pub fn load_audio_file(path: &Path) -> Result<DecodedAudio, String> {
    if let Ok(aud) = decode_audio_symphonia(path) {
        return Ok(aud);
    }
    // Fallback via ffmpeg -> temp wav -> hound
    if let Some(ffmpeg) = find_ffmpeg() {
        let tmp_wav = std::env::temp_dir().join(format!("tu_aud_{}.wav", std::process::id()));
        let out = Command::new(ffmpeg)
            .args(["-y", "-i"])
            .arg(path)
            .args(["-vn", "-ar", "48000", "-ac", "2", "-f", "wav"])
            .arg(&tmp_wav)
            .output()
            .map_err(|e| format!("ffmpeg audio decode failed: {e}"))?;
        if out.status.success() && tmp_wav.exists() {
            let res = decode_audio_symphonia(&tmp_wav);
            let _ = std::fs::remove_file(&tmp_wav);
            return res;
        }
    }
    Err(format!("Unable to decode audio '{}'", path.display()))
}

fn decode_audio_symphonia(path: &Path) -> Result<DecodedAudio, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("Open error: {e}"))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| format!("Probe error: {e}"))?;

    let mut format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != symphonia::core::codecs::CODEC_TYPE_NULL)
        .ok_or_else(|| "No supported audio track found".to_string())?;

    let track_id = track.id;
    let sr = track.codec_params.sample_rate.unwrap_or(48000);
    let ch = track
        .codec_params
        .channels
        .map(|c| c.count())
        .unwrap_or(2)
        .max(1);

    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| format!("Decoder init error: {e}"))?;

    let mut raw_stereo: Vec<f32> = Vec::new();
    let mut sbuf: Option<SampleBuffer<f32>> = None;

    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(SymphoniaError::IoError(ref e))
                if e.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break;
            }
            Err(SymphoniaError::ResetRequired) => {
                decoder.reset();
                continue;
            }
            Err(_) => break,
        };
        if packet.track_id() != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(d) => d,
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(_) => break,
        };
        let spec = *decoded.spec();
        let frames = decoded.frames();
        if frames == 0 {
            continue;
        }
        let sb = sbuf.get_or_insert_with(|| SampleBuffer::<f32>::new(decoded.capacity() as u64, spec));
        sb.copy_interleaved_ref(decoded);
        let samples = sb.samples();
        let actual_ch = spec.channels.count().max(1);
        for frame in samples.chunks_exact(actual_ch) {
            let l = frame[0];
            let r = if actual_ch > 1 { frame[1] } else { l };
            raw_stereo.push(l);
            raw_stereo.push(r);
        }
    }

    let _ = ch;
    let target_sr = 48000u32;
    let stereo_48k = if sr == target_sr {
        raw_stereo
    } else {
        resample_stereo_linear(&raw_stereo, sr, target_sr)
    };
    let total_frames = stereo_48k.len() / 2;
    let duration = total_frames as f64 / target_sr as f64;
    let peaks = compute_peaks(&stereo_48k);

    Ok(DecodedAudio {
        sample_rate: target_sr,
        channels: 2,
        samples_stereo_48k: Arc::new(stereo_48k),
        duration,
        peaks: Arc::new(peaks),
    })
}

fn resample_stereo_linear(input: &[f32], src_sr: u32, dst_sr: u32) -> Vec<f32> {
    let in_frames = input.len() / 2;
    if in_frames == 0 || src_sr == 0 {
        return Vec::new();
    }
    let ratio = src_sr as f64 / dst_sr as f64;
    let out_frames = ((in_frames as f64) * (dst_sr as f64 / src_sr as f64)).round() as usize;
    let mut out = Vec::with_capacity(out_frames * 2);
    for i in 0..out_frames {
        let pos = i as f64 * ratio;
        let idx0 = (pos.floor() as usize).min(in_frames - 1);
        let idx1 = (idx0 + 1).min(in_frames - 1);
        let frac = (pos - idx0 as f64) as f32;
        let l = input[idx0 * 2] * (1.0 - frac) + input[idx1 * 2] * frac;
        let r = input[idx0 * 2 + 1] * (1.0 - frac) + input[idx1 * 2 + 1] * frac;
        out.push(l);
        out.push(r);
    }
    out
}

pub fn compute_peaks(stereo: &[f32]) -> Vec<f32> {
    let frames = stereo.len() / 2;
    let n = 400usize;
    if frames == 0 {
        return vec![0.0; n];
    }
    let step = (frames / n).max(1);
    let stride = (step >> 6).max(1);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let start = i * step;
        let end = ((i + 1) * step).min(frames);
        let mut m = 0.0_f32;
        let mut j = start;
        while j < end {
            m = m.max(stereo[j * 2].abs());
            j += stride;
        }
        out.push(m);
    }
    out
}

pub fn load_video_asset(path: &Path) -> Result<VideoAsset, String> {
    let (mut width, mut height, mut duration) = (1920u32, 1080u32, 5.0_f64);
    if let Some(ffprobe) = find_ffprobe() {
        if let Ok(out) = Command::new(ffprobe)
            .args([
                "-v",
                "error",
                "-select_streams",
                "v:0",
                "-show_entries",
                "stream=width,height:format=duration",
                "-of",
                "default=noprint_wrappers=1:nokey=1",
            ])
            .arg(path)
            .output()
        {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                let vals: Vec<&str> = text.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
                if vals.len() >= 2 {
                    if let Ok(w) = vals[0].parse::<u32>() {
                        width = w;
                    }
                    if let Ok(h) = vals[1].parse::<u32>() {
                        height = h;
                    }
                }
                if let Some(last) = vals.last() {
                    if let Ok(d) = last.parse::<f64>() {
                        if d > 0.0 {
                            duration = d;
                        }
                    }
                }
            }
        }
    }
    Ok(VideoAsset {
        path: path.to_path_buf(),
        width,
        height,
        duration,
        frame_cache: Arc::new(Mutex::new(HashMap::new())),
    })
}

/// Fetch a video frame at `time_sec` (quantized to 30fps bucket) using ffmpeg + cache.
pub fn video_frame_at(vid: &VideoAsset, time_sec: f64) -> Option<DecodedImage> {
    let bucket = ((time_sec.max(0.0) * 30.0).round() as i64).max(0);
    {
        let cache = vid.frame_cache.lock().ok()?;
        if let Some(img) = cache.get(&bucket) {
            return Some(img.clone());
        }
    }
    let ffmpeg = find_ffmpeg()?;
    let t_clamped = time_sec.clamp(0.0, (vid.duration - 0.01).max(0.0));
    let out = Command::new(ffmpeg)
        .args([
            "-ss",
            &format!("{:.3}", t_clamped),
            "-i",
        ])
        .arg(&vid.path)
        .args([
            "-frames:v",
            "1",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-",
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let expected = (vid.width as usize) * (vid.height as usize) * 4;
    if out.stdout.len() < expected {
        return None;
    }
    let img = DecodedImage::from_rgba(vid.width, vid.height, out.stdout[..expected].to_vec());
    if let Ok(mut cache) = vid.frame_cache.lock() {
        if cache.len() > 90 {
            cache.clear();
        }
        cache.insert(bucket, img.clone());
    }
    Some(img)
}

pub fn is_image_ext(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .as_deref(),
        Some("png" | "jpg" | "jpeg" | "webp" | "avif" | "gif" | "bmp" | "tiff" | "tif" | "heic")
    )
}

pub fn is_video_ext(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .as_deref(),
        Some("mp4" | "mov" | "mkv" | "webm" | "m4v" | "avi")
    )
}

pub fn is_audio_ext(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .as_deref(),
        Some("wav" | "mp3" | "aac" | "m4a" | "flac" | "ogg" | "opus")
    )
}
