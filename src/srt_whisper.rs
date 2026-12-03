use std::collections::BTreeMap;
use std::io::Read;

use serde::{Deserialize, Serialize};

use crate::audio::write_wav_bytes;
use crate::media::DecodedAudio;
use crate::model::{
    brand, Clip, ClipKind, Easing, FitMode, FxParams, Project, TextAlign, TextInAnim, TextOutAnim,
    TextProps, TextStyle, Transform2D,
};
use crate::text::cap_tok;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptionChunk {
    pub text: String,
    pub start: f64,
    pub dur: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WhisperWord {
    pub word: String,
    pub start: f64,
    pub end: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LocalStatusResp {
    pub status: String,
    #[serde(default)]
    pub has_ffmpeg: bool,
}

#[derive(Debug, Clone, Deserialize)]
struct LocalTranscribeResp {
    status: String,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    chunks: Vec<CaptionChunk>,
    #[serde(default)]
    script: String,
}

#[derive(Debug, Clone, Deserialize)]
struct OpenAiTranscribeResp {
    #[serde(default)]
    words: Vec<WhisperWord>,
    #[serde(default)]
    text: String,
}

pub fn parse_srt_time(s: &str) -> f64 {
    let clean = s.trim();
    // Match HH:MM:SS,mmm or HH:MM:SS.mmm
    let parts: Vec<&str> = clean.split(':').collect();
    if parts.len() != 3 {
        return 0.0;
    }
    let hrs: f64 = parts[0].trim().parse().unwrap_or(0.0);
    let mins: f64 = parts[1].trim().parse().unwrap_or(0.0);
    let sec_parts: Vec<&str> = parts[2].trim().split([',', '.']).collect();
    let secs: f64 = sec_parts.first().and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let ms_str = sec_parts.get(1).copied().unwrap_or("0");
    let mut padded = ms_str.to_string();
    while padded.len() < 3 {
        padded.push('0');
    }
    let ms: f64 = padded[..3].parse().unwrap_or(0.0);
    hrs * 3600.0 + mins * 60.0 + secs + ms / 1000.0
}

pub fn is_srt_format(text: &str) -> bool {
    text.lines().any(|line| {
        if let Some((a, b)) = line.split_once("-->") {
            a.contains(':') && b.contains(':')
        } else {
            false
        }
    })
}

pub fn parse_srt(srt_content: &str) -> Vec<CaptionChunk> {
    let norm = srt_content.replace("\r\n", "\n").replace('\r', "\n");
    let mut entries = Vec::new();
    for block in norm.trim().split("\n\n") {
        let lines: Vec<&str> = block.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
        if lines.is_empty() {
            continue;
        }
        let Some(time_idx) = lines.iter().position(|l| l.contains("-->")) else {
            continue;
        };
        let Some((t0_s, t1_s)) = lines[time_idx].split_once("-->") else {
            continue;
        };
        let start_t = parse_srt_time(t0_s);
        let end_t = parse_srt_time(t1_s.split_whitespace().next().unwrap_or(""));
        let dur = (end_t - start_t).max(0.3);
        let joined = lines[time_idx + 1..].join(" ");
        let cleaned = strip_html_tags(&joined).trim().to_string();
        if !cleaned.is_empty() {
            entries.push(CaptionChunk {
                start: (start_t * 100.0).round() / 100.0,
                dur: (dur * 100.0).round() / 100.0,
                text: cleaned,
            });
        }
    }
    entries
}

fn strip_html_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.chars() {
        if ch == '<' {
            in_tag = true;
        } else if ch == '>' {
            in_tag = false;
        } else if !in_tag {
            out.push(ch);
        }
    }
    out
}

pub fn highlight_caption_text(text: &str) -> String {
    if text.contains('*') {
        return text.to_string();
    }
    let keywords = [
        "Nvidia", "NVIDIA", "Jensen", "Huang", "Jones", "Harvey", "CEO", "AI", "Blackwell",
        "GPUs", "GPU", "Denny's", "San Jose", "stepping down", "resigned", "bombshell",
        "monopoly", "investigation", "antitrust", "chips", "stocks", "market",
    ];
    for kw in keywords {
        if let Some(pos) = find_word_ci(text, kw) {
            let mut out = String::with_capacity(text.len() + 2);
            out.push_str(&text[..pos]);
            out.push('*');
            out.push_str(&text[pos..pos + kw.len()]);
            out.push('*');
            out.push_str(&text[pos + kw.len()..]);
            return out;
        }
    }
    // Highlight dollar amounts or percentages / numbers
    for (idx, word) in text.split_whitespace().enumerate() {
        let stripped = word.trim_matches(|c: char| !c.is_alphanumeric() && c != '$' && c != '%');
        if stripped.chars().any(|c| c.is_ascii_digit())
            && (stripped.starts_with('$') || stripped.ends_with('%') || stripped.len() >= 2)
        {
            let tokens: Vec<String> = text
                .split_whitespace()
                .enumerate()
                .map(|(i, w)| if i == idx { format!("*{w}*") } else { w.to_string() })
                .collect();
            return tokens.join(" ");
        }
    }
    text.to_string()
}

fn find_word_ci(haystack: &str, needle: &str) -> Option<usize> {
    let hl = haystack.to_lowercase();
    let nl = needle.to_lowercase();
    let mut search_from = 0;
    while let Some(rel) = hl[search_from..].find(&nl) {
        let idx = search_from + rel;
        let before_ok = idx == 0 || !haystack[..idx].chars().last().unwrap().is_alphanumeric();
        let after_idx = idx + needle.len();
        let after_ok = after_idx >= haystack.len()
            || !haystack[after_idx..].chars().next().unwrap().is_alphanumeric();
        if before_ok && after_ok {
            return Some(idx);
        }
        search_from = idx + 1;
    }
    None
}

pub fn chunk_words_client(words: &[WhisperWord]) -> Vec<CaptionChunk> {
    let mut chunks = Vec::new();
    let mut cur: Vec<&WhisperWord> = Vec::new();
    let max_words = 3usize;
    let min_pause = 0.32;

    for w in words {
        let word = w.word.trim();
        if word.is_empty() {
            continue;
        }
        let pause_before = cur
            .last()
            .map(|prev| w.start - prev.end >= min_pause)
            .unwrap_or(false);
        if !cur.is_empty() && (cur.len() >= max_words || pause_before) {
            let c_text: Vec<&str> = cur.iter().map(|i| i.word.trim()).collect();
            let c_start = cur.first().unwrap().start;
            let c_end = cur.last().unwrap().end;
            chunks.push(CaptionChunk {
                text: c_text.join(" "),
                start: (c_start * 100.0).round() / 100.0,
                dur: ((c_end - c_start).max(0.4) * 100.0).round() / 100.0,
            });
            cur.clear();
        }
        cur.push(w);
        if word.ends_with(['.', ',', '?', '!', ':', ';']) {
            let c_text: Vec<&str> = cur.iter().map(|i| i.word.trim()).collect();
            let c_start = cur.first().unwrap().start;
            let c_end = cur.last().unwrap().end;
            chunks.push(CaptionChunk {
                text: c_text.join(" "),
                start: (c_start * 100.0).round() / 100.0,
                dur: ((c_end - c_start).max(0.4) * 100.0).round() / 100.0,
            });
            cur.clear();
        }
    }
    if !cur.is_empty() {
        let c_text: Vec<&str> = cur.iter().map(|i| i.word.trim()).collect();
        let c_start = cur.first().unwrap().start;
        let c_end = cur.last().unwrap().end;
        chunks.push(CaptionChunk {
            text: c_text.join(" "),
            start: (c_start * 100.0).round() / 100.0,
            dur: ((c_end - c_start).max(0.4) * 100.0).round() / 100.0,
        });
    }

    for j in 0..chunks.len() {
        chunks[j].text = highlight_caption_text(&chunks[j].text);
        if j + 1 < chunks.len() {
            let next_start = chunks[j + 1].start;
            if next_start > chunks[j].start {
                let max_allowed = next_start - chunks[j].start;
                let d = max_allowed.min(chunks[j].dur.max(max_allowed * 0.9));
                chunks[j].dur = (d * 100.0).round() / 100.0;
            }
        } else {
            chunks[j].dur = (chunks[j].dur.max(1.2) * 100.0).round() / 100.0;
        }
    }

    // Anti-loop & hallucination filter
    let hallucinations = [
        "you",
        "thank you",
        "thank you for watching",
        "thanks for watching",
        "subscribe",
        "please subscribe",
        "subtitles by",
        "bye",
    ];
    let norm = |s: &str| -> String {
        s.replace(['*', '.', ',', '!', '?', ':', ';', '"', '\'', '(', ')'], "")
            .trim()
            .to_lowercase()
    };
    let mut filtered: Vec<CaptionChunk> = Vec::new();
    for ch in chunks {
        let n = norm(&ch.text);
        if let Some(prev) = filtered.last() {
            if norm(&prev.text) == n {
                continue;
            }
        }
        if filtered.len() >= 3 {
            let p1 = norm(&filtered[filtered.len() - 1].text);
            let p2 = norm(&filtered[filtered.len() - 2].text);
            let p3 = norm(&filtered[filtered.len() - 3].text);
            if n == p2 && p1 == p3 {
                continue;
            }
        }
        filtered.push(ch);
    }
    while let Some(last) = filtered.last() {
        if hallucinations.contains(&norm(&last.text).as_str()) {
            filtered.pop();
        } else {
            break;
        }
    }
    filtered
}

pub fn apply_chunks_to_timeline(
    prj: &mut Project,
    chunks: &[CaptionChunk],
    highlight: bool,
    upper: bool,
    replace_track1: bool,
    size: f64,
) -> (usize, String) {
    if chunks.is_empty() {
        return (0, String::new());
    }
    if replace_track1 {
        prj.clips.retain(|c| c.track != 1);
    }
    let mut added_ids = Vec::new();
    let mut script_lines = Vec::new();

    for (i, item) in chunks.iter().enumerate() {
        let text = if highlight {
            highlight_caption_text(&item.text)
        } else {
            item.text.clone()
        };
        script_lines.push(text.clone());
        let wc = cap_tok(&text).len().max(1);
        let step = ((item.dur - 0.4) / wc as f64).clamp(0.12, 0.28);
        let id = prj.add_clip_exact(Clip {
            id: 0,
            kind: ClipKind::Text,
            name: format!("Caption {} ({}w)", i + 1, wc),
            track: 1,
            start: item.start,
            dur: item.dur,
            trim: 0.0,
            src_dur: item.dur,
            tf: Transform2D {
                x: 0.0,
                y: 8.0,
                s: 1.0,
                r: 0.0,
                o: 1.0,
            },
            kf: BTreeMap::new(),
            ease: Easing::Smooth,
            fx: FxParams::default(),
            btc: None,
            anim: None,
            txt: Some(TextProps {
                text,
                style: TextStyle::Caption,
                size,
                color: brand::PAPER.into(),
                hl: brand::LIME.into(),
                align: TextAlign::Center,
                in_anim: TextInAnim::Build,
                out_anim: TextOutAnim::Fade,
                step,
                delay: 0.05,
                upper,
            }),
            asset_id: None,
            media_path: None,
            fit: FitMode::Cover,
            dim: 0.0,
            vol: 1.0,
            mute: false,
            fade_in: 0.0,
            fade_out: 0.0,
        });
        added_ids.push(id);
    }

    if !added_ids.is_empty() {
        prj.sel = Some(added_ids[0]);
        prj.sels = added_ids;
    }

    (chunks.len(), script_lines.join("\n"))
}

pub fn check_local_whisper_status() -> bool {
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_millis(800))
        .build();
    if let Ok(resp) = agent.get("http://127.0.0.1:8765/status").call() {
        if let Ok(st) = resp.into_json::<LocalStatusResp>() {
            return st.status == "ready";
        }
    }
    false
}

/// Find `whisper_server.py` in cwd, `.app/Contents/Resources`, ancestor dirs of the executable, or build dir.
fn find_whisper_server_script() -> Option<std::path::PathBuf> {
    let mut dirs: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        dirs.push(cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(macos_dir) = exe.parent() {
            dirs.push(macos_dir.join("../Resources"));
        }
        let mut cur = exe.parent();
        for _ in 0..6 {
            if let Some(d) = cur {
                dirs.push(d.to_path_buf());
                cur = d.parent();
            }
        }
    }
    dirs.push(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")));

    for dir in dirs {
        let p = dir.join("whisper_server.py");
        if p.exists() {
            return Some(p);
        }
    }
    None
}

/// Ensure the local Whisper HTTP server on `127.0.0.1:8765` is running, launching it if needed.
pub fn ensure_local_whisper_running() -> Result<(), String> {
    if check_local_whisper_status() {
        return Ok(());
    }
    let script = find_whisper_server_script().ok_or_else(|| {
        "Local Whisper server (:8765) is offline and whisper_server.py was not found. Start it with Start_Whisper_Server.command or switch Engine to OpenAI API.".to_string()
    })?;
    let base_dir = script
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| std::path::PathBuf::from("."));

    let venv_py = base_dir.join("whisper_env/bin/python3");
    let py = if venv_py.exists() {
        venv_py
    } else {
        std::path::PathBuf::from("python3")
    };

    let mut cmd = std::process::Command::new(&py);
    cmd.arg(&script).current_dir(&base_dir);

    // Ensure whisper_server.py & openai-whisper can find ffmpeg (including bundled Contents/Resources/ffmpeg).
    let mut path_parts: Vec<String> = Vec::new();
    if let Some(ff) = crate::media::find_ffmpeg() {
        if let Some(ff_dir) = ff.parent() {
            path_parts.push(ff_dir.to_string_lossy().to_string());
        }
    }
    if let Ok(cur_path) = std::env::var("PATH") {
        path_parts.push(cur_path);
    }
    cmd.env("PATH", path_parts.join(":"));
    cmd.env("PYTHONUNBUFFERED", "1");

    if let Ok(log_file) = std::fs::File::create("/tmp/tech_unwind_whisper.log") {
        if let Ok(err_file) = log_file.try_clone() {
            cmd.stdout(std::process::Stdio::from(log_file));
            cmd.stderr(std::process::Stdio::from(err_file));
        }
    } else {
        cmd.stdout(std::process::Stdio::null());
        cmd.stderr(std::process::Stdio::null());
    }

    cmd.spawn().map_err(|e| {
        format!(
            "Failed to launch Local Whisper server ({}): {e}",
            py.display()
        )
    })?;

    for _ in 0..120 {
        std::thread::sleep(std::time::Duration::from_millis(250));
        if check_local_whisper_status() {
            return Ok(());
        }
    }
    Err("Started whisper_server.py, but port :8765 did not become ready in 30s. Check /tmp/tech_unwind_whisper.log.".into())
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

pub fn transcribe_local_whisper(
    audio: &DecodedAudio,
    model: &str,
    prompt: &str,
) -> Result<(Vec<CaptionChunk>, String), String> {
    let wav_bytes = write_wav_bytes(&audio.samples_stereo_48k)?;
    let url = format!(
        "http://127.0.0.1:8765/transcribe?model={}&prompt={}",
        url_encode(model),
        url_encode(prompt)
    );
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(300))
        .build();
    let resp = agent
        .post(&url)
        .set("Content-Type", "audio/wav")
        .send_bytes(&wav_bytes)
        .map_err(|e| format!("Local Whisper server offline or error: {e}"))?;

    let parsed: LocalTranscribeResp = resp
        .into_json()
        .map_err(|e| format!("Invalid Whisper JSON response: {e}"))?;
    if parsed.status != "ok" {
        return Err(parsed
            .message
            .unwrap_or_else(|| "Transcription failed".into()));
    }
    Ok((parsed.chunks, parsed.script))
}

pub fn transcribe_openai_whisper(
    audio: &DecodedAudio,
    api_key: &str,
    prompt: &str,
) -> Result<(Vec<CaptionChunk>, String), String> {
    if api_key.trim().is_empty() {
        return Err("Please enter your OpenAI API key.".into());
    }
    let wav_bytes = write_wav_bytes(&audio.samples_stereo_48k)?;
    let boundary = "----TechUnwindWhisperBoundary987654";
    let mut body = Vec::new();
    let mut append_field = |name: &str, val: &str| {
        body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
        body.extend_from_slice(
            format!("Content-Disposition: form-data; name=\"{name}\"\r\n\r\n{val}\r\n").as_bytes(),
        );
    };
    append_field("model", "whisper-1");
    append_field("response_format", "verbose_json");
    append_field("timestamp_granularities[]", "word");
    if !prompt.trim().is_empty() {
        append_field("prompt", prompt);
    }
    body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    body.extend_from_slice(
        b"Content-Disposition: form-data; name=\"file\"; filename=\"voiceover.wav\"\r\nContent-Type: audio/wav\r\n\r\n",
    );
    body.extend_from_slice(&wav_bytes);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());

    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(180))
        .build();
    let resp = agent
        .post("https://api.openai.com/v1/audio/transcriptions")
        .set("Authorization", &format!("Bearer {}", api_key.trim()))
        .set(
            "Content-Type",
            &format!("multipart/form-data; boundary={boundary}"),
        )
        .send_bytes(&body)
        .map_err(|e| match e {
            ureq::Error::Status(code, r) => {
                let mut msg = String::new();
                let _ = r.into_reader().read_to_string(&mut msg);
                format!("OpenAI API error ({code}): {msg}")
            }
            other => format!("OpenAI network error: {other}"),
        })?;

    let parsed: OpenAiTranscribeResp = resp
        .into_json()
        .map_err(|e| format!("Invalid OpenAI response: {e}"))?;
    let chunks = if !parsed.words.is_empty() {
        chunk_words_client(&parsed.words)
    } else {
        vec![CaptionChunk {
            text: highlight_caption_text(&parsed.text),
            start: 0.0,
            dur: audio.duration.max(1.5),
        }]
    };
    let script = chunks
        .iter()
        .map(|c| c.text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    Ok((chunks, script))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_srt() {
        let srt = "1\n00:00:00,000 --> 00:00:01,500\nNvidia's board announced\n\n2\n00:00:01,500 --> 00:00:03,250\nJensen Huang is stepping down\n";
        assert!(is_srt_format(srt));
        let cues = parse_srt(srt);
        assert_eq!(cues.len(), 2);
        assert!((cues[0].start - 0.0).abs() < 1e-6);
        assert!((cues[0].dur - 1.5).abs() < 1e-6);
        assert!((cues[1].start - 1.5).abs() < 1e-6);
        assert!((cues[1].dur - 1.75).abs() < 1e-6);
    }
}
