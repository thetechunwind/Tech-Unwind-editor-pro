pub mod puppet;
pub mod scenes_core;
pub mod scenes_editorial;
pub mod scenes_paper;

use tiny_skia::{
    Color, FillRule, FilterQuality, GradientStop, LineCap, LineJoin, LinearGradient, Paint,
    Path, PathBuilder, Pixmap, PixmapPaint, Point, RadialGradient, Rect, SpreadMode, Stroke,
    StrokeDash, Transform,
};

use crate::media::{video_frame_at, AssetStore, DecodedImage};
use crate::model::{
    brand, eval_prop, lum, parse_hex_color, sg, CanvasBg, Clip, ClipKind, FitMode,
    FxParams, Project, TemplateParams, ThemeColors, ebk, eio, eo,
};
use crate::templates::theme_colors;
use crate::text::{draw_text, draw_text_clip, Align, FontSpec, TextDrawOpts};

pub struct RenderCtx<'a> {
    pub pm: &'a mut Pixmap,
    pub w: f32,
    pub h: f32,
    pub u: f32,
    pub p: &'a TemplateParams,
    pub theme: ThemeColors,
    pub assets: &'a AssetStore,
    pub prj: &'a Project,
    pub clip: Option<&'a Clip>,
}

pub fn color_u8(rgba: [u8; 4], alpha_mul: f32) -> Color {
    let a = ((rgba[3] as f32 / 255.0) * alpha_mul).clamp(0.0, 1.0);
    Color::from_rgba8(rgba[0], rgba[1], rgba[2], (a * 255.0).round() as u8)
}

pub fn hex_color(hex: &str, alpha_mul: f32) -> Color {
    color_u8(parse_hex_color(hex), alpha_mul)
}

pub fn hex_rgba_alpha(hex: &str, alpha_mul: f32) -> [u8; 4] {
    let mut c = parse_hex_color(hex);
    c[3] = ((c[3] as f32 / 255.0) * alpha_mul.clamp(0.0, 1.0) * 255.0).round() as u8;
    c
}

pub fn mix_hex(a: &str, b: &str, f: f64) -> [u8; 4] {
    let f = f.clamp(0.0, 1.0);
    let ca = parse_hex_color(a);
    let cb = parse_hex_color(b);
    [
        (ca[0] as f64 * (1.0 - f) + cb[0] as f64 * f).round() as u8,
        (ca[1] as f64 * (1.0 - f) + cb[1] as f64 * f).round() as u8,
        (ca[2] as f64 * (1.0 - f) + cb[2] as f64 * f).round() as u8,
        255,
    ]
}

pub fn fill_bg_mode(pm: &mut Pixmap, mode: CanvasBg) {
    if let Some(hex) = mode.hex() {
        let [r, g, b, a] = parse_hex_color(hex);
        pm.fill(Color::from_rgba8(r, g, b, a));
    }
}

pub fn fill_rect_rgba(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, rgba: [u8; 4], alpha: f32) {
    if w <= 0.0 || h <= 0.0 || alpha <= 0.001 {
        return;
    }
    let Some(r) = Rect::from_xywh(x, y, w, h) else { return };
    let mut paint = Paint::default();
    paint.set_color(color_u8(rgba, alpha));
    pm.fill_rect(r, &paint, Transform::identity(), None);
}

pub fn round_rect_path(x: f32, y: f32, w: f32, h: f32, rad: f32) -> Option<Path> {
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let r = rad.max(0.0).min(w * 0.5).min(h * 0.5);
    if r < 0.1 {
        let mut pb = PathBuilder::new();
        pb.push_rect(Rect::from_xywh(x, y, w, h)?);
        return pb.finish();
    }
    let k = 0.55228475 * r;
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
    pb.finish()
}

pub fn fill_round_rect(
    pm: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    rad: f32,
    rgba: [u8; 4],
    alpha: f32,
    xf: Transform,
) {
    if alpha <= 0.001 {
        return;
    }
    let Some(path) = round_rect_path(x, y, w, h, rad) else { return };
    let mut paint = Paint::default();
    paint.set_color(color_u8(rgba, alpha));
    paint.anti_alias = true;
    pm.fill_path(&path, &paint, FillRule::Winding, xf, None);
}

pub fn stroke_round_rect(
    pm: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    rad: f32,
    rgba: [u8; 4],
    alpha: f32,
    lw: f32,
    xf: Transform,
) {
    if alpha <= 0.001 || lw <= 0.0 {
        return;
    }
    let Some(path) = round_rect_path(x, y, w, h, rad) else { return };
    let mut paint = Paint::default();
    paint.set_color(color_u8(rgba, alpha));
    paint.anti_alias = true;
    let stroke = Stroke {
        width: lw,
        ..Default::default()
    };
    pm.stroke_path(&path, &paint, &stroke, xf, None);
}

pub fn fill_circle(pm: &mut Pixmap, cx: f32, cy: f32, r: f32, rgba: [u8; 4], alpha: f32) {
    if r <= 0.05 || alpha <= 0.001 {
        return;
    }
    let Some(path) = PathBuilder::from_circle(cx, cy, r) else { return };
    let mut paint = Paint::default();
    paint.set_color(color_u8(rgba, alpha));
    paint.anti_alias = true;
    pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
}

pub fn stroke_arc(
    pm: &mut Pixmap,
    cx: f32,
    cy: f32,
    r: f32,
    start_rad: f32,
    end_rad: f32,
    rgba: [u8; 4],
    alpha: f32,
    lw: f32,
    dash: Option<(f32, f32, f32)>, // (on, off, offset)
    round_cap: bool,
) {
    if r <= 0.1 || alpha <= 0.001 || (end_rad - start_rad).abs() < 1e-4 {
        return;
    }
    let sweep = end_rad - start_rad;
    let steps = ((sweep.abs() / (std::f32::consts::PI / 18.0)).ceil() as usize).max(8);
    let mut pb = PathBuilder::new();
    for i in 0..=steps {
        let a = start_rad + sweep * (i as f32 / steps as f32);
        let px = cx + a.cos() * r;
        let py = cy + a.sin() * r;
        if i == 0 {
            pb.move_to(px, py);
        } else {
            pb.line_to(px, py);
        }
    }
    if (sweep.abs() - std::f32::consts::TAU).abs() < 0.05 {
        pb.close();
    }
    let Some(path) = pb.finish() else { return };
    let mut paint = Paint::default();
    paint.set_color(color_u8(rgba, alpha));
    paint.anti_alias = true;
    let mut stroke = Stroke {
        width: lw,
        line_cap: if round_cap { LineCap::Round } else { LineCap::Butt },
        line_join: LineJoin::Round,
        ..Default::default()
    };
    if let Some((on, off, offst)) = dash {
        stroke.dash = StrokeDash::new(vec![on.max(0.1), off.max(0.1)], offst);
    }
    pm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
}

pub fn fill_ellipse(
    pm: &mut Pixmap,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    rgba: [u8; 4],
    alpha: f32,
) {
    if rx <= 0.1 || ry <= 0.1 || alpha <= 0.001 {
        return;
    }
    let Some(r) = Rect::from_xywh(cx - rx, cy - ry, rx * 2.0, ry * 2.0) else { return };
    let Some(path) = PathBuilder::from_oval(r) else { return };
    let mut paint = Paint::default();
    paint.set_color(color_u8(rgba, alpha));
    paint.anti_alias = true;
    pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
}

/// Tech Unwind signature mark (rounded square tile + U-knot path + crossbar + floating dot).
pub fn draw_mark(
    pm: &mut Pixmap,
    x: f32,
    y: f32,
    z: f32,
    bg: Option<[u8; 4]>,
    fg: [u8; 4],
    p: f64,
    alpha: f32,
) {
    if z <= 0.5 || alpha <= 0.001 {
        return;
    }
    let k = z / 100.0;
    let xf = Transform::from_scale(k, k).post_translate(x, y - 2.0 * k);

    if let Some(bgc) = bg {
        // Rounded rect M0,24 ... 100x100 with radius 22
        if let Some(bg_path) = round_rect_path(0.0, 2.0, 100.0, 100.0, 22.0) {
            let mut paint = Paint::default();
            paint.set_color(color_u8(bgc, alpha));
            paint.anti_alias = true;
            pm.fill_path(&bg_path, &paint, FillRule::Winding, xf, None);
        }
    }

    // U-path: M49,26 L31,26 L31,58 A19,19 0 0 0 69,58 L69,46
    let mut pb_u = PathBuilder::new();
    pb_u.move_to(49.0, 26.0);
    pb_u.line_to(31.0, 26.0);
    pb_u.line_to(31.0, 58.0);
    // Approximate semicircle from (31,58) -> (50,77) -> (69,58) with radius 19
    let c = 19.0 * 0.55228475;
    pb_u.cubic_to(31.0, 58.0 + c, 50.0 - c, 77.0, 50.0, 77.0);
    pb_u.cubic_to(50.0 + c, 77.0, 69.0, 58.0 + c, 69.0, 58.0);
    pb_u.line_to(69.0, 46.0);

    if let Some(path_u) = pb_u.finish() {
        let mut paint = Paint::default();
        paint.set_color(color_u8(fg, alpha));
        paint.anti_alias = true;
        let dash_len = (190.0 * p.clamp(0.0, 1.0)) as f32;
        let mut stroke = Stroke {
            width: 13.0,
            line_cap: LineCap::Butt,
            line_join: LineJoin::Miter,
            ..Default::default()
        };
        if p < 0.999 {
            stroke.dash = StrokeDash::new(vec![dash_len.max(0.01), 400.0], 0.0);
        }
        pm.stroke_path(&path_u, &paint, &stroke, xf, None);
    }

    // T-bar: M31,26 L13,26
    let t_prog = (p * 3.0 - 2.0).clamp(0.0, 1.0);
    if t_prog > 0.01 {
        let mut pb_t = PathBuilder::new();
        pb_t.move_to(31.0, 26.0);
        pb_t.line_to(31.0 - 18.0 * t_prog as f32, 26.0);
        if let Some(path_t) = pb_t.finish() {
            let mut paint = Paint::default();
            paint.set_color(color_u8(fg, alpha));
            paint.anti_alias = true;
            let stroke = Stroke {
                width: 13.0,
                line_cap: LineCap::Butt,
                ..Default::default()
            };
            pm.stroke_path(&path_t, &paint, &stroke, xf, None);
        }
    }

    if p > 0.9 {
        let r_dot = 8.5 * ebk(sg(p, 0.9, 1.0)) as f32;
        if r_dot > 0.1 {
            if let Some(dot) = PathBuilder::from_circle(69.0, 26.0, r_dot) {
                let mut paint = Paint::default();
                paint.set_color(color_u8(fg, alpha));
                paint.anti_alias = true;
                pm.fill_path(&dot, &paint, FillRule::Winding, xf, None);
            }
        }
    }
}

pub fn draw_logo_tl(ctx: &mut RenderCtx<'_>, a: f32) {
    let dark = ctx.p.bgm != "brand" || lum(&ctx.theme.bg) <= 0.55;
    let bg = if dark {
        parse_hex_color(&ctx.theme.hl)
    } else {
        parse_hex_color(brand::DEEP)
    };
    let fg = if dark {
        parse_hex_color(brand::INK)
    } else {
        parse_hex_color(&ctx.theme.hl)
    };
    draw_mark(
        ctx.pm,
        64.0 * ctx.u,
        64.0 * ctx.u,
        72.0 * ctx.u,
        Some(bg),
        fg,
        1.0,
        a,
    );
}

pub fn draw_deco(
    ctx: &mut RenderCtx<'_>,
    cx: Option<f32>,
    cy: Option<f32>,
    rr: f32,
    gx: Option<f32>,
    gy: Option<f32>,
) {
    if ctx.p.bgm != "brand" {
        return;
    }
    let cx = cx.unwrap_or(ctx.w * 0.5);
    let cy = cy.unwrap_or(ctx.h * 0.42);
    let gx = gx.unwrap_or(cx);
    let gy = gy.unwrap_or(cy);
    let r = ctx.w.max(ctx.h) * 0.62;
    let g_col = parse_hex_color(brand::BRAND_GREEN);
    if let Some(shader) = RadialGradient::new(
        Point::from_xy(gx, gy),
        Point::from_xy(gx, gy),
        r.max(1.0),
        vec![
            GradientStop::new(0.0, Color::from_rgba8(g_col[0], g_col[1], g_col[2], 128)),
            GradientStop::new(1.0, Color::from_rgba8(g_col[0], g_col[1], g_col[2], 0)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    ) {
        let mut paint = Paint::default();
        paint.shader = shader;
        if let Some(rect) = Rect::from_xywh(0.0, 0.0, ctx.w, ctx.h) {
            ctx.pm.fill_rect(rect, &paint, Transform::identity(), None);
        }
    }
    if rr > 0.0 {
        let hl = parse_hex_color(&ctx.theme.hl);
        stroke_arc(ctx.pm, cx, cy, rr, 0.0, std::f32::consts::TAU, hl, 0.3, 6.0 * ctx.u, None, false);
    }
}

pub fn draw_shim(pm: &mut Pixmap, w: f32, h: f32, hl: [u8; 4], alpha: f32) {
    if alpha <= 0.001 {
        return;
    }
    if let Some(shader) = LinearGradient::new(
        Point::from_xy(0.0, h * 0.7),
        Point::from_xy(0.0, h),
        vec![
            GradientStop::new(0.0, Color::from_rgba8(hl[0], hl[1], hl[2], 0)),
            GradientStop::new(
                1.0,
                Color::from_rgba8(hl[0], hl[1], hl[2], (0.11 * alpha * 255.0).round() as u8),
            ),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    ) {
        let mut paint = Paint::default();
        paint.shader = shader;
        if let Some(rect) = Rect::from_xywh(0.0, h * 0.7, w, h * 0.3) {
            pm.fill_rect(rect, &paint, Transform::identity(), None);
        }
    }
}

pub fn draw_pill(
    pm: &mut Pixmap,
    s: &str,
    x: f32,
    y: f32,
    h: f32,
    fill_col: [u8; 4],
    fg_col: [u8; 4],
    scale_p: f32,
    alpha: f32,
) {
    if s.is_empty() || scale_p <= 0.01 || alpha <= 0.001 {
        return;
    }
    let sz = h * 0.44;
    let font = FontSpec::archivo(800, sz, 0.0);
    let tw = crate::text::measure_text(s, font);
    let w = tw + sz * 2.1;
    let xf = Transform::from_translate(0.0, -h * 0.5)
        .post_scale(scale_p.max(0.0), scale_p.max(0.0))
        .post_translate(x, y + h * 0.5);
    fill_round_rect(pm, 0.0, 0.0, w, h, h * 0.5, fill_col, alpha, xf);
    let sx = sz * 1.05 * scale_p;
    let sy = (y + h * 0.5) + (sz * 0.35) * scale_p;
    let sfont = FontSpec::archivo(800, sz * scale_p, 0.0);
    draw_text(
        pm,
        s,
        x + sx,
        sy,
        sfont,
        fg_col,
        TextDrawOpts {
            align: Align::Left,
            alpha,
            shadow: false,
        },
    );
}

pub fn draw_stamp_rings(
    pm: &mut Pixmap,
    cx: f32,
    cy: f32,
    r: f32,
    t: f64,
    a: f32,
    col: [u8; 4],
    e: f32,
    u: f32,
) {
    let end_a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * eo(sg(t, 0.6, 1.7)) as f32;
    stroke_arc(
        pm,
        cx,
        cy,
        r * 1.3,
        -std::f32::consts::FRAC_PI_2,
        end_a,
        col,
        0.45 * a,
        5.0 * u,
        None,
        true,
    );
    if e > 0.01 {
        stroke_arc(
            pm,
            cx,
            cy,
            r * 1.12 * e,
            0.0,
            std::f32::consts::TAU,
            col,
            0.6 * a,
            5.0 * u,
            Some((14.0 * u, 20.0 * u, (-t as f32) * 26.0 * u)),
            true,
        );
    }
}

pub fn draw_image_rect(
    pm: &mut Pixmap,
    img: &DecodedImage,
    dx: f32,
    dy: f32,
    dw: f32,
    dh: f32,
    alpha: f32,
) {
    draw_image_subrect(
        pm,
        img,
        0.0,
        0.0,
        img.width as f32,
        img.height as f32,
        dx,
        dy,
        dw,
        dh,
        alpha,
    );
}

pub fn draw_image_subrect(
    pm: &mut Pixmap,
    img: &DecodedImage,
    sx: f32,
    sy: f32,
    sw: f32,
    sh: f32,
    dx: f32,
    dy: f32,
    dw: f32,
    dh: f32,
    alpha: f32,
) {
    if sw <= 0.01 || sh <= 0.01 || dw <= 0.01 || dh <= 0.01 || alpha <= 0.001 {
        return;
    }
    let Some(img_ref) = img.as_pixmap_ref() else { return };
    let scale_x = dw / sw;
    let scale_y = dh / sh;
    let xf = Transform::from_translate(-sx, -sy)
        .post_scale(scale_x, scale_y)
        .post_translate(dx, dy);

    let paint = PixmapPaint {
        opacity: alpha.clamp(0.0, 1.0),
        blend_mode: tiny_skia::BlendMode::SourceOver,
        quality: FilterQuality::Bilinear,
    };

    // Clip strictly to target dest rect so subrect sampling doesn't bleed outside
    if let Some(rect) = Rect::from_xywh(dx, dy, dw, dh) {
        let mut mask = tiny_skia::Mask::new(pm.width(), pm.height()).unwrap();
        let mut pb = PathBuilder::new();
        pb.push_rect(rect);
        if let Some(path) = pb.finish() {
            mask.fill_path(&path, FillRule::Winding, false, Transform::identity());
            pm.draw_pixmap(0, 0, img_ref, &paint, xf, Some(&mask));
            return;
        }
    }
    pm.draw_pixmap(0, 0, img_ref, &paint, xf, None);
}

pub fn vfit(sw: f32, sh: f32, w: f32, h: f32, mode: FitMode) -> (f32, f32) {
    let k = match mode {
        FitMode::Contain => (w / sw).min(h / sh),
        FitMode::Cover => (w / sw).max(h / sh),
    };
    (sw * k, sh * k)
}

/* ================= Pure-Rust Pixel FX Pipeline ================= */

pub fn apply_fx_filters(pm: &mut Pixmap, fx: &FxParams, u_scale: f32) {
    let blur_px = (fx.blur.max(0.0) as f32) * u_scale;
    if blur_px > 0.25 {
        fast_box_blur_3pass(pm, blur_px);
    }
    let br = (fx.brightness / 100.0) as f32;
    let ct = (fx.contrast / 100.0) as f32;
    let sat = (fx.saturate / 100.0) as f32;
    let hue_deg = fx.hue as f32;

    if (br - 1.0).abs() < 0.002
        && (ct - 1.0).abs() < 0.002
        && (sat - 1.0).abs() < 0.002
        && hue_deg.abs() < 0.1
    {
        return;
    }

    let hue_rad = hue_deg.to_radians();
    let cos_h = hue_rad.cos();
    let sin_h = hue_rad.sin();
    let lum_r = 0.213_f32;
    let lum_g = 0.715_f32;
    let lum_b = 0.072_f32;

    for px in pm.data_mut().chunks_exact_mut(4) {
        let a = px[3] as f32 / 255.0;
        if a <= 0.001 {
            continue;
        }
        // Un-premultiply
        let mut r = (px[0] as f32 / 255.0) / a;
        let mut g = (px[1] as f32 / 255.0) / a;
        let mut b = (px[2] as f32 / 255.0) / a;

        // Brightness
        r *= br;
        g *= br;
        b *= br;

        // Contrast
        r = (r - 0.5) * ct + 0.5;
        g = (g - 0.5) * ct + 0.5;
        b = (b - 0.5) * ct + 0.5;

        // Saturation
        if (sat - 1.0).abs() >= 0.002 {
            let l = lum_r * r + lum_g * g + lum_b * b;
            r = l + (r - l) * sat;
            g = l + (g - l) * sat;
            b = l + (b - l) * sat;
        }

        // Hue rotate
        if hue_deg.abs() >= 0.1 {
            let m00 = lum_r + cos_h * (1.0 - lum_r) + sin_h * (-lum_r);
            let m01 = lum_g + cos_h * (-lum_g) + sin_h * (-lum_g);
            let m02 = lum_b + cos_h * (-lum_b) + sin_h * (1.0 - lum_b);

            let m10 = lum_r + cos_h * (-lum_r) + sin_h * 0.143;
            let m11 = lum_g + cos_h * (1.0 - lum_g) + sin_h * 0.140;
            let m12 = lum_b + cos_h * (-lum_b) + sin_h * (-0.283);

            let m20 = lum_r + cos_h * (-lum_r) + sin_h * (-(1.0 - lum_r));
            let m21 = lum_g + cos_h * (-lum_g) + sin_h * lum_g;
            let m22 = lum_b + cos_h * (1.0 - lum_b) + sin_h * lum_b;

            let nr = m00 * r + m01 * g + m02 * b;
            let ng = m10 * r + m11 * g + m12 * b;
            let nb = m20 * r + m21 * g + m22 * b;
            r = nr;
            g = ng;
            b = nb;
        }

        r = r.clamp(0.0, 1.0) * a;
        g = g.clamp(0.0, 1.0) * a;
        b = b.clamp(0.0, 1.0) * a;
        px[0] = (r * 255.0).round() as u8;
        px[1] = (g * 255.0).round() as u8;
        px[2] = (b * 255.0).round() as u8;
    }
}

/// Fast O(W*H) 3-pass separable box blur approximating Gaussian blur on premultiplied RGBA Pixmap.
pub fn fast_box_blur_3pass(pm: &mut Pixmap, sigma: f32) {
    let w = pm.width() as usize;
    let h = pm.height() as usize;
    if w == 0 || h == 0 || sigma < 0.3 {
        return;
    }
    let boxes = boxes_for_gauss(sigma, 3);
    let mut tmp = vec![0u8; w * h * 4];
    for r in boxes {
        if r == 0 {
            continue;
        }
        box_blur_h(pm.data(), &mut tmp, w, h, r);
        box_blur_v(&tmp, pm.data_mut(), w, h, r);
    }
}

fn boxes_for_gauss(sigma: f32, n: usize) -> Vec<usize> {
    let w_ideal = ((12.0 * sigma * sigma / n as f32) + 1.0).sqrt();
    let mut wl = w_ideal.floor() as usize;
    if wl % 2 == 0 {
        wl = wl.saturating_sub(1);
    }
    let wu = wl + 2;
    let m_ideal = (12.0 * sigma * sigma - (n * wl * wl) as f32 - (4 * n * wl) as f32 - 3.0 * n as f32)
        / (-4.0 * wl as f32 - 4.0);
    let m = m_ideal.round().clamp(0.0, n as f32) as usize;
    (0..n)
        .map(|i| {
            let bw = if i < m { wl } else { wu };
            (bw.saturating_sub(1)) / 2
        })
        .collect()
}

fn box_blur_h(src: &[u8], dst: &mut [u8], w: usize, h: usize, r: usize) {
    let iarr = 1.0 / (r + r + 1) as f32;
    for y in 0..h {
        let row = y * w * 4;
        let mut acc = [0i32; 4];
        let fv = [src[row] as i32, src[row + 1] as i32, src[row + 2] as i32, src[row + 3] as i32];
        let lv_off = row + (w - 1) * 4;
        let lv = [
            src[lv_off] as i32,
            src[lv_off + 1] as i32,
            src[lv_off + 2] as i32,
            src[lv_off + 3] as i32,
        ];
        for c in 0..4 {
            acc[c] = (r as i32 + 1) * fv[c];
        }
        for j in 0..r {
            let p = row + j.min(w - 1) * 4;
            for c in 0..4 {
                acc[c] += src[p + c] as i32;
            }
        }
        for x in 0..w {
            let ri = (x + r).min(w - 1);
            let li = x as isize - r as isize - 1;
            let r_off = row + ri * 4;
            let l_vals = if li < 0 {
                fv
            } else {
                let p = row + (li as usize) * 4;
                [src[p] as i32, src[p + 1] as i32, src[p + 2] as i32, src[p + 3] as i32]
            };
            let d_off = row + x * 4;
            for c in 0..4 {
                acc[c] += src[r_off + c] as i32 - l_vals[c];
                dst[d_off + c] = (acc[c] as f32 * iarr).round().clamp(0.0, 255.0) as u8;
            }
        }
        let _ = lv;
    }
}

fn box_blur_v(src: &[u8], dst: &mut [u8], w: usize, h: usize, r: usize) {
    let iarr = 1.0 / (r + r + 1) as f32;
    let stride = w * 4;
    for x in 0..w {
        let col = x * 4;
        let mut acc = [0i32; 4];
        let fv = [src[col] as i32, src[col + 1] as i32, src[col + 2] as i32, src[col + 3] as i32];
        for c in 0..4 {
            acc[c] = (r as i32 + 1) * fv[c];
        }
        for j in 0..r {
            let p = j.min(h - 1) * stride + col;
            for c in 0..4 {
                acc[c] += src[p + c] as i32;
            }
        }
        for y in 0..h {
            let ri = (y + r).min(h - 1);
            let li = y as isize - r as isize - 1;
            let r_off = ri * stride + col;
            let l_vals = if li < 0 {
                fv
            } else {
                let p = (li as usize) * stride + col;
                [src[p] as i32, src[p + 1] as i32, src[p + 2] as i32, src[p + 3] as i32]
            };
            let d_off = y * stride + col;
            for c in 0..4 {
                acc[c] += src[r_off + c] as i32 - l_vals[c];
                dst[d_off + c] = (acc[c] as f32 * iarr).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

/* ================= Master Frame Compositor ================= */

pub fn compose_frame(
    prj: &Project,
    assets: &AssetStore,
    w: u32,
    h: u32,
    t: f64,
    bg_override: Option<CanvasBg>,
    draw_puppet_overlay: bool,
) -> Pixmap {
    let mut pm = Pixmap::new(w.max(1), h.max(1)).expect("Pixmap allocation failed");
    fill_bg_mode(&mut pm, bg_override.unwrap_or(prj.bg));

    let u = w.min(h) as f32 / 1080.0;
    let wf = w as f32;
    let hf = h as f32;

    // Draw visual tracks from bottom (base layer) to top (overlays/captions/PIP)
    let v_tracks: Vec<_> = prj.visual_tracks().into_iter().rev().collect();
    for trk in v_tracks {
        if trk.mute || trk.hide {
            continue;
        }
        for c in &prj.clips {
            if c.track == trk.id && t >= c.start - 1e-6 && t < c.start + c.dur {
                draw_clip(&mut pm, prj, assets, c, t, wf, hf, u);
            }
        }
    }

    if draw_puppet_overlay {
        if let Some(sel_id) = prj.sel {
            if let Some(c) = prj.by_id(sel_id) {
                puppet::draw_puppet_overlay(&mut pm, c, wf, hf, t, assets);
            }
        }
    }

    pm
}

fn eval_fx(c: &Clip, lt: f64) -> FxParams {
    FxParams {
        blur: eval_prop(c, "fx.blur", lt).max(0.0),
        brightness: eval_prop(c, "fx.brightness", lt),
        contrast: eval_prop(c, "fx.contrast", lt),
        hue: eval_prop(c, "fx.hue", lt),
        saturate: eval_prop(c, "fx.saturate", lt),
    }
}

fn draw_clip(
    pm: &mut Pixmap,
    prj: &Project,
    assets: &AssetStore,
    c: &Clip,
    t: f64,
    w: f32,
    h: f32,
    u: f32,
) {
    let lt = t - c.start;
    let x_pct = eval_prop(c, "x", lt) as f32;
    let y_pct = eval_prop(c, "y", lt) as f32;
    let scale = eval_prop(c, "s", lt) as f32;
    let rot_deg = eval_prop(c, "r", lt) as f32;
    let opacity = eval_prop(c, "o", lt) as f32;
    if opacity <= 0.001 {
        return;
    }

    // Special case: Blur Scene Transition modifies accumulated frame directly
    if c.kind == ClipKind::Anim {
        if let Some(ref p) = c.anim {
            if p.tpl == "trans" && p.style == "blur" {
                let pb = (lt / c.dur.max(0.05)).clamp(0.0, 1.0);
                let eb = match p.easing.as_str() {
                    "ease-in" => pb * pb,
                    "ease-out" => 1.0 - (1.0 - pb) * (1.0 - pb),
                    _ => eio(pb),
                };
                let b_amt = match p.dir.as_str() {
                    "out" => eb,
                    "pulse" => (pb * std::f64::consts::PI).sin(),
                    _ => 1.0 - eb,
                };
                let max_px = (p.blur_max * b_amt) as f32 * u;
                if max_px > 0.25 {
                    fast_box_blur_3pass(pm, max_px);
                }
                return;
            }
        }
    }

    let fx = eval_fx(c, lt);
    let has_fx = fx.blur > 0.25
        || (fx.brightness - 100.0).abs() > 0.2
        || (fx.contrast - 100.0).abs() > 0.2
        || fx.hue.abs() > 0.2
        || (fx.saturate - 100.0).abs() > 0.2;
    let has_tf = x_pct.abs() > 0.01
        || y_pct.abs() > 0.01
        || (scale - 1.0).abs() > 0.001
        || rot_deg.abs() > 0.01
        || (opacity - 1.0).abs() > 0.001;

    if c.kind == ClipKind::Image || c.kind == ClipKind::Video {
        let img_opt = if c.kind == ClipKind::Image {
            c.asset_id.and_then(|id| assets.images.get(&id).cloned())
        } else {
            c.asset_id.and_then(|id| {
                assets
                    .videos
                    .get(&id)
                    .and_then(|v| video_frame_at(v, c.trim + lt))
            })
        };
        let Some(img) = img_opt else { return };
        let (dw, dh) = vfit(img.width as f32, img.height as f32, w, h, c.fit);
        let xf = Transform::from_translate(-dw * 0.5, -dh * 0.5)
            .post_scale(dw / img.width as f32, dh / img.height as f32) //Wait: order!
            ;
        let _ = xf;

        // Render into scratch buffer if FX or complex transform, or directly if clean
        let mut scratch = Pixmap::new(pm.width(), pm.height()).unwrap();
        draw_image_rect(
            &mut scratch,
            &img,
            (w - dw) * 0.5,
            (h - dh) * 0.5,
            dw,
            dh,
            1.0,
        );
        if has_fx {
            apply_fx_filters(&mut scratch, &fx, u);
        }
        let paint = PixmapPaint {
            opacity: opacity.clamp(0.0, 1.0),
            blend_mode: tiny_skia::BlendMode::SourceOver,
            quality: FilterQuality::Bilinear,
        };
        let draw_xf = if has_tf {
            Transform::from_translate(-w * 0.5, -h * 0.5)
                .post_scale(scale, scale)
                .post_rotate(rot_deg)
                .post_translate(w * 0.5 + x_pct / 100.0 * w, h * 0.5 + y_pct / 100.0 * h)
        } else {
            Transform::identity()
        };
        pm.draw_pixmap(0, 0, scratch.as_ref(), &paint, draw_xf, None);
        if c.dim > 0.0 {
            fill_rect_rgba(pm, 0.0, 0.0, w, h, [0, 0, 0, 255], (c.dim as f32) * opacity);
        }
        return;
    }

    // Anim or Text clip -> draw onto scratch buffer
    let mut scratch = Pixmap::new(pm.width(), pm.height()).unwrap();
    match c.kind {
        ClipKind::Anim => {
            if let Some(ref p) = c.anim {
                let theme = theme_colors(p);
                if p.bgm == "brand" {
                    let [r, g, b, a] = parse_hex_color(&theme.bg);
                    scratch.fill(Color::from_rgba8(r, g, b, a));
                } else if p.bgm == "chroma" {
                    scratch.fill(Color::from_rgba8(0, 255, 0, 255));
                }
                let mut ctx = RenderCtx {
                    pm: &mut scratch,
                    w,
                    h,
                    u,
                    p,
                    theme,
                    assets,
                    prj,
                    clip: Some(c),
                };
                render_scene(&mut ctx, lt + c.trim, c.trim + c.dur);
            }
        }
        ClipKind::Text => {
            draw_text_clip(&mut scratch, c, lt, w, h, u);
        }
        _ => {}
    }

    if has_fx {
        apply_fx_filters(&mut scratch, &fx, u);
    }

    let paint = PixmapPaint {
        opacity: opacity.clamp(0.0, 1.0),
        blend_mode: tiny_skia::BlendMode::SourceOver,
        quality: FilterQuality::Bilinear,
    };
    let draw_xf = if has_tf {
        Transform::from_translate(-w * 0.5, -h * 0.5)
            .post_scale(scale, scale)
            .post_rotate(rot_deg)
            .post_translate(w * 0.5 + x_pct / 100.0 * w, h * 0.5 + y_pct / 100.0 * h)
    } else {
        Transform::identity()
    };
    pm.draw_pixmap(0, 0, scratch.as_ref(), &paint, draw_xf, None);
}

fn render_scene(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    match ctx.p.tpl.as_str() {
        "head" | "lower" | "banner" | "num" | "sting" | "trans" | "quote" | "ticker" | "recap"
        | "ytrecap" | "ytexplain" | "spin" | "chartline" | "chartbar" | "chartdonut"
        | "newspaper" | "newshl" | "map" | "scroll" | "card" | "logobug" => {
            scenes_core::render(ctx, t, d);
        }
        "kinword" | "kinchips" | "kinfall" | "pixpost" | "storytitle" | "weeklyintro"
        | "divider" | "chapter" | "sourcetag" | "endcard" | "callouts" | "quotecard" => {
            scenes_editorial::render(ctx, t, d);
        }
        "pageturn" | "unfold" | "crumple" => {
            scenes_paper::render(ctx, t, d);
        }
        "puppet" => {
            puppet::render_scene(ctx, t, d);
        }
        _ => {
            scenes_core::render(ctx, t, d);
        }
    }
}
