use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::media::{
    is_image_ext, is_video_ext, load_audio_file, load_image_file, load_video_asset,
    resolve_resource_path, AssetStore,
};
use crate::model::{
    add_keyframe, brand, CanvasBg, Clip, ClipKind, Easing, FitMode, FxParams, Project, TextAlign,
    TextInAnim, TextOutAnim, TextProps, TextStyle, Transform2D,
};
use crate::templates::new_template_params;
use crate::text::cap_tok;

pub const DEFAULT_NVIDIA_SCRIPT: &str = r#"NVIDIA'S *BOARD*
ANNOUNCED *THURSDAY*
CEO *JENSEN HUANG*
IS *STEPPING DOWN*
THE MAN BEHIND
THE AI BOOM, *GONE*
HE *LAUNCHED NVIDIA*
OVER COFFEE AT
A *DENNY'S* IN SAN JOSE
*GRAPHICS CHIPS*
THEN *AI*
MOST *IMPORTANT*
*CHIP COMPANY* ON EARTH
SO *WHAT HAPPENED?*
NEWS REPORTS *ALLEGED*
AN AFFAIR WITH
A CUSTOMER *CONTACT*
US *INTELLIGENCE*
ALLEGED *CHINA RECRUITED*
TO *SPY ON HIM*
THEN A *SECOND REPORT*
AN AFFAIR WITH
AN *NVIDIA EXECUTIVE*
AND THE *STOCK*
*DROPPED SHARPLY*
*HARVEY JONES*
STEPS IN AS
*INTERIM CEO*
THE *AI BOOM*
LOST ITS *CHAMPION*
*TELL US BELOW*
*FOLLOW TECH UNWIND*"#;

pub fn split_script_into_chunks(text: &str, mode: &str) -> Vec<String> {
    let raw_lines: Vec<String> = text
        .lines()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if raw_lines.is_empty() {
        return Vec::new();
    }
    if mode == "line" {
        return raw_lines;
    }
    let max_words = if mode == "3-5" { 5 } else { 3 };
    let mut chunks = Vec::new();
    for line in raw_lines {
        if line.starts_with('#') {
            chunks.push(line);
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.is_empty() {
            continue;
        }
        let mut i = 0;
        while i < words.len() {
            let rem = words.len() - i;
            let take = if rem <= max_words {
                rem
            } else if rem == 4 && max_words == 3 {
                2
            } else if rem == 5 && max_words == 3 {
                3
            } else {
                max_words
            };
            chunks.push(words[i..i + take].join(" "));
            i += take;
        }
    }
    chunks
}

pub struct StoryBuilderOpts {
    pub script: String,
    pub chunk_mode: String, // "1-3", "3-5", "line"
    pub dur_mode: String,   // "40", "60", "30", "45", "auto", "2", "3", "4", "5", "custom"
    pub custom_dur: f64,
    pub upper: bool,
    pub size: f64,
    pub ken_burns: bool,
    pub dim_pct: f64,
    pub add_bug: bool,
    pub media_paths: Vec<PathBuf>,
}

impl Default for StoryBuilderOpts {
    fn default() -> Self {
        Self {
            script: DEFAULT_NVIDIA_SCRIPT.into(),
            chunk_mode: "1-3".into(),
            dur_mode: "40".into(),
            custom_dur: 60.0,
            upper: true,
            size: 4.6,
            ken_burns: true,
            dim_pct: 24.0,
            add_bug: true,
            media_paths: Vec::new(),
        }
    }
}

pub fn build_story_on_timeline(
    prj: &mut Project,
    assets: &mut AssetStore,
    ph: f64,
    opts: &StoryBuilderOpts,
) -> Result<(String, Option<u64>), String> {
    let chunks = split_script_into_chunks(&opts.script, &opts.chunk_mode);
    if chunks.is_empty() && opts.media_paths.is_empty() {
        return Err("Add your photos/clips or type a script first.".into());
    }

    enum LoadedMedia {
        Image { asset_id: u64, name: String, path: String },
        Video { asset_id: u64, name: String, path: String, dur: f64 },
    }

    let mut media = Vec::new();
    for p in &opts.media_paths {
        let name = p
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("media")
            .to_string();
        if is_image_ext(p) {
            if let Ok(img) = load_image_file(p) {
                let aid = assets.insert_image(Some(p), img);
                media.push(LoadedMedia::Image {
                    asset_id: aid,
                    name,
                    path: p.display().to_string(),
                });
            }
        } else if is_video_ext(p) {
            if let Ok(vid) = load_video_asset(p) {
                let dur = vid.duration;
                let aid = assets.insert_video(p, vid);
                media.push(LoadedMedia::Video {
                    asset_id: aid,
                    name,
                    path: p.display().to_string(),
                    dur,
                });
            }
        }
    }

    let m = media.len();
    let c_len = chunks.len();
    let target_total = match opts.dur_mode.as_str() {
        "60" => 60.0,
        "30" => 30.0,
        "45" => 45.0,
        "40" => 40.0,
        "custom" => opts.custom_dur.max(5.0),
        "auto" => ((m.max(c_len).max(1) as f64) * 3.0).clamp(15.0, 60.0),
        other => {
            if let Ok(per_photo) = other.parse::<f64>() {
                if per_photo > 0.0 {
                    (m.max(c_len).max(1) as f64) * per_photo
                } else {
                    60.0
                }
            } else {
                60.0
            }
        }
    };

    let dim = (opts.dim_pct / 100.0).clamp(0.0, 0.9);
    let s0 = ph;
    let mut first_id = None;
    let mut card_count = 0usize;

    if m > 0 {
        let m_slot = target_total / m as f64;
        for (k, it) in media.into_iter().enumerate() {
            let m_start = s0 + k as f64 * m_slot;
            let m_dur = if k + 1 == m {
                s0 + target_total - m_start
            } else {
                m_slot
            };
            match it {
                LoadedMedia::Image { asset_id, name, path } => {
                    let mut clip = Clip {
                        id: 0,
                        kind: ClipKind::Image,
                        name,
                        track: 2,
                        start: m_start,
                        dur: m_dur,
                        trim: 0.0,
                        src_dur: m_dur,
                        tf: Transform2D::default(),
                        kf: BTreeMap::new(),
                        ease: Easing::Smooth,
                        fx: FxParams::default(),
                        btc: None,
                        anim: None,
                        txt: None,
                        asset_id: Some(asset_id),
                        media_path: Some(path),
                        fit: FitMode::Cover,
                        dim,
                        vol: 1.0,
                        mute: false,
                        fade_in: 0.0,
                        fade_out: 0.0,
                    };
                    if opts.ken_burns {
                        let ev2 = k % 2 == 0;
                        add_keyframe(&mut clip, "s", 0.0, if ev2 { 1.0 } else { 1.12 }, None);
                        add_keyframe(&mut clip, "s", m_dur, if ev2 { 1.11 } else { 1.02 }, None);
                        add_keyframe(&mut clip, "x", 0.0, if ev2 { 0.0 } else { 1.5 }, None);
                        add_keyframe(&mut clip, "x", m_dur, if ev2 { -1.5 } else { 0.0 }, None);
                    }
                    let cid = prj.add_clip(clip);
                    if first_id.is_none() {
                        first_id = Some(cid);
                    }
                }
                LoadedMedia::Video { asset_id, name, path, dur } => {
                    let cid = prj.add_clip(Clip {
                        id: 0,
                        kind: ClipKind::Video,
                        name,
                        track: 2,
                        start: m_start,
                        dur: m_dur,
                        trim: 0.0,
                        src_dur: dur,
                        tf: Transform2D::default(),
                        kf: BTreeMap::new(),
                        ease: Easing::Smooth,
                        fx: FxParams::default(),
                        btc: None,
                        anim: None,
                        txt: None,
                        asset_id: Some(asset_id),
                        media_path: Some(path),
                        fit: FitMode::Cover,
                        dim,
                        vol: 1.0,
                        mute: true,
                        fade_in: 0.0,
                        fade_out: 0.0,
                    });
                    if first_id.is_none() {
                        first_id = Some(cid);
                    }
                }
            }
        }
    } else {
        card_count = c_len.max(1);
        let c_slot = target_total / card_count as f64;
        for k in 0..card_count {
            let c_start = s0 + k as f64 * c_slot;
            let c_dur = if k + 1 == card_count {
                s0 + target_total - c_start
            } else {
                c_slot
            };
            let mut p = new_template_params("card");
            p.col.insert("bg".into(), brand::INK.into());
            let cid = prj.add_clip(Clip {
                id: 0,
                kind: ClipKind::Anim,
                name: format!("Dark card {}", k + 1),
                track: 2,
                start: c_start,
                dur: c_dur,
                trim: 0.0,
                src_dur: c_dur,
                tf: Transform2D::default(),
                kf: BTreeMap::new(),
                ease: Easing::Smooth,
                fx: FxParams::default(),
                btc: None,
                anim: Some(p),
                txt: None,
                asset_id: None,
                media_path: None,
                fit: FitMode::Cover,
                dim: 0.0,
                vol: 1.0,
                mute: false,
                fade_in: 0.0,
                fade_out: 0.0,
            });
            if first_id.is_none() {
                first_id = Some(cid);
            }
        }
    }

    if c_len > 0 {
        let align_to_media = m > 0 && c_len <= m;
        let m_slot = if m > 0 { target_total / m as f64 } else { target_total };
        let cap_slot = target_total / c_len as f64;
        for (j, raw) in chunks.iter().enumerate() {
            let (c_start, c_dur) = if align_to_media {
                let p_idx = j * m / c_len;
                let next_p = (j + 1) * m / c_len;
                let max_span = if next_p > p_idx {
                    (next_p - p_idx) as f64 * m_slot
                } else {
                    m_slot
                };
                (
                    s0 + p_idx as f64 * m_slot,
                    max_span.min((max_span * 0.85).clamp(1.5, 3.8)),
                )
            } else {
                (
                    s0 + j as f64 * cap_slot,
                    if cap_slot <= 3.5 {
                        cap_slot
                    } else {
                        (cap_slot * 0.75).clamp(1.5, 3.5)
                    },
                )
            };
            let text = raw.strip_prefix('#').map(|s| s.trim()).unwrap_or(raw).to_string();
            if !text.is_empty() {
                let wc = cap_tok(&text).len().max(1);
                let step = ((c_dur - 0.4) / wc as f64).clamp(0.12, 0.28);
                prj.add_clip(Clip {
                    id: 0,
                    kind: ClipKind::Text,
                    name: format!("Caption {} ({}w)", j + 1, wc),
                    track: 1,
                    start: c_start,
                    dur: c_dur,
                    trim: 0.0,
                    src_dur: c_dur,
                    tf: Transform2D { x: 0.0, y: 8.0, s: 1.0, r: 0.0, o: 1.0 },
                    kf: BTreeMap::new(),
                    ease: Easing::Smooth,
                    fx: FxParams::default(),
                    btc: None,
                    anim: None,
                    txt: Some(TextProps {
                        text,
                        style: TextStyle::Caption,
                        size: opts.size,
                        color: brand::PAPER.into(),
                        hl: brand::LIME.into(),
                        align: TextAlign::Center,
                        in_anim: TextInAnim::Build,
                        out_anim: TextOutAnim::Fade,
                        step,
                        delay: 0.1,
                        upper: opts.upper,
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
            }
        }
    }

    if opts.add_bug {
        prj.add_clip(Clip {
            id: 0,
            kind: ClipKind::Anim,
            name: "Logo tag".into(),
            track: 0,
            start: s0,
            dur: target_total,
            trim: 0.0,
            src_dur: target_total,
            tf: Transform2D::default(),
            kf: BTreeMap::new(),
            ease: Easing::Smooth,
            fx: FxParams::default(),
            btc: None,
            anim: Some(new_template_params("logobug")),
            txt: None,
            asset_id: None,
            media_path: None,
            fit: FitMode::Cover,
            dim: 0.0,
            vol: 1.0,
            mute: false,
            fade_in: 0.0,
            fade_out: 0.0,
        });
    }

    if let Some(fid) = first_id {
        prj.select(Some(fid));
    }

    let desc_dur = if (59.5..=60.5).contains(&target_total) {
        "1 min".to_string()
    } else {
        format!("{:.0}s", target_total)
    };
    let msg = format!(
        "Built {} & {} captions ({desc_dur} total).",
        if m > 0 {
            format!("{m} media scenes")
        } else {
            format!("{card_count} card scenes")
        },
        c_len
    );
    Ok((msg, first_id))
}

pub fn add_discover_sequence(prj: &mut Project, ph: f64) -> Option<u64> {
    let mut s = ph;
    let mut first = None;
    let items: &[(&str, &str, Option<&str>, f64)] = &[
        ("kinword", "Kinetic words (cycle)", Some("Discover"), 1.8),
        ("kinchips", "Word chips (picker)", Some("Discover\nUnderstand\nShare"), 4.2),
        ("kinfall", "Falling letters", Some("Unwind"), 3.2),
        ("pixpost", "Pixel reveal to post", Some("techunwind"), 6.4),
        ("kinword", "Kinetic words (cycle)", Some("Explore\nLearn\nUnwind"), 3.6),
    ];
    for &(tpl, name, payload, dur) in items {
        let mut p = new_template_params(tpl);
        if let Some(val) = payload {
            match tpl {
                "kinword" | "kinchips" => p.data = val.into(),
                "kinfall" => p.head = val.into(),
                "pixpost" => p.sub = val.into(),
                _ => {}
            }
        }
        let cid = prj.add_clip(Clip {
            id: 0,
            kind: ClipKind::Anim,
            name: name.into(),
            track: 2,
            start: s,
            dur,
            trim: 0.0,
            src_dur: dur,
            tf: Transform2D::default(),
            kf: BTreeMap::new(),
            ease: Easing::Smooth,
            fx: FxParams::default(),
            btc: None,
            anim: Some(p),
            txt: None,
            asset_id: None,
            media_path: None,
            fit: FitMode::Cover,
            dim: 0.0,
            vol: 1.0,
            mute: false,
            fade_in: 0.0,
            fade_out: 0.0,
        });
        if first.is_none() {
            first = Some(cid);
        }
        s = prj.by_id(cid).map(|c| c.start + c.dur).unwrap_or(s + dur);
    }
    if let Some(fid) = first {
        prj.select(Some(fid));
    }
    first
}

pub fn load_nvidia_project_40(prj: &mut Project, assets: &mut AssetStore) -> String {
    prj.w = 1080;
    prj.h = 1920;
    prj.fps = 30;
    prj.bg = CanvasBg::Deep;
    prj.clips.clear();
    prj.nid = 1;
    prj.sel = None;
    prj.sels.clear();

    // 1. Voiceover Audio on Track 3
    if let Some(aud_path) = resolve_resource_path("Audio/Nvidia_CEO_Stepdown_40s.wav") {
        if let Ok(aud) = load_audio_file(&aud_path) {
            let aid = assets.insert_audio(Some(&aud_path), aud);
            prj.add_clip(Clip {
                id: 0,
                kind: ClipKind::Audio,
                name: "Voiceover (40s)".into(),
                track: 3,
                start: 0.0,
                dur: 40.0,
                trim: 0.0,
                src_dur: 40.0,
                tf: Transform2D::default(),
                kf: BTreeMap::new(),
                ease: Easing::Smooth,
                fx: FxParams::default(),
                btc: None,
                anim: None,
                txt: None,
                asset_id: Some(aid),
                media_path: Some(aud_path.display().to_string()),
                fit: FitMode::Cover,
                dim: 0.0,
                vol: 1.0,
                mute: false,
                fade_in: 0.0,
                fade_out: 0.3,
            });
        }
    }

    // 2. Media Track (Track 2)
    let media_defs: &[(&str, &str, f64, f64, f64, f64)] = &[
        ("Jensen Huang (Solemn)", "images/7.avif", 0.00, 4.85, 1.0, 1.08),
        ("Keynote Stage (AI Boom)", "images/3.png", 4.85, 1.65, 1.0, 1.06),
        ("Denny's Restaurant (Origin)", "images/4.webp", 6.50, 4.10, 1.0, 1.08),
        ("Jensen Holding RTX GPU", "images/2.jpg", 10.60, 2.60, 1.0, 1.06),
        ("Glowing Silicon AI Chip", "images/5.jpg", 13.20, 2.60, 1.0, 1.10),
        ("Financial Times (Breaking)", "images/8.webp", 15.80, 0.90, 1.0, 1.05),
        ("Financial Times (Spy Allegation)", "images/8.webp", 16.70, 4.10, 1.05, 1.12),
        ("US & China Geopolitics", "images/9.jpg", 20.80, 4.20, 1.0, 1.08),
        ("Executive Affair Report", "images/14.jpg", 25.00, 3.50, 1.0, 1.07),
        ("Stock Crash Chart", "images/13.avif", 28.50, 2.95, 1.0, 1.10),
        ("Harvey Jones (Interim CEO)", "images/15.jpeg", 31.45, 4.25, 1.0, 1.07),
        ("Empty Boardroom Chairs", "images/16.webp", 35.70, 2.30, 1.08, 1.0),
    ];

    for &(name, rel, start, dur, z0, z1) in media_defs {
        let mut aid = None;
        let mut mpath = None;
        if let Some(p) = resolve_resource_path(rel) {
            if let Ok(img) = load_image_file(&p) {
                aid = Some(assets.insert_image(Some(&p), img));
                mpath = Some(p.display().to_string());
            }
        }
        let mut c = Clip {
            id: 0,
            kind: ClipKind::Image,
            name: name.into(),
            track: 2,
            start,
            dur,
            trim: 0.0,
            src_dur: dur,
            tf: Transform2D::default(),
            kf: BTreeMap::new(),
            ease: Easing::Smooth,
            fx: FxParams::default(),
            btc: None,
            anim: None,
            txt: None,
            asset_id: aid,
            media_path: mpath,
            fit: FitMode::Cover,
            dim: 0.15,
            vol: 1.0,
            mute: false,
            fade_in: 0.0,
            fade_out: 0.0,
        };
        add_keyframe(&mut c, "s", 0.0, z0, None);
        add_keyframe(&mut c, "s", dur, z1, None);
        prj.add_clip_exact(c);
    }

    let mut end_p = new_template_params("endcard");
    end_p.sub = "techunwind".into();
    prj.add_clip_exact(Clip {
        id: 0,
        kind: ClipKind::Anim,
        name: "Tech Unwind End Card".into(),
        track: 2,
        start: 38.00,
        dur: 2.00,
        trim: 0.0,
        src_dur: 2.00,
        tf: Transform2D::default(),
        kf: BTreeMap::new(),
        ease: Easing::Smooth,
        fx: FxParams::default(),
        btc: None,
        anim: Some(end_p),
        txt: None,
        asset_id: None,
        media_path: None,
        fit: FitMode::Cover,
        dim: 0.0,
        vol: 1.0,
        mute: false,
        fade_in: 0.0,
        fade_out: 0.0,
    });

    // 3. Captions (Track 1)
    let cap_list: &[(f64, f64, &str)] = &[
        (0.00, 1.20, "NVIDIA'S *BOARD*"),
        (1.20, 1.30, "ANNOUNCED *THURSDAY*"),
        (2.50, 1.20, "CEO *JENSEN HUANG*"),
        (3.70, 1.15, "IS *STEPPING DOWN*"),
        (4.85, 0.85, "THE MAN BEHIND"),
        (5.70, 0.80, "THE AI BOOM, *GONE*"),
        (6.50, 1.30, "HE *LAUNCHED NVIDIA*"),
        (7.80, 1.40, "OVER COFFEE AT"),
        (9.20, 1.40, "A *DENNY'S* IN SAN JOSE"),
        (10.60, 1.30, "*GRAPHICS CHIPS*"),
        (11.90, 1.30, "THEN *AI*"),
        (13.20, 1.30, "MOST *IMPORTANT*"),
        (14.50, 1.30, "*CHIP COMPANY* ON EARTH"),
        (15.80, 0.90, "SO *WHAT HAPPENED?*"),
        (16.70, 1.40, "NEWS REPORTS *ALLEGED*"),
        (18.10, 1.40, "AN AFFAIR WITH"),
        (19.50, 1.30, "A CUSTOMER *CONTACT*"),
        (20.80, 1.40, "US *INTELLIGENCE*"),
        (22.20, 1.40, "ALLEGED *CHINA RECRUITED*"),
        (23.60, 1.40, "TO *SPY ON HIM*"),
        (25.00, 1.20, "THEN A *SECOND REPORT*"),
        (26.20, 1.20, "AN AFFAIR WITH"),
        (27.40, 1.10, "AN *NVIDIA EXECUTIVE*"),
        (28.50, 1.40, "AND THE *STOCK*"),
        (29.90, 1.55, "*DROPPED SHARPLY*"),
        (31.45, 1.35, "*HARVEY JONES*"),
        (32.80, 1.40, "STEPS IN AS"),
        (34.20, 1.50, "*INTERIM CEO*"),
        (35.70, 1.10, "THE *AI BOOM*"),
        (36.80, 1.20, "LOST ITS *CHAMPION*"),
        (38.00, 1.00, "*TELL US BELOW*"),
        (39.00, 1.00, "*FOLLOW TECH UNWIND*"),
    ];
    for (j, &(start, dur, text)) in cap_list.iter().enumerate() {
        let wc = cap_tok(text).len().max(1);
        let step = ((dur - 0.25) / wc as f64).clamp(0.12, 0.24);
        prj.add_clip_exact(Clip {
            id: 0,
            kind: ClipKind::Text,
            name: format!("Caption {} ({}w)", j + 1, wc),
            track: 1,
            start,
            dur,
            trim: 0.0,
            src_dur: dur,
            tf: Transform2D { x: 0.0, y: 8.0, s: 1.0, r: 0.0, o: 1.0 },
            kf: BTreeMap::new(),
            ease: Easing::Smooth,
            fx: FxParams::default(),
            btc: None,
            anim: None,
            txt: Some(TextProps {
                text: text.into(),
                style: TextStyle::Caption,
                size: 11.0,
                color: brand::PAPER.into(),
                hl: brand::LIME.into(),
                align: TextAlign::Center,
                in_anim: TextInAnim::Build,
                out_anim: TextOutAnim::Fade,
                step,
                delay: 0.05,
                upper: true,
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
    }

    // 4. Brand Overlays (Track 0)
    prj.add_clip_exact(Clip {
        id: 0,
        kind: ClipKind::Anim,
        name: "Logo tag".into(),
        track: 0,
        start: 0.0,
        dur: 38.0,
        trim: 0.0,
        src_dur: 38.0,
        tf: Transform2D::default(),
        kf: BTreeMap::new(),
        ease: Easing::Smooth,
        fx: FxParams::default(),
        btc: None,
        anim: Some(new_template_params("logobug")),
        txt: None,
        asset_id: None,
        media_path: None,
        fit: FitMode::Cover,
        dim: 0.0,
        vol: 1.0,
        mute: false,
        fade_in: 0.0,
        fade_out: 0.0,
    });

    let mut lt1 = new_template_params("lower");
    lt1.head = "JENSEN HUANG".into();
    lt1.sub = "Founder & CEO (1993–2026)".into();
    prj.add_clip_exact(Clip {
        id: 0,
        kind: ClipKind::Anim,
        name: "Lower Third (Jensen)".into(),
        track: 0,
        start: 0.8,
        dur: 3.8,
        trim: 0.0,
        src_dur: 3.8,
        tf: Transform2D::default(),
        kf: BTreeMap::new(),
        ease: Easing::Smooth,
        fx: FxParams::default(),
        btc: None,
        anim: Some(lt1),
        txt: None,
        asset_id: None,
        media_path: None,
        fit: FitMode::Cover,
        dim: 0.0,
        vol: 1.0,
        mute: false,
        fade_in: 0.0,
        fade_out: 0.0,
    });

    let mut src1 = new_template_params("sourcetag");
    src1.sub = "Financial Times".into();
    prj.add_clip_exact(Clip {
        id: 0,
        kind: ClipKind::Anim,
        name: "Source (Financial Times)".into(),
        track: 0,
        start: 15.8,
        dur: 3.5,
        trim: 0.0,
        src_dur: 3.5,
        tf: Transform2D::default(),
        kf: BTreeMap::new(),
        ease: Easing::Smooth,
        fx: FxParams::default(),
        btc: None,
        anim: Some(src1),
        txt: None,
        asset_id: None,
        media_path: None,
        fit: FitMode::Cover,
        dim: 0.0,
        vol: 1.0,
        mute: false,
        fade_in: 0.0,
        fade_out: 0.0,
    });

    let mut src2 = new_template_params("sourcetag");
    src2.sub = "US Intelligence".into();
    prj.add_clip_exact(Clip {
        id: 0,
        kind: ClipKind::Anim,
        name: "Source (US Intelligence)".into(),
        track: 0,
        start: 20.8,
        dur: 3.8,
        trim: 0.0,
        src_dur: 3.8,
        tf: Transform2D::default(),
        kf: BTreeMap::new(),
        ease: Easing::Smooth,
        fx: FxParams::default(),
        btc: None,
        anim: Some(src2),
        txt: None,
        asset_id: None,
        media_path: None,
        fit: FitMode::Cover,
        dim: 0.0,
        vol: 1.0,
        mute: false,
        fade_in: 0.0,
        fade_out: 0.0,
    });

    let mut lt2 = new_template_params("lower");
    lt2.head = "HARVEY JONES".into();
    lt2.sub = "Interim CEO, Nvidia".into();
    prj.add_clip_exact(Clip {
        id: 0,
        kind: ClipKind::Anim,
        name: "Lower Third (Harvey Jones)".into(),
        track: 0,
        start: 31.45,
        dur: 4.0,
        trim: 0.0,
        src_dur: 4.0,
        tf: Transform2D::default(),
        kf: BTreeMap::new(),
        ease: Easing::Smooth,
        fx: FxParams::default(),
        btc: None,
        anim: Some(lt2),
        txt: None,
        asset_id: None,
        media_path: None,
        fit: FitMode::Cover,
        dim: 0.0,
        vol: 1.0,
        mute: false,
        fade_in: 0.0,
        fade_out: 0.0,
    });

    "Loaded complete 40s Nvidia CEO Stepdown story on timeline! Press Space to play.".into()
}
