use std::sync::{Mutex, OnceLock};

use cosmic_text::{
    Attrs, Buffer as TextBuffer, Family, FontSystem, Metrics, Shaping, Style, SwashCache, Weight,
};
use tiny_skia::{Color, FillRule, Paint, Pixmap, Rect, Transform};

use crate::model::{
    eo, sg, Clip, TextAlign, TextInAnim, TextOutAnim, TextProps, TextStyle,
};

pub static FONT_ENGINE: OnceLock<Mutex<FontEngine>> = OnceLock::new();

pub struct FontEngine {
    pub font_system: FontSystem,
    pub swash_cache: SwashCache,
}

impl FontEngine {
    pub fn global() -> &'static Mutex<FontEngine> {
        FONT_ENGINE.get_or_init(|| {
            let mut fs = FontSystem::new();
            // Load bundled Archivo static fonts so expanded/semi-expanded weights match identically on every Mac
            let bundled: &[&[u8]] = &[
                include_bytes!("../assets/fonts/Archivo_Expanded-Black.ttf"),
                include_bytes!("../assets/fonts/Archivo_Expanded-Bold.ttf"),
                include_bytes!("../assets/fonts/Archivo_Expanded-Regular.ttf"),
                include_bytes!("../assets/fonts/Archivo_SemiExpanded-ExtraBold.ttf"),
                include_bytes!("../assets/fonts/Archivo_SemiExpanded-Bold.ttf"),
                include_bytes!("../assets/fonts/Archivo_SemiExpanded-Regular.ttf"),
                include_bytes!("../assets/fonts/Archivo-Black.ttf"),
                include_bytes!("../assets/fonts/Archivo-Italic.ttf"),
            ];
            for bytes in bundled {
                fs.db_mut().load_font_data(bytes.to_vec());
            }
            // Load macOS system Georgia & Supplemental fonts if present
            let sys_paths = [
                "/System/Library/Fonts/Supplemental/Georgia.ttf",
                "/System/Library/Fonts/Supplemental/Georgia Bold.ttf",
                "/System/Library/Fonts/Supplemental/Georgia Italic.ttf",
                "/System/Library/Fonts/Supplemental/Georgia Bold Italic.ttf",
            ];
            for p in sys_paths {
                if let Ok(data) = std::fs::read(p) {
                    fs.db_mut().load_font_data(data);
                }
            }
            Mutex::new(Self {
                font_system: fs,
                swash_cache: SwashCache::new(),
            })
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontVoice {
    ArchivoExpanded,
    ArchivoSemiExpanded,
    Archivo,
    Serif,
}

#[derive(Debug, Clone, Copy)]
pub struct FontSpec {
    pub voice: FontVoice,
    pub weight: u16,
    pub italic: bool,
    pub size: f32,
    pub letter_spacing: f32, // in px
}

impl FontSpec {
    pub fn archivo(weight: u16, size: f32, letter_spacing: f32) -> Self {
        let voice = if weight >= 900 {
            FontVoice::ArchivoExpanded
        } else if weight >= 800 {
            FontVoice::ArchivoSemiExpanded
        } else {
            FontVoice::Archivo
        };
        Self {
            voice,
            weight,
            italic: false,
            size: size.max(1.0),
            letter_spacing,
        }
    }

    pub fn serif(weight: u16, italic: bool, size: f32, letter_spacing: f32) -> Self {
        Self {
            voice: FontVoice::Serif,
            weight,
            italic,
            size: size.max(1.0),
            letter_spacing,
        }
    }

    fn attrs(&self) -> Attrs<'_> {
        let family = match self.voice {
            FontVoice::ArchivoExpanded => Family::Name("Archivo Expanded"),
            FontVoice::ArchivoSemiExpanded => Family::Name("Archivo SemiExpanded"),
            FontVoice::Archivo => Family::Name("Archivo"),
            FontVoice::Serif => Family::Name("Georgia"),
        };
        let style = if self.italic {
            Style::Italic
        } else {
            Style::Normal
        };
        Attrs::new()
            .family(family)
            .weight(Weight(self.weight))
            .style(style)
    }
}

/// Measure text width with optional extra letter spacing (px per glyph boundary).
pub fn measure_text(text: &str, font: FontSpec) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let mut eng = FontEngine::global().lock().unwrap();
    let metrics = Metrics::new(font.size, font.size * 1.2);
    let mut buf = TextBuffer::new(&mut eng.font_system, metrics);
    {
        let mut b = buf.borrow_with(&mut eng.font_system);
        b.set_size(None, None);
        b.set_text(text, font.attrs(), Shaping::Advanced);
        b.shape_until_scroll(true);
    }
    let mut w = 0.0_f32;
    let mut glyph_count = 0usize;
    for run in buf.layout_runs() {
        w = w.max(run.line_w);
        glyph_count += run.glyphs.len();
    }
    if glyph_count > 1 && font.letter_spacing.abs() > 0.01 {
        w += (glyph_count - 1) as f32 * font.letter_spacing;
    }
    w.max(0.0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy)]
pub struct TextDrawOpts {
    pub align: Align,
    pub alpha: f32,
    pub shadow: bool,
}

impl Default for TextDrawOpts {
    fn default() -> Self {
        Self {
            align: Align::Left,
            alpha: 1.0,
            shadow: false,
        }
    }
}

/// Draw a string at baseline `(x, y)` onto a `Pixmap`.
pub fn draw_text(
    pm: &mut Pixmap,
    text: &str,
    x: f32,
    y: f32,
    font: FontSpec,
    rgba: [u8; 4],
    opts: TextDrawOpts,
) {
    if text.is_empty() || opts.alpha <= 0.001 || rgba[3] == 0 {
        return;
    }
    let width = measure_text(text, font);
    let draw_x = match opts.align {
        Align::Left => x,
        Align::Center => x - width * 0.5,
        Align::Right => x - width,
    };

    let mut eng = FontEngine::global().lock().unwrap();
    let FontEngine {
        font_system,
        swash_cache,
    } = &mut *eng;

    let metrics = Metrics::new(font.size, font.size * 1.2);
    let mut buf = TextBuffer::new(font_system, metrics);
    {
        let mut b = buf.borrow_with(font_system);
        b.set_size(None, None);
        b.set_text(text, font.attrs(), Shaping::Advanced);
        b.shape_until_scroll(true);
    }

    let pm_w = pm.width() as i32;
    let pm_h = pm.height() as i32;
    let alpha_mul = opts.alpha.clamp(0.0, 1.0) * (rgba[3] as f32 / 255.0);

    // Optional soft drop shadow pass
    if opts.shadow {
        let mut acc_ls = 0.0_f32;
        for run in buf.layout_runs() {
            for (gi, glyph) in run.glyphs.iter().enumerate() {
                if gi > 0 {
                    acc_ls += font.letter_spacing;
                }
                let phys = glyph.physical((draw_x + acc_ls + 2.0, y + 3.0), 1.0);
                swash_cache.with_pixels(
                    font_system,
                    phys.cache_key,
                    cosmic_text::Color::rgba(0, 0, 0, 255),
                    |gx, gy, color| {
                        let a = (color.a() as f32 / 255.0) * alpha_mul * 0.55;
                    if a <= 0.002 {
                        return;
                    }
                    let px = phys.x + gx;
                    let py = phys.y + gy;
                    if px >= 0 && px < pm_w && py >= 0 && py < pm_h {
                        blend_pixel(pm, px as u32, py as u32, [0, 0, 0], a);
                    }
                });
            }
        }
    }

    let mut acc_ls = 0.0_f32;
    for run in buf.layout_runs() {
        for (gi, glyph) in run.glyphs.iter().enumerate() {
            if gi > 0 {
                acc_ls += font.letter_spacing;
            }
            let phys = glyph.physical((draw_x + acc_ls, y), 1.0);
            swash_cache.with_pixels(
                font_system,
                phys.cache_key,
                cosmic_text::Color::rgba(rgba[0], rgba[1], rgba[2], rgba[3]),
                |gx, gy, color| {
                    let a = (color.a() as f32 / 255.0) * alpha_mul;
                if a <= 0.002 {
                    return;
                }
                let px = phys.x + gx;
                let py = phys.y + gy;
                if px >= 0 && px < pm_w && py >= 0 && py < pm_h {
                    blend_pixel(pm, px as u32, py as u32, [rgba[0], rgba[1], rgba[2]], a);
                }
            });
        }
    }
}

#[inline]
fn blend_pixel(pm: &mut Pixmap, x: u32, y: u32, rgb: [u8; 3], alpha: f32) {
    let idx = ((y * pm.width() + x) * 4) as usize;
    let data = pm.data_mut();
    let sa = alpha.clamp(0.0, 1.0);
    let inv = 1.0 - sa;
    // tiny-skia Pixmap uses premultiplied RGBA
    let sr = (rgb[0] as f32 * sa) as f32;
    let sg = (rgb[1] as f32 * sa) as f32;
    let sb = (rgb[2] as f32 * sa) as f32;

    let dr = data[idx] as f32;
    let dg = data[idx + 1] as f32;
    let db = data[idx + 2] as f32;
    let da = data[idx + 3] as f32;

    data[idx] = (sr + dr * inv).round().clamp(0.0, 255.0) as u8;
    data[idx + 1] = (sg + dg * inv).round().clamp(0.0, 255.0) as u8;
    data[idx + 2] = (sb + db * inv).round().clamp(0.0, 255.0) as u8;
    data[idx + 3] = (sa * 255.0 + da * inv).round().clamp(0.0, 255.0) as u8;
}

/* ================= Tokenizers & Block Layout ================= */

#[derive(Debug, Clone)]
pub struct Token {
    pub w: String,
    pub h: bool, // highlighted (*stars*)
    pub g: bool, // glued to previous word (no space)
    pub tw: f32, // measured width
}

pub fn toks(t: &str, up: bool) -> Vec<Token> {
    let mut out = Vec::new();
    let mut h = false;
    let mut pw = true;
    for part in t.split('*') {
        let g = !pw && !part.is_empty() && !part.starts_with(char::is_whitespace);
        for (j, raw_w) in part.split_whitespace().enumerate() {
            let w = if up {
                raw_w.to_uppercase()
            } else {
                raw_w.to_string()
            };
            out.push(Token {
                w,
                h,
                g: j == 0 && g,
                tw: 0.0,
            });
        }
        if !part.is_empty() {
            pw = part.ends_with(char::is_whitespace);
        }
        h = !h;
    }
    out
}

pub fn wrap_tokens(mut tokens: Vec<Token>, max_w: f32, font: FontSpec) -> (Vec<Vec<Token>>, f32) {
    let sp = measure_text(" ", font);
    let mut lines: Vec<Vec<Token>> = Vec::new();
    let mut cur: Vec<Token> = Vec::new();
    let mut w = 0.0_f32;
    for mut k in tokens.drain(..) {
        k.tw = measure_text(&k.w, font);
        let mut gap = if !cur.is_empty() && !k.g { sp } else { 0.0 };
        if !cur.is_empty() && !k.g && w + gap + k.tw > max_w {
            lines.push(cur);
            cur = Vec::new();
            w = 0.0;
            gap = 0.0;
        }
        w += gap + k.tw;
        cur.push(k);
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    (lines, sp)
}

#[derive(Debug, Clone)]
pub struct TextBlock {
    pub lines: Vec<Vec<Token>>,
    pub size: f32,
    pub lh: f32,
    pub sp: f32,
    pub serif: bool,
    pub weight: u16,
    pub ls: f32,
    pub total_h: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct BlockOpts {
    pub w: f32,
    pub h: f32,
    pub s0: f32,
    pub s1: f32,
    pub serif: bool,
    pub weight: u16,
    pub lh: f32,
    pub sp: f32,
    pub up: bool,
}

impl Default for BlockOpts {
    fn default() -> Self {
        Self {
            w: 1536.0,
            h: 648.0,
            s0: 150.0,
            s1: 34.0,
            serif: false,
            weight: 900,
            lh: 0.98,
            sp: -0.035,
            up: true,
        }
    }
}

pub fn block_layout(text: &str, opts: BlockOpts) -> TextBlock {
    let mut s = opts.s0.max(opts.s1);
    let mut best_lines;
    let mut best_sp;
    loop {
        let font = if opts.serif {
            FontSpec::serif(opts.weight, false, s, opts.sp * s)
        } else {
            FontSpec::archivo(opts.weight, s, opts.sp * s)
        };
        let tks = toks(text, opts.up);
        let (lines, sp) = wrap_tokens(tks, opts.w, font);
        let th = lines.len() as f32 * s * opts.lh;
        best_lines = lines;
        best_sp = sp;
        if th <= opts.h || s <= opts.s1 {
            break;
        }
        s = (s - 2.0).max(opts.s1);
    }
    let total_h = best_lines.len() as f32 * s * opts.lh;
    TextBlock {
        lines: best_lines,
        size: s,
        lh: opts.lh,
        sp: best_sp,
        serif: opts.serif,
        weight: opts.weight,
        ls: opts.sp * s,
        total_h,
    }
}

pub fn draw_lines_block<F>(
    pm: &mut Pixmap,
    b: &TextBlock,
    x: f32,
    y: f32,
    col: [u8; 4],
    hl: [u8; 4],
    align: Align,
    w_canvas: f32,
    u: f32,
    line_state: F,
) where
    F: Fn(usize, usize) -> (f32, f32), // (alpha, dy)
{
    let n_lines = b.lines.len();
    let font = if b.serif {
        FontSpec::serif(b.weight, false, b.size, b.ls)
    } else {
        FontSpec::archivo(b.weight, b.size, b.ls)
    };

    for (li, line) in b.lines.iter().enumerate() {
        let (alpha, dy) = line_state(li, n_lines);
        if alpha <= 0.001 {
            continue;
        }
        let mut tw = 0.0_f32;
        for (j, k) in line.iter().enumerate() {
            tw += k.tw + if j > 0 && !k.g { b.sp } else { 0.0 };
        }
        let mx = (w_canvas - 80.0 * u).max(10.0);
        let sc = if tw > mx && tw > 0.0 { mx / tw } else { 1.0 };
        let top = y + li as f32 * b.size * b.lh;
        let px_start = match align {
            Align::Center => x - tw * sc * 0.5,
            Align::Left => x,
            Align::Right => x - tw * sc,
        };

        // Clip to line band so rise-from-below stays masked cleanly
        let clip_rect = Rect::from_xywh(
            (px_start - 40.0).max(0.0),
            top.max(0.0),
            (tw * sc + 80.0).min(pm.width() as f32),
            (b.size * b.lh * 1.04).max(1.0),
        );
        let mut mask = if let Some(cr) = clip_rect {
            let mut m = tiny_skia::Mask::new(pm.width(), pm.height()).unwrap();
            let mut pb = tiny_skia::PathBuilder::new();
            pb.push_rect(cr);
            if let Some(path) = pb.finish() {
                m.fill_path(&path, FillRule::Winding, false, Transform::identity());
            }
            Some(m)
        } else {
            None
        };

        // Render line onto temporary buffer or directly clipped
        let line_font = FontSpec {
            size: font.size * sc,
            letter_spacing: font.letter_spacing * sc,
            ..font
        };
        let line_sp = b.sp * sc;
        let base_y = top + b.size * 0.82 * sc + dy;

        if let Some(ref mut m) = mask {
            let mut tmp = Pixmap::new(pm.width(), pm.height()).unwrap();
            let mut cx = px_start;
            for (j, k) in line.iter().enumerate() {
                if j > 0 && !k.g {
                    cx += line_sp;
                }
                let c_rgb = if k.h { hl } else { col };
                draw_text(
                    &mut tmp,
                    &k.w,
                    cx,
                    base_y,
                    line_font,
                    c_rgb,
                    TextDrawOpts {
                        align: Align::Left,
                        alpha,
                        shadow: false,
                    },
                );
                cx += k.tw * sc;
            }
            pm.draw_pixmap(
                0,
                0,
                tmp.as_ref(),
                &tiny_skia::PixmapPaint::default(),
                Transform::identity(),
                Some(m),
            );
        }
    }
}

/// Draw sweeping highlighter bars behind `*starred*` phrases (for Newspaper templates).
pub fn draw_hl_text<F>(
    pm: &mut Pixmap,
    b: &TextBlock,
    x: f32,
    y: f32,
    t: f64,
    t0: f64,
    dur: f64,
    col: [u8; 4],
    hc: [u8; 4],
    u: f32,
    line_state: F,
) where
    F: Fn(usize) -> (f32, f32),
{
    let font = if b.serif {
        FontSpec::serif(b.weight, false, b.size, b.ls)
    } else {
        FontSpec::archivo(b.weight, b.size, b.ls)
    };
    let mut run_idx = 0usize;

    for (li, line) in b.lines.iter().enumerate() {
        let top = y + li as f32 * b.size * b.lh;
        let (alpha, dy) = line_state(li);
        let mut px = x;
        let mut xs = Vec::with_capacity(line.len());
        for (j, k) in line.iter().enumerate() {
            if j > 0 && !k.g {
                px += b.sp;
            }
            xs.push(px);
            px += k.tw;
        }

        // Sweep highlighter polygons
        let mut i = 0usize;
        while i < line.len() {
            if !line[i].h {
                i += 1;
                continue;
            }
            let mut j = i;
            while j + 1 < line.len() && line[j + 1].h {
                j += 1;
            }
            let x0 = xs[i] - 9.0 * u;
            let x1 = xs[j] + line[j].tw + 9.0 * u;
            let s = t0 + run_idx as f64 * dur * 1.15;
            let p = eo(sg(t, s, s + dur)) as f32;
            let w = (x1 - x0) * p;
            run_idx += 1;
            if p > 0.0 {
                let mut pb = tiny_skia::PathBuilder::new();
                pb.move_to(x0 + 5.0 * u, top + b.size * 0.02);
                pb.line_to(x0 + w, top + b.size * 0.02 + 2.0 * u);
                pb.line_to(x0 + w + 6.0 * u * (p * 4.0).min(1.0), top + b.size * 1.06);
                pb.line_to(x0, top + b.size * 1.06 - 2.0 * u);
                pb.close();
                if let Some(path) = pb.finish() {
                    let mut paint = Paint::default();
                    paint.set_color(Color::from_rgba8(hc[0], hc[1], hc[2], hc[3]));
                    paint.anti_alias = true;
                    pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
                }
            }
            i = j + 1;
        }

        for (j, k) in line.iter().enumerate() {
            draw_text(
                pm,
                &k.w,
                xs[j],
                top + b.size * 0.82 + dy,
                font,
                col,
                TextDrawOpts {
                    align: Align::Left,
                    alpha,
                    shadow: false,
                },
            );
        }
    }
}

/* ================= Story Captions ================= */

#[derive(Debug, Clone)]
pub struct CapWord {
    pub w: String,
    pub ac: bool, // *accent*
    pub it: bool, // _italic_
}

pub fn cap_tok(s: &str) -> Vec<CapWord> {
    let mut out = Vec::new();
    let mut ac = false;
    let mut it = false;
    for raw in s.split_whitespace() {
        let a0 = ac;
        let i0 = it;
        let mut cur = String::new();
        for ch in raw.chars() {
            if ch == '*' {
                ac = !ac;
            } else if ch == '_' {
                it = !it;
            } else {
                cur.push(ch);
            }
        }
        if !cur.is_empty() {
            out.push(CapWord {
                w: cur,
                ac: a0 || raw.contains('*'),
                it: i0 || raw.contains('_'),
            });
        }
    }
    out
}

fn cap_font(wd: &CapWord, sz: f32) -> FontSpec {
    if wd.it {
        FontSpec::serif(400, true, sz * 1.14, 0.0)
    } else {
        FontSpec::archivo(800, sz, -0.045 * sz)
    }
}

pub fn draw_text_clip(pm: &mut Pixmap, clip: &Clip, lt: f64, w: f32, h: f32, u: f32) {
    let Some(o) = &clip.txt else { return };
    if o.style == TextStyle::Caption {
        draw_caption(pm, o, clip.dur, lt, w, h, u);
    } else {
        draw_text0(pm, o, clip.dur, lt, w, h, u);
    }
}

fn draw_text0(pm: &mut Pixmap, o: &TextProps, dur: f64, lt: f64, w: f32, h: f32, u: f32) {
    let serif = o.style == TextStyle::Serif;
    let sz = (o.size as f32 / 100.0) * w.min(h);
    let wt = if serif {
        500
    } else if o.style == TextStyle::Label {
        800
    } else {
        900
    };
    let up = !serif && o.style != TextStyle::Label;
    let sp = if serif {
        0.0
    } else if o.style == TextStyle::Label {
        0.0
    } else {
        -0.035
    };
    let lh = if serif {
        1.28
    } else if o.style == TextStyle::Label {
        1.15
    } else {
        0.98
    };
    let b = block_layout(
        &o.text,
        BlockOpts {
            w: w * 0.84,
            h: h * 0.85,
            s0: sz,
            s1: (10.0 * u).max(sz * 0.3),
            serif,
            weight: wt,
            lh,
            sp,
            up,
        },
    );
    let y0 = (h - b.total_h) * 0.5;
    let align = if o.align == TextAlign::Left {
        Align::Left
    } else {
        Align::Center
    };
    let x0 = if align == Align::Center { w * 0.5 } else { w * 0.08 };
    let q = sg(lt, dur - 0.5, dur) as f32;
    let oa = if o.out_anim == TextOutAnim::Fade {
        1.0 - q
    } else {
        1.0
    };
    let col = crate::model::parse_hex_color(&o.color);
    let hl = crate::model::parse_hex_color(&o.hl);

    if o.in_anim == TextInAnim::Words {
        let font = if b.serif {
            FontSpec::serif(b.weight, false, b.size, b.ls)
        } else {
            FontSpec::archivo(b.weight, b.size, b.ls)
        };
        let mut idx = 0usize;
        for (li, line) in b.lines.iter().enumerate() {
            let mut tw = 0.0_f32;
            for (j, k) in line.iter().enumerate() {
                tw += k.tw + if j > 0 && !k.g { b.sp } else { 0.0 };
            }
            let mut px = if align == Align::Center { x0 - tw * 0.5 } else { x0 };
            let by = y0 + li as f32 * b.size * b.lh + b.size * 0.82;
            for (j, k) in line.iter().enumerate() {
                if j > 0 && !k.g {
                    px += b.sp;
                }
                let p = eo(sg(lt, idx as f64 * 0.14, idx as f64 * 0.14 + 0.4)) as f32;
                idx += 1;
                draw_text(
                    pm,
                    &k.w,
                    px,
                    by + (1.0 - p) * 14.0 * u,
                    font,
                    if k.h { hl } else { col },
                    TextDrawOpts {
                        align: Align::Left,
                        alpha: p * oa,
                        shadow: false,
                    },
                );
                px += k.tw;
            }
        }
        return;
    }

    draw_lines_block(pm, &b, x0, y0, col, hl, align, w, u, |i, _| {
        let p = if o.in_anim == TextInAnim::None {
            1.0
        } else {
            eo(sg(lt, i as f64 * 0.12, i as f64 * 0.12 + 0.6)) as f32
        };
        if o.in_anim == TextInAnim::Rise {
            (oa, (1.0 - p) * b.size * 1.05)
        } else {
            (p * oa, 0.0)
        }
    });
}

fn draw_caption(pm: &mut Pixmap, o: &TextProps, dur: f64, lt: f64, w: f32, h: f32, _u: f32) {
    let sz = (o.size as f32 / 100.0) * w.min(h);
    let step = if o.step > 0.0 { o.step } else { 0.22 };
    let t0 = o.delay;
    let src = if o.upper {
        o.text.to_uppercase()
    } else {
        o.text.clone()
    };
    let words = cap_tok(&src);
    if words.is_empty() {
        return;
    }
    let build = matches!(o.in_anim, TextInAnim::Build | TextInAnim::Words);
    let q = sg(lt, dur - 0.2, dur) as f32;
    let out_a = if o.out_anim == TextOutAnim::Fade {
        1.0 - 0.65 * q
    } else {
        1.0
    };

    let vis = if build {
        words
            .iter()
            .enumerate()
            .filter(|(i, _)| lt >= t0 + *i as f64 * step)
            .count()
    } else {
        words.len()
    };
    if vis == 0 {
        return;
    }

    let list = &words[..vis];
    let sp = sz * 0.24;
    let max_w = w * 0.82;
    let wv: Vec<f32> = list.iter().map(|wd| measure_text(&wd.w, cap_font(wd, sz))).collect();

    let mut lines: Vec<Vec<usize>> = Vec::new();
    let mut cur: Vec<usize> = Vec::new();
    let mut cw = 0.0_f32;
    for (i, &wi) in wv.iter().enumerate() {
        let add = wi + if !cur.is_empty() { sp } else { 0.0 };
        if !cur.is_empty() && cw + add > max_w {
            lines.push(cur);
            cur = Vec::new();
            cw = 0.0;
            cw += wi;
            cur.push(i);
        } else {
            cur.push(i);
            cw += add;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }

    let lh = sz * 1.14;
    let y0 = h * 0.5 - (lines.len() as f32 * lh) * 0.5;
    let fade_all = if o.in_anim == TextInAnim::None {
        1.0
    } else {
        eo(sg(lt, t0, t0 + 0.25)) as f32
    };
    let col = crate::model::parse_hex_color(&o.color);
    let hl = crate::model::parse_hex_color(&o.hl);

    for (li, ln) in lines.iter().enumerate() {
        let mut tw = 0.0_f32;
        for (k, &idx) in ln.iter().enumerate() {
            tw += wv[idx] + if k > 0 { sp } else { 0.0 };
        }
        let mut px = w * 0.5 - tw * 0.5;
        let by = y0 + li as f32 * lh + sz * 0.82;
        for (k, &idx) in ln.iter().enumerate() {
            if k > 0 {
                px += sp;
            }
            let wd = &list[idx];
            let p = if build {
                eo(sg(lt, t0 + idx as f64 * step, t0 + idx as f64 * step + 0.2)) as f32
            } else {
                fade_all
            };
            if p > 0.001 {
                let sc = 1.07 - 0.07 * p;
                let f = cap_font(wd, sz * sc);
                let cx = px + wv[idx] * 0.5;
                let w_scaled = wv[idx] * sc;
                draw_text(
                    pm,
                    &wd.w,
                    cx - w_scaled * 0.5,
                    by,
                    f,
                    if wd.ac { hl } else { col },
                    TextDrawOpts {
                        align: Align::Left,
                        alpha: p * out_a,
                        shadow: true,
                    },
                );
            }
            px += wv[idx];
        }
    }
}
