pub mod inspector;
pub mod library;
pub mod modals;
pub mod stage;
pub mod timeline;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use eframe::egui::{self, Color32, CornerRadius, Stroke, TextureHandle, Vec2};

use crate::audio::AudioEngine;
use crate::export::{ExportFormat, ExportHandle};
use crate::media::{
    find_ffmpeg, is_audio_ext, is_image_ext, is_video_ext, load_audio_file, load_image_file,
    load_video_asset, AssetStore,
};
use crate::model::{
    brand, parse_hex_color, Clip, ClipKind, Easing, FitMode, FxParams,
    Project, TextAlign, TextInAnim, TextOutAnim, TextProps, TextStyle, TrackKind, Transform2D,
};
use crate::render::compose_frame;
use crate::srt_whisper::CaptionChunk;
use crate::story_builder::StoryBuilderOpts;
use crate::templates::{find_spec, new_template_params};

pub mod theme {
    use eframe::egui::Color32;

    pub const DEEP: Color32 = Color32::from_rgb(15, 15, 17);
    pub const BASE: Color32 = Color32::from_rgb(22, 22, 24);
    pub const SURFACE: Color32 = Color32::from_rgb(28, 28, 31);
    pub const OVERLAY: Color32 = Color32::from_rgb(36, 36, 40);
    pub const BORDER: Color32 = Color32::from_rgb(46, 46, 52);
    pub const BORDER_HI: Color32 = Color32::from_rgb(61, 61, 69);
    pub const LIME: Color32 = Color32::from_rgb(200, 242, 58);
    pub const LIME_DIM: Color32 = Color32::from_rgba_premultiplied(200, 242, 58, 36);
    pub const PAPER: Color32 = Color32::from_rgb(240, 241, 244);
    pub const MUTED: Color32 = Color32::from_rgb(138, 141, 153);
    pub const SUBTLE: Color32 = Color32::from_rgb(85, 87, 95);
    pub const INK: Color32 = Color32::from_rgb(10, 10, 12);
    pub const DANGER: Color32 = Color32::from_rgb(255, 90, 90);
}

#[derive(Debug, Clone, PartialEq)]
pub enum TimelineDrag {
    Seek,
    MoveClip {
        id: u64,
        orig_start: f64,
        orig_track: i32,
        start_pointer_x: f32,
    },
    MoveGroup {
        items: Vec<(u64, f64, i32)>,
        start_pointer_x: f32,
    },
    TrimLeft {
        id: u64,
        orig_start: f64,
        orig_dur: f64,
        orig_trim: f64,
        start_pointer_x: f32,
    },
    TrimRight {
        id: u64,
        orig_start: f64,
        orig_dur: f64,
        orig_trim: f64,
        start_pointer_x: f32,
    },
    MoveKeyframe {
        clip_id: u64,
        prop: String,
        orig_t: f64,
        start_pointer_x: f32,
    },
    Marquee {
        start_pos: egui::Pos2,
        cur_pos: egui::Pos2,
        init_sels: Vec<u64>,
    },
}

#[derive(Debug, Clone)]
pub enum PinDrag {
    Rest { clip_id: u64, pin_id: u32 },
    Move { clip_id: u64, pin_id: u32 },
    Rot { clip_id: u64, pin_id: u32 },
}

#[derive(Debug, Clone)]
pub struct KfPopoverState {
    pub clip_id: u64,
    pub prop: String,
    pub key_t: f64,
    pub is_new: bool,
    pub new_val: f64,
    pub screen_pos: egui::Pos2,
}

#[derive(Debug, Clone)]
pub struct WhisperUiState {
    pub server_ready: Arc<Mutex<bool>>,
    pub last_status_check: f64,
    pub engine: String, // "local" | "api"
    pub model: String,  // "base.en" | "tiny.en"
    pub api_key: String,
    pub prompt: String,
    pub audio_path: Option<PathBuf>,
    pub running: Arc<Mutex<bool>>,
    pub progress_msg: Arc<Mutex<String>>,
    pub last_error: Option<String>,
    pub pending_result: Arc<Mutex<Option<Result<(Vec<CaptionChunk>, String, Option<PathBuf>), String>>>>,
    pub send_to_script_only: bool,
}

impl Default for WhisperUiState {
    fn default() -> Self {
        Self {
            server_ready: Arc::new(Mutex::new(false)),
            last_status_check: -100.0,
            engine: "local".into(),
            model: "base.en".into(),
            api_key: String::new(),
            prompt: "Nvidia, Jensen Huang, Harvey Jones, CEO, AI, chips, GPU, Denny's".into(),
            audio_path: None,
            running: Arc::new(Mutex::new(false)),
            progress_msg: Arc::new(Mutex::new(String::new())),
            last_error: None,
            pending_result: Arc::new(Mutex::new(None)),
            send_to_script_only: false,
        }
    }
}

pub struct EditorApp {
    pub prj: Project,
    pub assets: AssetStore,
    pub audio: AudioEngine,
    pub undo_stack: Vec<Project>,
    pub redo_stack: Vec<Project>,

    // Playback & Preview
    pub ph: f64,
    pub playing: bool,
    pub last_frame_time: Option<f64>,
    pub dirty: bool,
    pub preview_tex: Option<TextureHandle>,
    pub preview_zoom: String, // "fit", "0.5", "0.75", "1.0", "1.25"

    // Layout toggles
    pub show_lib: bool,
    pub show_props: bool,
    pub portrait_workspace: bool,
    pub focus_mode: bool,
    pub timeline_height: f32,
    pub timeline_collapsed: bool,
    pub snap: bool,

    // Selection & Interaction
    pub selected_tpl_idx: usize,
    pub status_msg: String,
    pub tl_drag: Option<TimelineDrag>,
    pub pin_drag: Option<PinDrag>,
    pub kf_popover: Option<KfPopoverState>,

    // Story Builder
    pub sb: StoryBuilderOpts,

    // Whisper & SRT Modal
    pub whisper: WhisperUiState,
    pub srt_modal_open: bool,
    pub srt_modal_text: String,
    pub srt_opt_highlight: bool,
    pub srt_opt_upper: bool,
    pub srt_opt_replace: bool,

    // Export
    pub export_scale: u32, // 1 or 2 (4K)
    pub export_format: ExportFormat,
    pub export_handle: ExportHandle,
    pub export_modal_open: bool,
    pub has_ffmpeg: bool,
}

impl EditorApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let has_ffmpeg = find_ffmpeg().is_some();
        Self {
            prj: Project::default(),
            assets: AssetStore::new(),
            audio: AudioEngine::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            ph: 0.0,
            playing: false,
            last_frame_time: None,
            dirty: true,
            preview_tex: None,
            preview_zoom: "fit".into(),
            show_lib: true,
            show_props: true,
            portrait_workspace: false,
            focus_mode: false,
            timeline_height: 230.0,
            timeline_collapsed: false,
            snap: true,
            selected_tpl_idx: 0,
            status_msg: "Ready. Load ⚡ Nvidia 40s Story or drop media onto the timeline.".into(),
            tl_drag: None,
            pin_drag: None,
            kf_popover: None,
            sb: StoryBuilderOpts::default(),
            whisper: WhisperUiState::default(),
            srt_modal_open: false,
            srt_modal_text: String::new(),
            srt_opt_highlight: true,
            srt_opt_upper: true,
            srt_opt_replace: true,
            export_scale: 2,
            export_format: ExportFormat::Mp4WithAudio,
            export_handle: ExportHandle::new(),
            export_modal_open: false,
            has_ffmpeg,
        }
    }

    pub fn push_undo(&mut self) {
        self.undo_stack.push(self.prj.clone());
        if self.undo_stack.len() > 50 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    pub fn undo(&mut self) {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.prj.clone());
            self.prj = prev;
            self.audio.sync_project(&self.prj, &self.assets);
            self.dirty = true;
            self.status_msg = "Undid last change.".into();
        }
    }

    pub fn redo(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.prj.clone());
            self.prj = next;
            self.audio.sync_project(&self.prj, &self.assets);
            self.dirty = true;
            self.status_msg = "Redid change.".into();
        }
    }

    pub fn seek(&mut self, t: f64) {
        self.ph = t.max(0.0);
        if self.playing {
            self.audio.seek(self.ph);
        }
        self.dirty = true;
    }

    pub fn set_play(&mut self, play: bool, now: f64) {
        if play && self.ph >= self.prj.duration() - 0.01 && self.prj.duration() > 0.0 {
            self.ph = 0.0;
        }
        self.playing = play;
        self.last_frame_time = if play { Some(now) } else { None };
        self.audio.sync_project(&self.prj, &self.assets);
        self.audio.set_playing(play, self.ph);
        self.dirty = true;
    }

    pub fn add_anim(&mut self, tpl_id: &str) {
        self.push_undo();
        let spec = find_spec(tpl_id);
        let track = if spec.bg == "clear" { 1 } else { 2 };
        let p = new_template_params(tpl_id);
        self.prj.add_clip(Clip {
            id: 0,
            kind: ClipKind::Anim,
            name: spec.name.into(),
            track,
            start: self.ph,
            dur: spec.dur,
            trim: 0.0,
            src_dur: spec.dur,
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
        self.dirty = true;
        self.status_msg = format!("Added {}.", spec.name);
    }

    pub fn add_text(&mut self) {
        self.push_undo();
        self.prj.add_clip(Clip {
            id: 0,
            kind: ClipKind::Text,
            name: "Text".into(),
            track: 1,
            start: self.ph,
            dur: 3.5,
            trim: 0.0,
            src_dur: 3.5,
            tf: Transform2D::default(),
            kf: BTreeMap::new(),
            ease: Easing::Smooth,
            fx: FxParams::default(),
            btc: None,
            anim: None,
            txt: Some(TextProps {
                text: "Your *headline* here".into(),
                style: TextStyle::Headline,
                size: 9.0,
                color: brand::PAPER.into(),
                hl: brand::LIME.into(),
                align: TextAlign::Center,
                in_anim: TextInAnim::Rise,
                out_anim: TextOutAnim::Fade,
                step: 0.22,
                delay: 0.12,
                upper: false,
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
        self.dirty = true;
        self.status_msg = "Added text clip.".into();
    }

    pub fn add_files(&mut self, paths: &[PathBuf], start_t: Option<f64>, target_track: Option<i32>) {
        if paths.is_empty() {
            return;
        }
        self.push_undo();
        let mut t = start_t.unwrap_or(self.ph).max(0.0);
        let mut added_ids = Vec::new();
        for p in paths {
            let name = p
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("clip")
                .to_string();
            if is_image_ext(p) {
                match load_image_file(p) {
                    Ok(img) => {
                        let aid = self.assets.insert_image(Some(p), img);
                        let dur = 4.0;
                        let trk = target_track
                            .filter(|&tid| {
                                self.prj
                                    .track_by_id(tid)
                                    .map(|tr| tr.kind == TrackKind::Visual)
                                    .unwrap_or(false)
                            })
                            .unwrap_or_else(|| {
                                self.prj.find_available_track(TrackKind::Visual, t, dur, Some(2))
                            });
                        let cid = self.prj.add_clip(Clip {
                            id: 0,
                            kind: ClipKind::Image,
                            name,
                            track: trk,
                            start: t,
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
                            asset_id: Some(aid),
                            media_path: Some(p.display().to_string()),
                            fit: FitMode::Cover,
                            dim: 0.0,
                            vol: 1.0,
                            mute: false,
                            fade_in: 0.0,
                            fade_out: 0.0,
                        });
                        added_ids.push(cid);
                        if target_track.is_none() {
                            t += dur;
                        }
                    }
                    Err(e) => self.status_msg = e,
                }
            } else if is_video_ext(p) {
                match load_video_asset(p) {
                    Ok(vid) => {
                        let dur = vid.duration;
                        let vid_aid = self.assets.insert_video(p, vid);
                        let aud_aid = load_audio_file(p)
                            .ok()
                            .map(|a| self.assets.insert_audio(None, a));
                        let trk = target_track
                            .filter(|&tid| {
                                self.prj
                                    .track_by_id(tid)
                                    .map(|tr| tr.kind == TrackKind::Visual)
                                    .unwrap_or(false)
                            })
                            .unwrap_or_else(|| {
                                self.prj.find_available_track(TrackKind::Visual, t, dur, Some(2))
                            });
                        let cid = self.prj.add_clip(Clip {
                            id: 0,
                            kind: ClipKind::Video,
                            name: name.clone(),
                            track: trk,
                            start: t,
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
                            asset_id: Some(vid_aid),
                            media_path: Some(p.display().to_string()),
                            fit: FitMode::Cover,
                            dim: 0.0,
                            vol: 1.0,
                            mute: false,
                            fade_in: 0.0,
                            fade_out: 0.0,
                        });
                        if let Some(aaid) = aud_aid {
                            let atrk = self.prj.find_available_track(TrackKind::Audio, t, dur, Some(3));
                            self.prj.add_clip(Clip {
                                id: 0,
                                kind: ClipKind::Audio,
                                name: format!("{name} (Audio)"),
                                track: atrk,
                                start: t,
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
                                asset_id: Some(aaid),
                                media_path: Some(p.display().to_string()),
                                fit: FitMode::Cover,
                                dim: 0.0,
                                vol: 1.0,
                                mute: false,
                                fade_in: 0.0,
                                fade_out: 0.0,
                            });
                        }
                        added_ids.push(cid);
                        if target_track.is_none() {
                            t += dur;
                        }
                    }
                    Err(e) => self.status_msg = e,
                }
            } else if is_audio_ext(p) {
                match load_audio_file(p) {
                    Ok(aud) => {
                        let dur = aud.duration;
                        let aid = self.assets.insert_audio(Some(p), aud);
                        let trk = target_track
                            .filter(|&tid| {
                                self.prj
                                    .track_by_id(tid)
                                    .map(|tr| tr.kind == TrackKind::Audio)
                                    .unwrap_or(false)
                            })
                            .unwrap_or_else(|| {
                                self.prj.find_available_track(TrackKind::Audio, t, dur, Some(3))
                            });
                        let cid = self.prj.add_clip(Clip {
                            id: 0,
                            kind: ClipKind::Audio,
                            name,
                            track: trk,
                            start: t,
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
                            asset_id: Some(aid),
                            media_path: Some(p.display().to_string()),
                            fit: FitMode::Cover,
                            dim: 0.0,
                            vol: 1.0,
                            mute: false,
                            fade_in: 0.0,
                            fade_out: 0.0,
                        });
                        added_ids.push(cid);
                        if target_track.is_none() {
                            t += dur;
                        }
                    }
                    Err(e) => self.status_msg = e,
                }
            }
        }
        if !added_ids.is_empty() {
            self.prj.sel = added_ids.last().copied();
            self.prj.sels = added_ids.clone();
            self.audio.sync_project(&self.prj, &self.assets);
            self.dirty = true;
            self.status_msg = format!("Added {} clip(s) to timeline!", added_ids.len());
        }
    }

    pub fn split_at(&mut self) {
        let Some(sel_id) = self.prj.sel else { return };
        let Some(c) = self.prj.by_id(sel_id).cloned() else { return };
        if self.ph <= c.start + 0.1 || self.ph >= c.start + c.dur - 0.1 {
            self.status_msg = "Put the playhead inside the selected clip to split it.".into();
            return;
        }
        self.push_undo();
        let d2 = self.ph - c.start;
        let mut right = c.clone();
        right.start = self.ph;
        right.dur = c.dur - d2;
        right.trim = c.trim + d2;
        for arr in right.kf.values_mut() {
            for k in arr.iter_mut() {
                k.t = (k.t - d2).max(0.0);
            }
        }
        if let Some(orig) = self.prj.by_id_mut(sel_id) {
            orig.dur = d2;
        }
        let new_id = self.prj.add_clip_exact(right);
        self.prj.select(Some(new_id));
        self.audio.sync_project(&self.prj, &self.assets);
        self.dirty = true;
        self.status_msg = "Split clip at playhead.".into();
    }

    pub fn dup_selected(&mut self) {
        if self.prj.sels.is_empty() {
            return;
        }
        self.push_undo();
        let sels = self.prj.sels.clone();
        let mut new_ids = Vec::new();
        for id in sels {
            if let Some(c) = self.prj.by_id(id).cloned() {
                let mut n = c;
                n.start += n.dur;
                n.name = format!("{} copy", n.name);
                let nid = self.prj.add_clip(n);
                new_ids.push(nid);
            }
        }
        if !new_ids.is_empty() {
            self.prj.sel = Some(new_ids[0]);
            self.prj.sels = new_ids.clone();
            self.audio.sync_project(&self.prj, &self.assets);
            self.dirty = true;
            self.status_msg = format!("Duplicated {} clip(s).", new_ids.len());
        }
    }

    pub fn del_selected(&mut self) {
        if self.prj.sels.is_empty() {
            return;
        }
        self.push_undo();
        let count = self.prj.sels.len();
        let sels = self.prj.sels.clone();
        self.prj.clips.retain(|c| !sels.contains(&c.id));
        self.prj.select(None);
        self.audio.sync_project(&self.prj, &self.assets);
        self.dirty = true;
        self.status_msg = format!("Deleted {count} clip(s).");
    }

    pub fn save_project_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name("tech-unwind-project.tuproj")
            .add_filter("Tech Unwind Project", &["tuproj", "json"])
            .save_file()
        {
            match serde_json::to_string_pretty(&self.prj) {
                Ok(json) => {
                    if let Err(e) = std::fs::write(&path, json) {
                        self.status_msg = format!("Save failed: {e}");
                    } else {
                        self.status_msg = format!("Saved project to {}", path.display());
                    }
                }
                Err(e) => self.status_msg = format!("Serialize error: {e}"),
            }
        }
    }

    pub fn load_project_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Tech Unwind Project", &["tuproj", "json"])
            .pick_file()
        {
            match std::fs::read_to_string(&path)
                .map_err(|e| e.to_string())
                .and_then(|s| serde_json::from_str::<Project>(&s).map_err(|e| e.to_string()))
            {
                Ok(mut loaded) => {
                    self.push_undo();
                    // Reload media assets referenced by path
                    for c in &mut loaded.clips {
                        if let Some(ref mp) = c.media_path {
                            let p = PathBuf::from(mp);
                            if p.exists() {
                                if c.kind == ClipKind::Image {
                                    if let Ok(img) = load_image_file(&p) {
                                        c.asset_id = Some(self.assets.insert_image(Some(&p), img));
                                    }
                                } else if c.kind == ClipKind::Audio {
                                    if let Ok(aud) = load_audio_file(&p) {
                                        c.asset_id = Some(self.assets.insert_audio(Some(&p), aud));
                                    }
                                } else if c.kind == ClipKind::Video {
                                    if let Ok(vid) = load_video_asset(&p) {
                                        c.asset_id = Some(self.assets.insert_video(&p, vid));
                                    }
                                }
                            }
                        }
                    }
                    self.prj = loaded;
                    self.ph = 0.0;
                    self.audio.sync_project(&self.prj, &self.assets);
                    self.dirty = true;
                    self.status_msg = format!("Loaded project from {}", path.display());
                }
                Err(e) => self.status_msg = format!("Could not load project: {e}"),
            }
        }
    }

    pub fn update_preview_texture(&mut self, ctx: &egui::Context) {
        if !self.dirty && self.preview_tex.is_some() {
            return;
        }
        self.dirty = false;
        let scale = (1200.0 / self.prj.w.max(self.prj.h) as f32).min(1.0);
        let cw = ((self.prj.w as f32 * scale).round() as u32).max(2);
        let ch = ((self.prj.h as f32 * scale).round() as u32).max(2);

        let pm = compose_frame(
            &self.prj,
            &self.assets,
            cw,
            ch,
            self.ph,
            None,
            !self.playing,
        );
        // Convert premultiplied Pixmap to egui ColorImage
        let rgba = pm.data();
        let mut pixels = Vec::with_capacity((cw * ch) as usize);
        for px in rgba.chunks_exact(4) {
            pixels.push(Color32::from_rgba_premultiplied(px[0], px[1], px[2], px[3]));
        }
        let img = egui::ColorImage {
            size: [cw as usize, ch as usize],
            pixels,
        };
        match &mut self.preview_tex {
            Some(handle) => handle.set(img, egui::TextureOptions::LINEAR),
            None => {
                self.preview_tex = Some(ctx.load_texture(
                    "stage_preview",
                    img,
                    egui::TextureOptions::LINEAR,
                ));
            }
        }
    }

    fn apply_theme(ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();
        style.visuals = egui::Visuals::dark();
        style.visuals.panel_fill = theme::BASE;
        style.visuals.window_fill = theme::SURFACE;
        style.visuals.extreme_bg_color = theme::DEEP;
        style.visuals.widgets.noninteractive.bg_fill = theme::SURFACE;
        style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, theme::BORDER);
        style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, theme::PAPER);
        style.visuals.widgets.inactive.bg_fill = theme::SURFACE;
        style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, theme::BORDER_HI);
        style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, theme::PAPER);
        style.visuals.widgets.hovered.bg_fill = theme::OVERLAY;
        style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, theme::LIME);
        style.visuals.widgets.active.bg_fill = theme::LIME_DIM;
        style.visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, theme::LIME);
        style.visuals.selection.bg_fill = theme::LIME_DIM;
        style.visuals.selection.stroke = Stroke::new(1.0_f32, theme::LIME);
        ctx.set_style(style);
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context, now: f64) {
        let wants_kb = ctx.wants_keyboard_input();
        ctx.input(|inp| {
            // Dropped files onto window (handled specifically in stage/timeline too, fallback here)
            if !inp.raw.dropped_files.is_empty() && self.tl_drag.is_none() {
                // Handled in timeline/stage if hovered; if dropped anywhere else, add at playhead
            }

            if wants_kb {
                return;
            }
            let cmd = inp.modifiers.command || inp.modifiers.ctrl;
            if cmd && inp.modifiers.shift && inp.key_pressed(egui::Key::Z) {
                self.redo();
            } else if cmd && inp.key_pressed(egui::Key::Z) {
                self.undo();
            } else if cmd && inp.key_pressed(egui::Key::A) {
                let n = self.prj.select_all();
                self.status_msg = format!("Selected all {n} clips.");
            } else if inp.key_pressed(egui::Key::Escape) {
                self.prj.select(None);
                self.kf_popover = None;
            } else if inp.key_pressed(egui::Key::Space) {
                self.set_play(!self.playing, now);
            } else if inp.key_pressed(egui::Key::Delete) || inp.key_pressed(egui::Key::Backspace) {
                self.del_selected();
            } else if inp.key_pressed(egui::Key::S) && !cmd {
                self.split_at();
            } else if inp.key_pressed(egui::Key::P) && inp.modifiers.shift {
                self.portrait_workspace = !self.portrait_workspace;
                self.status_msg = if self.portrait_workspace {
                    "Switched to Portrait Workspace.".into()
                } else {
                    "Switched to Standard Layout.".into()
                };
            } else if inp.key_pressed(egui::Key::ArrowLeft) {
                let step = if inp.modifiers.shift { 1.0 } else { 1.0 / self.prj.fps as f64 };
                self.seek(self.ph - step);
            } else if inp.key_pressed(egui::Key::ArrowRight) {
                let step = if inp.modifiers.shift { 1.0 } else { 1.0 / self.prj.fps as f64 };
                self.seek(self.ph + step);
            }
        });
    }
}

impl eframe::App for EditorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        Self::apply_theme(ctx);
        let now = ctx.input(|i| i.time);

        // Background Whisper server status check every 10s
        if now - self.whisper.last_status_check > 10.0 {
            self.whisper.last_status_check = now;
            let flag = Arc::clone(&self.whisper.server_ready);
            std::thread::spawn(move || {
                let ok = crate::srt_whisper::check_local_whisper_status();
                if let Ok(mut g) = flag.lock() {
                    *g = ok;
                }
            });
        }

        // Poll pending Whisper transcription result
        let pending = self
            .whisper
            .pending_result
            .lock()
            .ok()
            .and_then(|mut g| g.take());
        if let Some(res) = pending {
            if let Ok(mut p) = self.whisper.progress_msg.lock() {
                p.clear();
            }
            match res {
                Ok((chunks, script, audio_path)) => {
                    self.whisper.last_error = None;
                    if self.whisper.send_to_script_only {
                        self.sb.script = script;
                        self.status_msg = format!(
                            "Transcribed {} kinetic chunks into Story Builder script!",
                            chunks.len()
                        );
                    } else {
                        self.push_undo();
                        let has_audio = self.prj.clips.iter().any(|c| c.kind == ClipKind::Audio);
                        if !has_audio {
                            if let Some(ap) = audio_path {
                                self.add_files(&[ap], Some(0.0), Some(3));
                            }
                        }
                        let (cnt, sc) = crate::srt_whisper::apply_chunks_to_timeline(
                            &mut self.prj,
                            &chunks,
                            true,
                            true,
                            true,
                            11.0,
                        );
                        if !sc.is_empty() {
                            self.sb.script = sc;
                        }
                        self.ph = 0.0;
                        self.dirty = true;
                        self.status_msg = format!(
                            "Generated {cnt} kinetic captions on Track 1 with Whisper! Press Space to preview."
                        );
                    }
                }
                Err(err) => {
                    self.whisper.last_error = Some(err.clone());
                    self.status_msg = format!("Whisper error: {err}");
                }
            }
        }

        // Advance playback clock
        if self.playing {
            if let Some(last_t) = self.last_frame_time {
                let dt = (now - last_t).clamp(0.0, 0.25);
                self.ph += dt;
                let dur = self.prj.duration();
                if dur > 0.0 && self.ph >= dur {
                    self.ph = dur;
                    self.set_play(false, now);
                }
            }
            self.last_frame_time = Some(now);
            self.dirty = true;
            ctx.request_repaint();
        } else {
            self.last_frame_time = None;
        }

        // Export running -> repaint for live progress bar
        if self.export_handle.progress.lock().map(|p| p.running).unwrap_or(false) {
            ctx.request_repaint();
        }

        self.handle_shortcuts(ctx, now);
        self.update_preview_texture(ctx);

        // Top Header Bar
        egui::TopBottomPanel::top("header")
            .exact_height(48.0)
            .frame(egui::Frame::new().fill(theme::BASE).inner_margin(egui::Margin::symmetric(14, 6)))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(egui::RichText::new("TECH UNWIND").strong().size(16.0).color(theme::PAPER));
                    let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(7.0), egui::Sense::hover());
                    ui.painter().circle_filled(dot_rect.center(), 3.0, theme::LIME);
                    ui.label(egui::RichText::new("EDITOR").size(11.0).color(theme::MUTED));
                    ui.add_space(10.0);

                    if ui.selectable_label(self.show_lib && !self.focus_mode, "Project ◨").clicked() {
                        self.show_lib = !self.show_lib;
                    }
                    if ui.selectable_label(self.show_props && !self.focus_mode, "◧ Inspector").clicked() {
                        self.show_props = !self.show_props;
                    }
                    if ui.selectable_label(self.portrait_workspace, "📱 Portrait Workspace").clicked() {
                        self.portrait_workspace = !self.portrait_workspace;
                    }

                    ui.separator();
                    if ui.button("Open").on_hover_text("Open .tuproj project").clicked() {
                        self.load_project_dialog();
                    }
                    if ui.button("Save").on_hover_text("Save .tuproj project").clicked() {
                        self.save_project_dialog();
                    }
                    if ui.add_enabled(!self.undo_stack.is_empty(), egui::Button::new("↶")).on_hover_text("Undo (Cmd+Z)").clicked() {
                        self.undo();
                    }
                    if ui.add_enabled(!self.redo_stack.is_empty(), egui::Button::new("↷")).on_hover_text("Redo (Cmd+Shift+Z)").clicked() {
                        self.redo();
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let exp_btn = egui::Button::new(
                            egui::RichText::new("Export video").strong().color(theme::INK),
                        )
                        .fill(theme::LIME)
                        .corner_radius(CornerRadius::same(16));
                        if ui.add(exp_btn).clicked() {
                            self.trigger_export_dialog();
                        }

                        ui.add_space(8.0);
                        let nv_btn = egui::Button::new(
                            egui::RichText::new("⚡ Nvidia 40s Story").strong().color(theme::INK),
                        )
                        .fill(theme::LIME)
                        .corner_radius(CornerRadius::same(8));
                        if ui.add(nv_btn).clicked() {
                            self.push_undo();
                            self.set_play(false, now);
                            let msg = crate::story_builder::load_nvidia_project_40(&mut self.prj, &mut self.assets);
                            self.ph = 0.0;
                            self.audio.sync_project(&self.prj, &self.assets);
                            self.dirty = true;
                            self.status_msg = msg;
                        }
                    });
                });
            });

        // Main Workspace Layout (Standard vs Portrait Workspace)
        if self.portrait_workspace {
            // Right-side full-height Stage
            let stage_w = (ctx.screen_rect().width() * 0.34).clamp(340.0, 480.0);
            egui::SidePanel::right("portrait_stage")
                .default_width(stage_w)
                .width_range(320.0..=560.0)
                .frame(egui::Frame::new().fill(theme::DEEP).inner_margin(egui::Margin::same(10)))
                .show(ctx, |ui| {
                    stage::ui(self, ui, now);
                });
        }

        // Bottom Timeline (unless collapsed)
        let tl_h = if self.timeline_collapsed { 36.0 } else { self.timeline_height };
        egui::TopBottomPanel::bottom("timeline")
            .exact_height(tl_h)
            .resizable(false)
            .frame(egui::Frame::new().fill(theme::BASE).inner_margin(egui::Margin::same(0)))
            .show(ctx, |ui| {
                timeline::ui(self, ui, now);
            });

        // Left Library Panel
        if self.show_lib && !self.focus_mode {
            egui::SidePanel::left("library")
                .default_width(276.0)
                .width_range(240.0..=360.0)
                .frame(egui::Frame::new().fill(theme::BASE).inner_margin(egui::Margin::same(12)))
                .show(ctx, |ui| {
                    library::ui(self, ui);
                });
        }

        // Inspector Panel (right in standard mode, or center-right in portrait mode)
        if self.show_props && !self.focus_mode {
            if self.portrait_workspace {
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(theme::BASE).inner_margin(egui::Margin::same(12)))
                    .show(ctx, |ui| {
                        inspector::ui(self, ui);
                    });
            } else {
                egui::SidePanel::right("inspector")
                    .default_width(316.0)
                    .width_range(270.0..=420.0)
                    .frame(egui::Frame::new().fill(theme::BASE).inner_margin(egui::Margin::same(12)))
                    .show(ctx, |ui| {
                        inspector::ui(self, ui);
                    });
            }
        }

        // Center Stage (when not in Portrait Workspace mode)
        if !self.portrait_workspace {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(theme::DEEP).inner_margin(egui::Margin::same(10)))
                .show(ctx, |ui| {
                    stage::ui(self, ui, now);
                });
        }

        // Modals & Popovers
        modals::ui(self, ctx);
    }
}

pub fn color_chip_picker(
    ui: &mut egui::Ui,
    label: &str,
    cur_hex: &str,
    palette: &[(&str, &str)],
) -> Option<String> {
    let mut changed = None;
    ui.label(egui::RichText::new(label).strong().size(12.0));
    ui.horizontal_wrapped(|ui| {
        for &(cname, hex) in palette {
            let [r, g, b, _] = parse_hex_color(hex);
            let col = Color32::from_rgb(r, g, b);
            let is_sel = cur_hex.eq_ignore_ascii_case(hex);
            let (rect, resp) = ui.allocate_exact_size(Vec2::splat(20.0), egui::Sense::click());
            ui.painter().circle_filled(rect.center(), 9.0, col);
            let stroke = if is_sel {
                Stroke::new(2.0_f32, theme::LIME)
            } else {
                Stroke::new(1.0_f32, Color32::from_gray(140))
            };
            ui.painter().circle_stroke(rect.center(), 9.5, stroke);
            if resp.on_hover_text(cname).clicked() {
                changed = Some(hex.to_string());
            }
        }
        let [r, g, b, _] = parse_hex_color(cur_hex);
        let mut c32 = Color32::from_rgb(r, g, b);
        if ui.color_edit_button_srgba(&mut c32).changed() {
            changed = Some(format!("#{:02X}{:02X}{:02X}", c32.r(), c32.g(), c32.b()));
        }
    });
    changed
}
