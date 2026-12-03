use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

/// Brand colors matching Tech Unwind Video Identity System
pub mod brand {
    pub const LIME: &str = "#C8F23A";
    pub const MINT: &str = "#E3F9A8";
    pub const GREEN: &str = "#3A6080";
    pub const MOSS: &str = "#2C2C32";
    pub const FOREST: &str = "#1E1E22";
    pub const DEEP: &str = "#111113";
    pub const INK: &str = "#0A0A0C";
    pub const PAPER: &str = "#F2F5EA";
    pub const MUTED: &str = "#7A7D88";
    pub const BRAND_GREEN: &str = "#2F8A63";
}

pub const PALETTE: &[(&str, &str)] = &[
    ("Lime", brand::LIME),
    ("Mint", brand::MINT),
    ("Green", brand::GREEN),
    ("Moss", brand::MOSS),
    ("Forest", brand::FOREST),
    ("Deep green", brand::DEEP),
    ("Ink", brand::INK),
    ("Paper", brand::PAPER),
];

pub const SKIN_TONES: &[(&str, &str)] = &[
    ("Light", "#F3D2B3"),
    ("Fair", "#E2B48A"),
    ("Medium", "#C68E5E"),
    ("Tan", "#A06A44"),
    ("Deep", "#7A4B35"),
    ("Dark", "#4A2E22"),
];

pub const CITIES: &[(&str, f64, f64)] = &[
    ("Lagos, Nigeria", 6.52, 3.38),
    ("Abuja, Nigeria", 9.06, 7.49),
    ("Accra, Ghana", 5.60, -0.19),
    ("Nairobi, Kenya", -1.29, 36.82),
    ("Cairo, Egypt", 30.04, 31.24),
    ("Cape Town, South Africa", -33.92, 18.42),
    ("Johannesburg, South Africa", -26.20, 28.04),
    ("Addis Ababa, Ethiopia", 9.03, 38.74),
    ("Casablanca, Morocco", 33.57, -7.59),
    ("Dakar, Senegal", 14.72, -17.47),
    ("London, United Kingdom", 51.51, -0.13),
    ("Paris, France", 48.86, 2.35),
    ("Berlin, Germany", 52.52, 13.40),
    ("Madrid, Spain", 40.42, -3.70),
    ("Rome, Italy", 41.90, 12.50),
    ("Stockholm, Sweden", 59.33, 18.07),
    ("Moscow, Russia", 55.76, 37.62),
    ("Istanbul, Turkey", 41.01, 28.98),
    ("Dubai, United Arab Emirates", 25.20, 55.27),
    ("Riyadh, Saudi Arabia", 24.71, 46.68),
    ("Mumbai, India", 19.08, 72.88),
    ("Delhi, India", 28.61, 77.21),
    ("Bangalore, India", 12.97, 77.59),
    ("Singapore", 1.35, 103.82),
    ("Jakarta, Indonesia", -6.21, 106.85),
    ("Bangkok, Thailand", 13.76, 100.50),
    ("Beijing, China", 39.90, 116.41),
    ("Shanghai, China", 31.23, 121.47),
    ("Shenzhen, China", 22.54, 114.06),
    ("Seoul, South Korea", 37.57, 126.98),
    ("Tokyo, Japan", 35.68, 139.69),
    ("Taipei, Taiwan", 25.03, 121.57),
    ("Sydney, Australia", -33.87, 151.21),
    ("Auckland, New Zealand", -36.85, 174.76),
    ("New York, USA", 40.71, -74.01),
    ("San Francisco, USA", 37.77, -122.42),
    ("Cupertino, USA", 37.32, -122.03),
    ("Seattle, USA", 47.61, -122.33),
    ("Austin, USA", 30.27, -97.74),
    ("Los Angeles, USA", 34.05, -118.24),
    ("Toronto, Canada", 43.65, -79.38),
    ("Mexico City, Mexico", 19.43, -99.13),
    ("São Paulo, Brazil", -23.55, -46.63),
    ("Buenos Aires, Argentina", -34.60, -58.38),
    ("Bogotá, Colombia", 4.71, -74.07),
    ("Santiago, Chile", -33.45, -70.67),
    ("Lima, Peru", -12.05, -77.04),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrackKind {
    Visual,
    Audio,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Track {
    pub id: i32,
    pub name: String,
    pub kind: TrackKind,
    pub vol: f32,
    pub mute: bool,
    #[serde(default)]
    pub hide: bool,
}

pub fn default_tracks() -> Vec<Track> {
    vec![
        Track { id: 0, name: "Layer 4 (Overlay / Top)".into(), kind: TrackKind::Visual, vol: 1.0, mute: false, hide: false },
        Track { id: 11, name: "Layer 3 (Graphic / PIP)".into(), kind: TrackKind::Visual, vol: 1.0, mute: false, hide: false },
        Track { id: 1, name: "Layer 2 (Captions / Text)".into(), kind: TrackKind::Visual, vol: 1.0, mute: false, hide: false },
        Track { id: 10, name: "Layer 2 (Media / Image 2)".into(), kind: TrackKind::Visual, vol: 1.0, mute: false, hide: false },
        Track { id: 2, name: "Layer 1 (Base Video / Image)".into(), kind: TrackKind::Visual, vol: 1.0, mute: false, hide: false },
        Track { id: 3, name: "Audio 1 (Voiceover)".into(), kind: TrackKind::Audio, vol: 1.0, mute: false, hide: false },
        Track { id: 20, name: "Audio 2 (Music / BGM)".into(), kind: TrackKind::Audio, vol: 1.0, mute: false, hide: false },
        Track { id: 21, name: "Audio 3 (Sound FX / SFX)".into(), kind: TrackKind::Audio, vol: 1.0, mute: false, hide: false },
        Track { id: 22, name: "Audio 4 (Ambience / Extra)".into(), kind: TrackKind::Audio, vol: 1.0, mute: false, hide: false },
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClipKind {
    Anim,
    Text,
    Image,
    Video,
    Audio,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Easing {
    Smooth,
    Out,
    In,
    Lin,
}

impl Easing {
    pub fn label(self) -> &'static str {
        match self {
            Self::Smooth => "Smooth (Ease in-out)",
            Self::Out => "Snap (Ease out)",
            Self::In => "Build (Ease in)",
            Self::Lin => "Linear",
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Smooth => "smooth",
            Self::Out => "out",
            Self::In => "in",
            Self::Lin => "lin",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Keyframe {
    pub t: f64,
    pub v: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ease: Option<Easing>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transform2D {
    pub x: f64, // % of canvas width
    pub y: f64, // % of canvas height
    pub s: f64, // scale multiplier (1.0 = 100%)
    pub r: f64, // rotation degrees
    pub o: f64, // opacity 0..1
}

impl Default for Transform2D {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, s: 1.0, r: 0.0, o: 1.0 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FxParams {
    pub blur: f64,       // px 0..60
    pub brightness: f64, // % 0..200 (100 default)
    pub contrast: f64,   // % 0..200 (100 default)
    pub hue: f64,        // deg -180..180 (0 default)
    pub saturate: f64,   // % 0..300 (100 default)
}

impl Default for FxParams {
    fn default() -> Self {
        Self {
            blur: 0.0,
            brightness: 100.0,
            contrast: 100.0,
            hue: 0.0,
            saturate: 100.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlurToClearConfig {
    pub intensity: f64,
    pub dur: f64,
    pub timing: String, // "in", "out", "both", "playhead"
    pub start_offset: f64,
    pub ease: Easing,
    pub fade: bool,
}

impl Default for BlurToClearConfig {
    fn default() -> Self {
        Self {
            intensity: 32.0,
            dur: 0.8,
            timing: "in".into(),
            start_offset: 0.0,
            ease: Easing::Out,
            fade: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FitMode {
    Cover,
    Contain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextStyle {
    Headline,
    Serif,
    Label,
    Caption,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextAlign {
    Center,
    Left,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextInAnim {
    Rise,
    Fade,
    Words,
    Build,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextOutAnim {
    Fade,
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextProps {
    pub text: String,
    pub style: TextStyle,
    pub size: f64,
    pub color: String,
    pub hl: String,
    pub align: TextAlign,
    pub in_anim: TextInAnim,
    pub out_anim: TextOutAnim,
    pub step: f64,
    pub delay: f64,
    pub upper: bool,
}

impl Default for TextProps {
    fn default() -> Self {
        Self {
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
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PuppetPin {
    pub id: u32,
    pub name: String,
    pub rx: f64,
    pub ry: f64,
    pub x: f64,
    pub y: f64,
    pub rot: f64,
    #[serde(default)]
    pub pinned: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PuppetMode {
    Place,
    Animate,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeColors {
    pub bg: String,
    pub head: String,
    pub hl: String,
    pub sm: String,
}

impl Default for ThemeColors {
    fn default() -> Self {
        Self {
            bg: brand::DEEP.into(),
            head: brand::PAPER.into(),
            hl: brand::LIME.into(),
            sm: brand::MUTED.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateParams {
    pub tpl: String,
    pub tag: String,
    pub num: String,
    pub head: String,
    pub sub: String,
    pub data: String,
    pub col: HashMap<String, String>,
    pub bgm: String, // "brand", "clear", "chroma"
    pub fx: FxParams,
    #[serde(default)]
    pub btc: Option<BlurToClearConfig>,
    // Optional image asset ID for photo templates (unfold, crumple, pageturn, puppet, callouts, newspaper, pixpost)
    #[serde(default)]
    pub asset_id: Option<u64>,
    // Unfold / Crumple / PageTurn options
    #[serde(default = "def_trifold")]
    pub style: String,
    #[serde(default = "def_horiz")]
    pub dir: String,
    #[serde(default = "def_normal")]
    pub speed: String,
    #[serde(default = "def_65")]
    pub crease: f64,
    #[serde(default = "def_45")]
    pub depth: f64,
    #[serde(default = "def_75")]
    pub shadow: f64,
    #[serde(default = "def_cream")]
    pub paper: String,
    #[serde(default = "def_brand")]
    pub desk: String,
    #[serde(default = "def_70")]
    pub wrinkle: f64,
    #[serde(default = "def_brand")]
    pub paper_bg: String,
    #[serde(default = "def_right")]
    pub direction: String,
    #[serde(default = "def_cream")]
    pub paper_color: String,
    // Transition options
    #[serde(default = "def_black")]
    pub color: String,
    #[serde(default = "def_smooth")]
    pub easing: String,
    #[serde(default = "def_32")]
    pub blur_max: f64,
    // Puppet options
    #[serde(default)]
    pub fit: Option<FitMode>,
    #[serde(default = "def_16")]
    pub grid_size: usize,
    #[serde(default = "def_2_2")]
    pub stiffness: f64,
    #[serde(default = "def_true")]
    pub show_mesh: bool,
    #[serde(default = "def_true")]
    pub show_pins: bool,
    #[serde(default = "def_1")]
    pub pin_speed: f64,
    #[serde(default)]
    pub pin_loop: bool,
    #[serde(default = "def_true")]
    pub auto_key: bool,
    #[serde(default)]
    pub pins: Vec<PuppetPin>,
    #[serde(default = "def_1_u32")]
    pub pin_nid: u32,
    #[serde(default)]
    pub sel_pin: Option<u32>,
    #[serde(default = "def_place_mode")]
    pub puppet_mode: PuppetMode,
}

fn def_trifold() -> String { "trifold".into() }
fn def_horiz() -> String { "horizontal".into() }
fn def_normal() -> String { "normal".into() }
fn def_cream() -> String { "cream".into() }
fn def_brand() -> String { "brand".into() }
fn def_right() -> String { "right".into() }
fn def_black() -> String { "#000000".into() }
fn def_smooth() -> String { "smooth".into() }
fn def_65() -> f64 { 65.0 }
fn def_45() -> f64 { 45.0 }
fn def_75() -> f64 { 75.0 }
fn def_70() -> f64 { 70.0 }
fn def_32() -> f64 { 32.0 }
fn def_16() -> usize { 16 }
fn def_2_2() -> f64 { 2.2 }
fn def_1() -> f64 { 1.0 }
fn def_1_u32() -> u32 { 1 }
fn def_true() -> bool { true }
fn def_place_mode() -> PuppetMode { PuppetMode::Place }

impl Default for TemplateParams {
    fn default() -> Self {
        Self {
            tpl: "head".into(),
            tag: String::new(),
            num: String::new(),
            head: String::new(),
            sub: String::new(),
            data: String::new(),
            col: HashMap::new(),
            bgm: "brand".into(),
            fx: FxParams::default(),
            btc: None,
            asset_id: None,
            style: "trifold".into(),
            dir: "horizontal".into(),
            speed: "normal".into(),
            crease: 65.0,
            depth: 45.0,
            shadow: 75.0,
            paper: "cream".into(),
            desk: "brand".into(),
            wrinkle: 70.0,
            paper_bg: "brand".into(),
            direction: "right".into(),
            paper_color: "cream".into(),
            color: "#000000".into(),
            easing: "smooth".into(),
            blur_max: 32.0,
            fit: Some(FitMode::Contain),
            grid_size: 16,
            stiffness: 2.2,
            show_mesh: true,
            show_pins: true,
            pin_speed: 1.0,
            pin_loop: false,
            auto_key: true,
            pins: Vec::new(),
            pin_nid: 1,
            sel_pin: None,
            puppet_mode: PuppetMode::Place,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Clip {
    pub id: u64,
    pub kind: ClipKind,
    pub name: String,
    pub track: i32,
    pub start: f64,
    pub dur: f64,
    pub trim: f64,
    pub src_dur: f64,
    pub tf: Transform2D,
    pub kf: BTreeMap<String, Vec<Keyframe>>,
    pub ease: Easing,
    #[serde(default)]
    pub fx: FxParams,
    #[serde(default)]
    pub btc: Option<BlurToClearConfig>,
    #[serde(default)]
    pub anim: Option<TemplateParams>,
    #[serde(default)]
    pub txt: Option<TextProps>,
    // Media fields
    #[serde(default)]
    pub asset_id: Option<u64>,
    #[serde(default)]
    pub media_path: Option<String>,
    #[serde(default = "def_cover")]
    pub fit: FitMode,
    #[serde(default)]
    pub dim: f64,
    #[serde(default = "def_1_f32")]
    pub vol: f32,
    #[serde(default)]
    pub mute: bool,
    #[serde(default)]
    pub fade_in: f64,
    #[serde(default)]
    pub fade_out: f64,
}

fn def_cover() -> FitMode { FitMode::Cover }
fn def_1_f32() -> f32 { 1.0 }

impl Clip {
    pub fn is_visual(&self) -> bool {
        self.kind != ClipKind::Audio
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CanvasBg {
    Deep,
    Ink,
    Black,
    Clear,
    Chroma,
}

impl CanvasBg {
    pub fn hex(self) -> Option<&'static str> {
        match self {
            Self::Deep => Some("#111113"),
            Self::Ink => Some("#0A0A0C"),
            Self::Black => Some("#000000"),
            Self::Chroma => Some("#00FF00"),
            Self::Clear => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub w: u32,
    pub h: u32,
    pub fps: u32,
    pub bg: CanvasBg,
    pub clips: Vec<Clip>,
    pub tracks: Vec<Track>,
    pub sel: Option<u64>,
    pub sels: Vec<u64>,
    pub pps: f64,
    pub nid: u64,
}

impl Default for Project {
    fn default() -> Self {
        Self {
            w: 1920,
            h: 1080,
            fps: 30,
            bg: CanvasBg::Deep,
            clips: Vec::new(),
            tracks: default_tracks(),
            sel: None,
            sels: Vec::new(),
            pps: 60.0,
            nid: 1,
        }
    }
}

impl Project {
    pub fn duration(&self) -> f64 {
        self.clips
            .iter()
            .fold(0.0_f64, |acc, c| acc.max(c.start + c.dur))
    }

    pub fn by_id(&self, id: u64) -> Option<&Clip> {
        self.clips.iter().find(|c| c.id == id)
    }

    pub fn by_id_mut(&mut self, id: u64) -> Option<&mut Clip> {
        self.clips.iter_mut().find(|c| c.id == id)
    }

    pub fn track_by_id(&self, id: i32) -> Option<&Track> {
        self.tracks.iter().find(|t| t.id == id)
    }

    pub fn track_index(&self, id: i32) -> Option<usize> {
        self.tracks.iter().position(|t| t.id == id)
    }

    pub fn visual_tracks(&self) -> Vec<&Track> {
        self.tracks.iter().filter(|t| t.kind == TrackKind::Visual).collect()
    }

    pub fn audio_tracks(&self) -> Vec<&Track> {
        self.tracks.iter().filter(|t| t.kind == TrackKind::Audio).collect()
    }

    pub fn add_visual_track(&mut self, name: Option<String>) -> i32 {
        let max_id = self.tracks.iter().map(|t| t.id).max().unwrap_or(0);
        let next_id = max_id + 1;
        let v_count = self.visual_tracks().len() + 1;
        self.tracks.insert(
            0,
            Track {
                id: next_id,
                name: name.unwrap_or_else(|| format!("Layer {} (Overlay)", v_count)),
                kind: TrackKind::Visual,
                vol: 1.0,
                mute: false,
                hide: false,
            },
        );
        next_id
    }

    pub fn add_audio_track(&mut self, name: Option<String>) -> i32 {
        let max_id = self.tracks.iter().map(|t| t.id).max().unwrap_or(0);
        let next_id = max_id + 1;
        let a_count = self.audio_tracks().len() + 1;
        self.tracks.push(Track {
            id: next_id,
            name: name.unwrap_or_else(|| format!("Audio {} (Music/SFX)", a_count)),
            kind: TrackKind::Audio,
            vol: 1.0,
            mute: false,
            hide: false,
        });
        next_id
    }

    pub fn find_available_track(&self, kind: TrackKind, start_t: f64, dur: f64, preferred_id: Option<i32>) -> i32 {
        let trks: Vec<&Track> = self.tracks.iter().filter(|t| t.kind == kind).collect();
        if trks.is_empty() {
            return 0;
        }
        if let Some(pid) = preferred_id {
            if let Some(pref) = trks.iter().find(|t| t.id == pid) {
                let blocked = self.clips.iter().any(|c| {
                    c.track == pref.id
                        && c.start < start_t + dur - 0.001
                        && c.start + c.dur > start_t + 0.001
                });
                if !blocked {
                    return pref.id;
                }
            }
        }
        for trk in &trks {
            let busy = self.clips.iter().any(|c| {
                c.track == trk.id
                    && c.start < start_t + dur - 0.001
                    && c.start + c.dur > start_t + 0.001
            });
            if !busy {
                return trk.id;
            }
        }
        preferred_id.unwrap_or(trks[0].id)
    }

    pub fn overlaps(&self, clip_id: u64, track: i32, start: f64, dur: f64) -> bool {
        self.clips.iter().any(|o| {
            o.id != clip_id
                && o.track == track
                && o.start < start + dur - 0.001
                && o.start + o.dur > start + 0.001
        })
    }

    pub fn free_start(&self, clip_id: u64, track: i32, mut start: f64, dur: f64) -> f64 {
        for _ in 0..50 {
            let mut moved = false;
            for o in &self.clips {
                if o.id != clip_id
                    && o.track == track
                    && o.start < start + dur - 0.001
                    && o.start + o.dur > start + 0.001
                {
                    start = o.start + o.dur;
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
        start
    }

    pub fn add_clip(&mut self, mut c: Clip) -> u64 {
        c.id = self.nid;
        self.nid += 1;
        c.start = self.free_start(c.id, c.track, c.start, c.dur);
        let id = c.id;
        self.clips.push(c);
        self.sel = Some(id);
        self.sels = vec![id];
        id
    }

    pub fn add_clip_exact(&mut self, mut c: Clip) -> u64 {
        c.id = self.nid;
        self.nid += 1;
        let id = c.id;
        self.clips.push(c);
        id
    }

    pub fn select(&mut self, id: Option<u64>) {
        match id {
            None => {
                self.sel = None;
                self.sels.clear();
            }
            Some(cid) => {
                self.sel = Some(cid);
                self.sels = vec![cid];
            }
        }
    }

    pub fn select_toggle(&mut self, id: u64) {
        if let Some(pos) = self.sels.iter().position(|&x| x == id) {
            self.sels.remove(pos);
            self.sel = self.sels.last().copied();
        } else {
            self.sels.push(id);
            self.sel = Some(id);
        }
    }

    pub fn select_range(&mut self, id: u64) {
        let cur = self.by_id(id).map(|c| (c.track, c.start, c.dur));
        let last = self.sel.and_then(|lid| self.by_id(lid).map(|c| (c.track, c.start, c.dur)));
        if let (Some((ct, cs, cd)), Some((lt, ls, ld))) = (cur, last) {
            if ct == lt {
                let t1 = cs.min(ls);
                let t2 = (cs + cd).max(ls + ld);
                for c in &self.clips {
                    if c.track == ct && c.start >= t1 - 0.01 && (c.start + c.dur) <= t2 + 0.01 {
                        if !self.sels.contains(&c.id) {
                            self.sels.push(c.id);
                        }
                    }
                }
                self.sel = Some(id);
                return;
            }
        }
        self.select(Some(id));
    }

    pub fn select_track(&mut self, track_id: i32) -> usize {
        let ids: Vec<u64> = self
            .clips
            .iter()
            .filter(|c| c.track == track_id)
            .map(|c| c.id)
            .collect();
        let n = ids.len();
        if n > 0 {
            self.sel = Some(ids[0]);
            self.sels = ids;
        }
        n
    }

    pub fn select_all(&mut self) -> usize {
        let ids: Vec<u64> = self.clips.iter().map(|c| c.id).collect();
        let n = ids.len();
        if n > 0 {
            self.sel = Some(ids[0]);
            self.sels = ids;
        }
        n
    }

    pub fn select_by_kind(&mut self, media_only: bool, text_only: bool) -> usize {
        let ids: Vec<u64> = self
            .clips
            .iter()
            .filter(|c| {
                if media_only {
                    c.kind == ClipKind::Image || c.kind == ClipKind::Video
                } else if text_only {
                    c.kind == ClipKind::Text
                } else {
                    true
                }
            })
            .map(|c| c.id)
            .collect();
        let n = ids.len();
        if n > 0 {
            self.sel = Some(ids[0]);
            self.sels = ids;
        }
        n
    }
}

/* ================= Easing & Keyframes ================= */

#[inline]
pub fn cl(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}

#[inline]
pub fn sg(t: f64, a: f64, b: f64) -> f64 {
    if (b - a).abs() < 1e-9 {
        if t >= b { 1.0 } else { 0.0 }
    } else {
        cl((t - a) / (b - a))
    }
}

#[inline]
pub fn eo(p: f64) -> f64 {
    1.0 - (1.0 - p).powi(3)
}

#[inline]
pub fn eio(p: f64) -> f64 {
    if p < 0.5 {
        4.0 * p * p * p
    } else {
        1.0 - (-2.0 * p + 2.0).powi(3) / 2.0
    }
}

#[inline]
pub fn ebk(p: f64) -> f64 {
    let c = 1.70158;
    1.0 + (c + 1.0) * (p - 1.0).powi(3) + c * (p - 1.0).powi(2)
}

pub fn get_prop_default(c: &Clip, prop: &str) -> f64 {
    if let Some(rest) = prop.strip_prefix("fx.") {
        let fx = c.anim.as_ref().map(|p| &p.fx).unwrap_or(&c.fx);
        return match rest {
            "blur" => fx.blur,
            "brightness" => fx.brightness,
            "contrast" => fx.contrast,
            "hue" => fx.hue,
            "saturate" => fx.saturate,
            _ => 0.0,
        };
    }
    if let Some(rest) = prop.strip_prefix("pin.") {
        let mut parts = rest.split('.');
        if let (Some(pid_s), Some(ax)) = (parts.next(), parts.next()) {
            if let Ok(pid) = pid_s.parse::<u32>() {
                if let Some(anim) = &c.anim {
                    if let Some(pin) = anim.pins.iter().find(|p| p.id == pid) {
                        return match ax {
                            "x" => pin.x,
                            "y" => pin.y,
                            "r" => pin.rot,
                            _ => 0.0,
                        };
                    }
                }
            }
        }
        return 0.0;
    }
    match prop {
        "x" => c.tf.x,
        "y" => c.tf.y,
        "s" => c.tf.s,
        "r" => c.tf.r,
        "o" => c.tf.o,
        _ => 0.0,
    }
}

pub fn eval_prop(c: &Clip, prop: &str, lt: f64) -> f64 {
    let Some(arr) = c.kf.get(prop) else {
        return get_prop_default(c, prop);
    };
    if arr.is_empty() {
        return get_prop_default(c, prop);
    }
    if lt <= arr[0].t {
        return arr[0].v;
    }
    for i in 1..arr.len() {
        if lt <= arr[i].t {
            let a = &arr[i - 1];
            let b = &arr[i];
            let dt = (b.t - a.t).abs();
            let mut f = if dt < 1e-9 { 1.0 } else { (lt - a.t) / (b.t - a.t) };
            let em = a.ease.unwrap_or(c.ease);
            f = match em {
                Easing::In => f * f,
                Easing::Out => 1.0 - (1.0 - f) * (1.0 - f),
                Easing::Lin => f,
                Easing::Smooth => eio(f),
            };
            return a.v + (b.v - a.v) * f;
        }
    }
    arr.last().unwrap().v
}

pub fn add_keyframe(c: &mut Clip, prop: &str, t: f64, v: f64, ease: Option<Easing>) {
    let arr = c.kf.entry(prop.to_string()).or_default();
    if let Some(existing) = arr.iter_mut().find(|k| (k.t - t).abs() < 0.02) {
        existing.v = v;
        if ease.is_some() {
            existing.ease = ease;
        }
    } else {
        arr.push(Keyframe { t, v, ease });
        arr.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
    }
}

pub fn remove_keyframe(c: &mut Clip, prop: &str, t: f64) -> bool {
    let mut removed = false;
    if let Some(arr) = c.kf.get_mut(prop) {
        if let Some(idx) = arr.iter().position(|k| (k.t - t).abs() < 0.03) {
            arr.remove(idx);
            removed = true;
        }
        if arr.is_empty() {
            c.kf.remove(prop);
        }
    }
    removed
}

pub fn set_prop_static(c: &mut Clip, prop: &str, val: f64) {
    if let Some(rest) = prop.strip_prefix("fx.") {
        if let Some(anim) = &mut c.anim {
            match rest {
                "blur" => anim.fx.blur = val,
                "brightness" => anim.fx.brightness = val,
                "contrast" => anim.fx.contrast = val,
                "hue" => anim.fx.hue = val,
                "saturate" => anim.fx.saturate = val,
                _ => {}
            }
        }
        match rest {
            "blur" => c.fx.blur = val,
            "brightness" => c.fx.brightness = val,
            "contrast" => c.fx.contrast = val,
            "hue" => c.fx.hue = val,
            "saturate" => c.fx.saturate = val,
            _ => {}
        }
        return;
    }
    match prop {
        "x" => c.tf.x = val,
        "y" => c.tf.y = val,
        "s" => c.tf.s = val,
        "r" => c.tf.r = val,
        "o" => c.tf.o = val,
        _ => {}
    }
}

#[derive(Debug, Clone, Copy)]
pub struct KfMeta {
    pub key: &'static str,
    pub label: &'static str,
    pub unit: &'static str,
    pub scale: f64,
    pub min: f64,
    pub max: f64,
}

pub const TF_PROPS: &[KfMeta] = &[
    KfMeta { key: "x", label: "Position X", unit: "%", scale: 1.0, min: -200.0, max: 200.0 },
    KfMeta { key: "y", label: "Position Y", unit: "%", scale: 1.0, min: -200.0, max: 200.0 },
    KfMeta { key: "s", label: "Scale", unit: "%", scale: 100.0, min: 1.0, max: 500.0 },
    KfMeta { key: "r", label: "Rotation", unit: "°", scale: 1.0, min: -360.0, max: 360.0 },
    KfMeta { key: "o", label: "Opacity", unit: "%", scale: 100.0, min: 0.0, max: 100.0 },
];

pub const FX_PROPS: &[KfMeta] = &[
    KfMeta { key: "fx.blur", label: "Blur", unit: "px", scale: 1.0, min: 0.0, max: 60.0 },
    KfMeta { key: "fx.brightness", label: "Brightness", unit: "%", scale: 1.0, min: 0.0, max: 200.0 },
    KfMeta { key: "fx.contrast", label: "Contrast", unit: "%", scale: 1.0, min: 0.0, max: 200.0 },
    KfMeta { key: "fx.hue", label: "Hue rotate", unit: "°", scale: 1.0, min: -180.0, max: 180.0 },
    KfMeta { key: "fx.saturate", label: "Saturate", unit: "%", scale: 1.0, min: 0.0, max: 300.0 },
];

pub fn parse_hex_color(hex: &str) -> [u8; 4] {
    let s = hex.trim().trim_start_matches('#');
    if s.len() == 6 {
        let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(0);
        let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(0);
        let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(0);
        [r, g, b, 255]
    } else if s.len() == 8 {
        let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(0);
        let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(0);
        let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(0);
        let a = u8::from_str_radix(&s[6..8], 16).unwrap_or(255);
        [r, g, b, a]
    } else {
        [17, 17, 19, 255]
    }
}

pub fn lum(hex: &str) -> f64 {
    let [r, g, b, _] = parse_hex_color(hex);
    (0.299 * r as f64 + 0.587 * g as f64 + 0.114 * b as f64) / 255.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keyframe_interpolation() {
        let mut clip = Clip {
            id: 1,
            kind: ClipKind::Image,
            name: "test".into(),
            track: 2,
            start: 0.0,
            dur: 4.0,
            trim: 0.0,
            src_dur: 4.0,
            tf: Transform2D::default(),
            kf: BTreeMap::new(),
            ease: Easing::Lin,
            fx: FxParams::default(),
            btc: None,
            anim: None,
            txt: None,
            asset_id: None,
            media_path: None,
            fit: FitMode::Cover,
            dim: 0.0,
            vol: 1.0,
            mute: false,
            fade_in: 0.0,
            fade_out: 0.0,
        };
        add_keyframe(&mut clip, "s", 0.0, 1.0, Some(Easing::Lin));
        add_keyframe(&mut clip, "s", 2.0, 1.2, Some(Easing::Lin));
        assert!((eval_prop(&clip, "s", -0.5) - 1.0).abs() < 1e-6);
        assert!((eval_prop(&clip, "s", 1.0) - 1.1).abs() < 1e-6);
        assert!((eval_prop(&clip, "s", 3.0) - 1.2).abs() < 1e-6);
    }

    #[test]
    fn test_free_start_and_overlaps() {
        let mut p = Project::default();
        let c1 = Clip {
            id: 0, kind: ClipKind::Text, name: "a".into(), track: 1,
            start: 0.0, dur: 2.0, trim: 0.0, src_dur: 2.0,
            tf: Transform2D::default(), kf: BTreeMap::new(), ease: Easing::Smooth,
            fx: FxParams::default(), btc: None, anim: None, txt: Some(TextProps::default()),
            asset_id: None, media_path: None, fit: FitMode::Cover, dim: 0.0,
            vol: 1.0, mute: false, fade_in: 0.0, fade_out: 0.0,
        };
        let mut c2 = c1.clone();
        c2.name = "b".into();
        c2.start = 1.0;
        p.add_clip(c1);
        let id2 = p.add_clip(c2);
        assert!((p.by_id(id2).unwrap().start - 2.0).abs() < 1e-6);
    }
}
