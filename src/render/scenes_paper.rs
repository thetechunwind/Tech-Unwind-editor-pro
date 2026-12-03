use std::sync::OnceLock;

use tiny_skia::{
    Color, FillRule, GradientStop, LinearGradient, Mask, Paint, PathBuilder, Pixmap, Point,
    RadialGradient, Rect, SpreadMode, Stroke, Transform,
};

use crate::media::DecodedImage;
use crate::model::{parse_hex_color, sg};
use crate::render::puppet::draw_tex_tri;
use crate::render::{
    color_u8, draw_image_subrect, fast_box_blur_3pass, fill_ellipse, fill_rect_rgba,
    fill_round_rect, stroke_arc, RenderCtx,
};
use crate::text::{draw_text, Align, FontSpec, TextDrawOpts};

static FALLBACK_POSTER: OnceLock<DecodedImage> = OnceLock::new();

pub fn render(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    match ctx.p.tpl.as_str() {
        "pageturn" => sc_pageturn(ctx, t, d),
        "unfold" => sc_unfold(ctx, t, d),
        "crumple" => sc_crumple(ctx, t, d),
        _ => {}
    }
}

fn paper_col(name: &str) -> [u8; 4] {
    match name {
        "kraft" => [205, 182, 150, 255],
        "white" => [250, 250, 250, 255],
        "dark" => [27, 36, 31, 255],
        _ => [246, 244, 235, 255], // cream
    }
}

/* ================= Page-Turn Reveal ================= */

fn sc_pageturn(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let p = (t / d.max(0.05)).clamp(0.0, 1.0);
    let ease = (if p < 0.5 { 2.0 * p * p } else { -1.0 + (4.0 - 2.0 * p) * p }) as f32;
    let dir = ctx.p.direction.as_str();
    let shadow_amt = (ctx.p.shadow / 100.0) as f32;
    let p_col = match ctx.p.paper_color.as_str() {
        "white" => [250, 250, 250, 255],
        "kraft" => [200, 169, 122, 255],
        "dark" => [42, 37, 32, 255],
        _ => [245, 237, 214, 255],
    };
    let img_opt = ctx.p.asset_id.and_then(|id| ctx.assets.images.get(&id).cloned());

    if ctx.p.bgm != "clear" {
        if ctx.p.bgm == "brand" {
            if let Some(sh) = RadialGradient::new(
                Point::from_xy(w * 0.5, h * 0.4),
                Point::from_xy(w * 0.5, h * 0.5),
                w * 0.75,
                vec![
                    GradientStop::new(0.0, Color::from_rgba8(26, 26, 30, 255)),
                    GradientStop::new(1.0, Color::from_rgba8(15, 15, 17, 255)),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            ) {
                let mut paint = Paint::default();
                paint.shader = sh;
                if let Some(r) = Rect::from_xywh(0.0, 0.0, w, h) {
                    ctx.pm.fill_rect(r, &paint, Transform::identity(), None);
                }
            }
        } else {
            fill_rect_rgba(ctx.pm, 0.0, 0.0, w, h, [10, 10, 10, 255], 1.0);
        }
    }

    let page_w = w * 0.9;
    let page_h = h * 0.88;
    let page_x = (w - page_w) * 0.5;
    let page_y = (h - page_h) * 0.5;
    let fold_x = if dir == "right" {
        page_x + page_w * ease
    } else {
        page_x + page_w * (1.0 - ease)
    };

    // Revealed back half
    let (rx, rw) = if dir == "right" {
        (page_x, (fold_x - page_x).max(0.0))
    } else {
        (fold_x, (page_x + page_w - fold_x).max(0.0))
    };
    if rw > 0.5 {
        if let Some(rect) = Rect::from_xywh(rx, page_y, rw, page_h) {
            let mut mask = Mask::new(ctx.pm.width(), ctx.pm.height()).unwrap();
            let mut pb = PathBuilder::new();
            pb.push_rect(rect);
            if let Some(path) = pb.finish() {
                mask.fill_path(&path, FillRule::Winding, false, Transform::identity());
            }
            let mut tmp = Pixmap::new(ctx.pm.width(), ctx.pm.height()).unwrap();
            if let Some(ref im) = img_opt {
                let iw = im.width as f32;
                let ih = im.height as f32;
                let sc = (page_w / iw).max(page_h / ih);
                let dw = iw * sc;
                let dh = ih * sc;
                draw_image_subrect(
                    &mut tmp,
                    im,
                    0.0,
                    0.0,
                    iw,
                    ih,
                    page_x + (page_w - dw) * 0.5,
                    page_y + (page_h - dh) * 0.5,
                    dw,
                    dh,
                    1.0,
                );
            } else {
                fill_rect_rgba(&mut tmp, page_x, page_y, page_w, page_h, p_col, 1.0);
                fill_rect_rgba(&mut tmp, page_x, page_y, page_w, page_h, [0, 0, 0, 255], 0.08);
                draw_text(
                    &mut tmp,
                    "Upload an image to reveal",
                    w * 0.5,
                    h * 0.5,
                    FontSpec::archivo(700, 18.0 * u, 0.0),
                    [51, 51, 51, 255],
                    TextDrawOpts { align: Align::Center, alpha: 1.0, shadow: false },
                );
            }
            ctx.pm.draw_pixmap(0, 0, tmp.as_ref(), &tiny_skia::PixmapPaint::default(), Transform::identity(), Some(&mask));
        }
    }

    // Folding curl face
    let curl_w = ((1.0 - ease) * page_w * 0.5).max(4.0);
    let curl_x = if dir == "right" { fold_x - curl_w } else { fold_x };
    let skew = curl_w * 0.1 * (1.0 - ease);
    let mut pb_curl = PathBuilder::new();
    pb_curl.move_to(curl_x + skew, page_y);
    pb_curl.line_to(curl_x + curl_w - skew, page_y);
    pb_curl.line_to(curl_x + curl_w, page_y + page_h);
    pb_curl.line_to(curl_x, page_y + page_h);
    pb_curl.close();
    if let Some(cpath) = pb_curl.finish() {
        let mut paint = Paint::default();
        paint.set_color(color_u8(p_col, 1.0));
        paint.anti_alias = true;
        ctx.pm.fill_path(&cpath, &paint, FillRule::Winding, Transform::identity(), None);

        let (gx0, gx1) = if dir == "right" {
            (curl_x, curl_x + curl_w)
        } else {
            (curl_x + curl_w, curl_x)
        };
        if let Some(sh) = LinearGradient::new(
            Point::from_xy(gx0, 0.0),
            Point::from_xy(gx1, 0.0),
            vec![
                GradientStop::new(0.0, Color::from_rgba8(0, 0, 0, 64)),
                GradientStop::new(0.3, Color::from_rgba8(255, 255, 255, 20)),
                GradientStop::new(1.0, Color::from_rgba8(0, 0, 0, 0)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            let mut gp = Paint::default();
            gp.shader = sh;
            ctx.pm.fill_path(&cpath, &gp, FillRule::Winding, Transform::identity(), None);
        }
    }

    if shadow_amt > 0.0 {
        let sh_x = if dir == "right" { fold_x - curl_w * 1.5 } else { fold_x + curl_w * 0.5 };
        let mut sh_pm = Pixmap::new(ctx.pm.width(), ctx.pm.height()).unwrap();
        fill_rect_rgba(&mut sh_pm, sh_x, page_y + page_h * 0.1, curl_w * 2.0, page_h * 0.85, [0, 0, 0, 255], shadow_amt * 0.45 * (1.0 - ease));
        fast_box_blur_3pass(&mut sh_pm, 12.0 * u);
        ctx.pm.draw_pixmap(0, 0, sh_pm.as_ref(), &tiny_skia::PixmapPaint::default(), Transform::identity(), None);
    }

    let mut pb_b = PathBuilder::new();
    if let Some(r) = Rect::from_xywh(page_x, page_y, page_w, page_h) {
        pb_b.push_rect(r);
        if let Some(path) = pb_b.finish() {
            let mut paint = Paint::default();
            paint.set_color(color_u8([0, 0, 0, 255], 0.25));
            ctx.pm.stroke_path(&path, &paint, &Stroke { width: 1.5 * u, ..Default::default() }, Transform::identity(), None);
        }
    }
}

/* ================= 3D Folded Paper Unfold Reveal ================= */

fn get_unfold_fallback_poster() -> &'static DecodedImage {
    FALLBACK_POSTER.get_or_init(|| {
        let mut pm = Pixmap::new(1600, 1000).unwrap();
        pm.fill(Color::from_rgba8(244, 242, 230, 255));
        let ink = [17, 17, 19, 255];
        let lime = [200, 242, 58, 255];
        // Outer borders
        let mut pb = PathBuilder::new();
        pb.push_rect(Rect::from_xywh(36.0, 36.0, 1528.0, 928.0).unwrap());
        if let Some(p) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color(color_u8(ink, 1.0));
            pm.stroke_path(&p, &paint, &Stroke { width: 14.0, ..Default::default() }, Transform::identity(), None);
        }
        let mut pb2 = PathBuilder::new();
        pb2.push_rect(Rect::from_xywh(48.0, 48.0, 1504.0, 904.0).unwrap());
        if let Some(p) = pb2.finish() {
            let mut paint = Paint::default();
            paint.set_color(color_u8(ink, 1.0));
            pm.stroke_path(&p, &paint, &Stroke { width: 2.0, ..Default::default() }, Transform::identity(), None);
        }
        draw_text(&mut pm, "TECH UNWIND  •  SPECIAL EDITION ARCHIVE  •  VOL. 24", 68.0, 92.0, FontSpec::archivo(900, 24.0, 0.0), ink, TextDrawOpts::default());
        draw_text(&mut pm, "FIELD REPORT № 408", 1532.0, 92.0, FontSpec::archivo(700, 18.0, 0.0), ink, TextDrawOpts { align: Align::Right, alpha: 1.0, shadow: false });
        fill_rect_rgba(&mut pm, 68.0, 112.0, 1464.0, 3.0, ink, 1.0);
        draw_text(&mut pm, "UNWOUND", 68.0, 250.0, FontSpec::archivo(900, 134.0, 0.0), ink, TextDrawOpts::default());
        fill_rect_rgba(&mut pm, 820.0, 150.0, 240.0, 56.0, lime, 1.0);
        draw_text(&mut pm, "HARDWARE // AI", 840.0, 186.0, FontSpec::archivo(900, 22.0, 0.0), ink, TextDrawOpts::default());
        draw_text(&mut pm, "The architecture of next-generation silicon, deconstructed and explained.", 68.0, 310.0, FontSpec::serif(400, true, 36.0, 0.0), [44, 44, 50, 255], TextDrawOpts::default());

        fill_rect_rgba(&mut pm, 68.0, 350.0, 1464.0, 480.0, ink, 1.0);
        for (rx, rw) in [(120.0, 340.0), (520.0, 520.0), (1100.0, 380.0)] {
            let mut pb_c = PathBuilder::new();
            pb_c.push_rect(Rect::from_xywh(rx, 395.0, rw, 390.0).unwrap());
            if let Some(p) = pb_c.finish() {
                let mut paint = Paint::default();
                paint.set_color(color_u8(lime, 1.0));
                pm.stroke_path(&p, &paint, &Stroke { width: 4.0, ..Default::default() }, Transform::identity(), None);
            }
        }
        if let Some(sh) = RadialGradient::new(
            Point::from_xy(780.0, 590.0),
            Point::from_xy(780.0, 590.0),
            220.0,
            vec![
                GradientStop::new(0.0, Color::from_rgba8(200, 242, 58, 230)),
                GradientStop::new(0.5, Color::from_rgba8(47, 138, 99, 102)),
                GradientStop::new(1.0, Color::from_rgba8(13, 43, 29, 0)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            let mut p = Paint::default();
            p.shader = sh;
            if let Some(circle) = PathBuilder::from_circle(780.0, 590.0, 220.0) {
                pm.fill_path(&circle, &p, FillRule::Winding, Transform::identity(), None);
            }
        }
        stroke_arc(&mut pm, 780.0, 590.0, 120.0, 0.0, std::f32::consts::TAU, [242, 245, 234, 255], 1.0, 2.0, None, false);
        stroke_arc(&mut pm, 780.0, 590.0, 60.0, 0.0, std::f32::consts::TAU, [242, 245, 234, 255], 1.0, 2.0, None, false);
        draw_text(&mut pm, "4nm NEURAL ENGINE", 780.0, 598.0, FontSpec::archivo(900, 28.0, 0.0), lime, TextDrawOpts { align: Align::Center, alpha: 1.0, shadow: false });
        fill_rect_rgba(&mut pm, 68.0, 856.0, 1464.0, 4.0, ink, 1.0);
        draw_text(&mut pm, "CLASSIFICATION: OPEN RELEASE", 68.0, 900.0, FontSpec::archivo(700, 18.0, 0.0), ink, TextDrawOpts::default());
        draw_text(&mut pm, "SPECIFICATION: DIN-A4 PROPORTIONAL POSTER", 68.0, 928.0, FontSpec::archivo(700, 18.0, 0.0), ink, TextDrawOpts::default());
        for b in 0..44 {
            let bw = if b % 3 == 0 { 7.0 } else if b % 2 == 0 { 4.0 } else { 2.0 };
            fill_rect_rgba(&mut pm, 1350.0 + b as f32 * 5.0, 874.0, bw, 62.0, ink, 1.0);
        }
        let data = pm.take();
        DecodedImage {
            width: 1600,
            height: 1000,
            premul_rgba: std::sync::Arc::new(data.clone()),
            straight_rgba: std::sync::Arc::new(data),
        }
    })
}

fn ease_spring_damped(p: f64) -> f64 {
    let p = p.clamp(0.0, 1.0);
    let mut ep = 1.0 - (1.0 - p).powi(3);
    if ep >= 0.86 {
        let s = (ep - 0.86) / 0.14;
        let bounce = (s * std::f64::consts::PI * 2.5).sin() * (-s * 3.6).exp() * 0.045;
        ep = (ep + bounce).min(1.0);
    }
    ep
}

#[allow(clippy::too_many_arguments)]
fn render_strip_panel_x(
    pm: &mut Pixmap,
    img: &DecodedImage,
    w: f32,
    h: f32,
    u: f32,
    sx: f32,
    sy: f32,
    sw: f32,
    sh: f32,
    hx: f32,
    hy: f32,
    pw: f32,
    ph: f32,
    ang: f64,
    hinge_dir: f32,
    depth_val: f32,
    crease_val: f32,
    paper_style: &str,
) {
    let n = 24;
    let xc = w * 0.5;
    let yc = h * 0.5;
    let dcam = 1500.0 * u;
    let d_scale = 0.55 * depth_val;
    let facing_back = ang > std::f64::consts::FRAC_PI_2;
    let cos_a = ang.cos() as f32;
    let sin_a = ang.sin() as f32;

    for i in 0..n {
        let u0 = i as f32 / n as f32;
        let u1 = (i + 1) as f32 / n as f32;
        let x3d_0 = hx + hinge_dir * u0 * pw * cos_a;
        let z3d_0 = u0 * pw * sin_a * d_scale;
        let s0 = dcam / (dcam - z3d_0).max(10.0);
        let x2d_0 = xc + (x3d_0 - xc) * s0;
        let yt_0 = yc + (hy - yc) * s0;
        let yb_0 = yc + (hy + ph - yc) * s0;

        let x3d_1 = hx + hinge_dir * u1 * pw * cos_a;
        let z3d_1 = u1 * pw * sin_a * d_scale;
        let s1 = dcam / (dcam - z3d_1).max(10.0);
        let x2d_1 = xc + (x3d_1 - xc) * s1;
        let yt_1 = yc + (hy - yc) * s1;
        let yb_1 = yc + (hy + ph - yc) * s1;

        let xmin = x2d_0.min(x2d_1);
        let xmax = x2d_0.max(x2d_1);
        let ws = xmax - xmin;
        if ws < 0.2 {
            continue;
        }
        let yt = (yt_0 + yt_1) * 0.5;
        let yb = (yb_0 + yb_1) * 0.5;
        let hs = yb - yt;

        if !facing_back {
            let s_x = sx + (if hinge_dir > 0.0 { u0 } else { 1.0 - u1 }) * sw;
            let s_w = (u1 - u0) * sw;
            draw_image_subrect(pm, img, s_x, sy, s_w, sh, xmin, yt, ws + 0.5, hs, 1.0);
        } else {
            let pcol = paper_col(paper_style);
            fill_rect_rgba(pm, xmin, yt, ws + 0.5, hs, pcol, 1.0);
            let rev_u0 = 1.0 - u1;
            let s_x_rev = sx + rev_u0 * sw;
            let s_w_rev = (u1 - u0) * sw;
            draw_image_subrect(pm, img, s_x_rev, sy, s_w_rev, sh, xmin, yt, ws + 0.5, hs, 0.12);
        }

        let norm_x = hinge_dir * sin_a;
        let norm_z = cos_a;
        let dot = norm_x * (-0.4) + norm_z * 0.8;
        if dot > 0.25 {
            let hla = ((dot - 0.25) * 0.4).min(0.35);
            fill_rect_rgba(pm, xmin, yt, ws + 0.5, hs, [255, 255, 255, 255], hla);
        } else if dot < -0.1 {
            let sha = ((-dot) * 0.45).min(0.5);
            fill_rect_rgba(pm, xmin, yt, ws + 0.5, hs, [0, 0, 0, 255], sha);
        }
    }

    if crease_val > 0.0 {
        fill_rect_rgba(pm, hx - 0.75 * u, hy, 1.5 * u, ph, [0, 0, 0, 255], 0.35 * crease_val);
        fill_rect_rgba(pm, hx + 0.7 * u, hy, 1.0 * u, ph, [255, 255, 255, 255], 0.25 * crease_val);
    }
}

#[allow(clippy::too_many_arguments)]
fn render_strip_panel_y(
    pm: &mut Pixmap,
    img: &DecodedImage,
    w: f32,
    h: f32,
    u: f32,
    sx: f32,
    sy: f32,
    sw: f32,
    sh: f32,
    hx: f32,
    hy: f32,
    pw: f32,
    ph: f32,
    ang: f64,
    hinge_dir: f32,
    depth_val: f32,
    crease_val: f32,
    paper_style: &str,
) {
    let n = 24;
    let xc = w * 0.5;
    let yc = h * 0.5;
    let dcam = 1500.0 * u;
    let d_scale = 0.55 * depth_val;
    let facing_back = ang > std::f64::consts::FRAC_PI_2;
    let cos_a = ang.cos() as f32;
    let sin_a = ang.sin() as f32;

    for i in 0..n {
        let v0 = i as f32 / n as f32;
        let v1 = (i + 1) as f32 / n as f32;
        let y3d_0 = hy + hinge_dir * v0 * ph * cos_a;
        let z3d_0 = v0 * ph * sin_a * d_scale;
        let s0 = dcam / (dcam - z3d_0).max(10.0);
        let y2d_0 = yc + (y3d_0 - yc) * s0;
        let xl_0 = xc + (hx - xc) * s0;
        let xr_0 = xc + (hx + pw - xc) * s0;

        let y3d_1 = hy + hinge_dir * v1 * ph * cos_a;
        let z3d_1 = v1 * ph * sin_a * d_scale;
        let s1 = dcam / (dcam - z3d_1).max(10.0);
        let y2d_1 = yc + (y3d_1 - yc) * s1;
        let xl_1 = xc + (hx - xc) * s1;
        let xr_1 = xc + (hx + pw - xc) * s1;

        let ymin = y2d_0.min(y2d_1);
        let ymax = y2d_0.max(y2d_1);
        let hs = ymax - ymin;
        if hs < 0.2 {
            continue;
        }
        let xl = (xl_0 + xl_1) * 0.5;
        let xr = (xr_0 + xr_1) * 0.5;
        let ws = xr - xl;

        if !facing_back {
            let s_y = sy + (if hinge_dir > 0.0 { v0 } else { 1.0 - v1 }) * sh;
            let s_h = (v1 - v0) * sh;
            draw_image_subrect(pm, img, sx, s_y, sw, s_h, xl, ymin, ws, hs + 0.5, 1.0);
        } else {
            let pcol = paper_col(paper_style);
            fill_rect_rgba(pm, xl, ymin, ws, hs + 0.5, pcol, 1.0);
            let rev_v0 = 1.0 - v1;
            let s_y_rev = sy + rev_v0 * sh;
            let s_h_rev = (v1 - v0) * sh;
            draw_image_subrect(pm, img, sx, s_y_rev, sw, s_h_rev, xl, ymin, ws, hs + 0.5, 0.12);
        }

        let norm_y = hinge_dir * sin_a;
        let norm_z = cos_a;
        let dot = norm_y * (-0.5) + norm_z * 0.8;
        if dot > 0.25 {
            let hla = ((dot - 0.25) * 0.4).min(0.35);
            fill_rect_rgba(pm, xl, ymin, ws, hs + 0.5, [255, 255, 255, 255], hla);
        } else if dot < -0.1 {
            let sha = ((-dot) * 0.45).min(0.5);
            fill_rect_rgba(pm, xl, ymin, ws, hs + 0.5, [0, 0, 0, 255], sha);
        }
    }

    if crease_val > 0.0 {
        fill_rect_rgba(pm, hx, hy - 0.75 * u, pw, 1.5 * u, [0, 0, 0, 255], 0.35 * crease_val);
        fill_rect_rgba(pm, hx, hy + 0.7 * u, pw, 1.0 * u, [255, 255, 255, 255], 0.25 * crease_val);
    }
}

#[allow(clippy::too_many_arguments)]
fn render_flap_cast_shadow_x(
    pm: &mut Pixmap,
    u: f32,
    hx: f32,
    hy: f32,
    pw: f32,
    ph: f32,
    ang: f64,
    hinge_dir: f32,
    shadow_val: f32,
) {
    if shadow_val <= 0.0 || ang <= 0.05 || ang >= std::f64::consts::PI - 0.05 {
        return;
    }
    let s_ang = ang.sin() as f32;
    let sw = (pw * 0.85).min(pw * s_ang * 0.7 + 12.0 * u);
    let so = (s_ang * 0.48 * shadow_val * 255.0).round().clamp(0.0, 255.0) as u8;
    let (x0, x1, rx) = if hinge_dir > 0.0 {
        (hx, hx - sw, hx - sw)
    } else {
        (hx, hx + sw, hx)
    };
    if let Some(sh) = LinearGradient::new(
        Point::from_xy(x0, 0.0),
        Point::from_xy(x1, 0.0),
        vec![
            GradientStop::new(0.0, Color::from_rgba8(0, 0, 0, so)),
            GradientStop::new(1.0, Color::from_rgba8(0, 0, 0, 0)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    ) {
        let mut paint = Paint::default();
        paint.shader = sh;
        if let Some(r) = Rect::from_xywh(rx, hy, sw, ph) {
            pm.fill_rect(r, &paint, Transform::identity(), None);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_flap_cast_shadow_y(
    pm: &mut Pixmap,
    u: f32,
    hx: f32,
    hy: f32,
    pw: f32,
    ph: f32,
    ang: f64,
    hinge_dir: f32,
    shadow_val: f32,
) {
    if shadow_val <= 0.0 || ang <= 0.05 || ang >= std::f64::consts::PI - 0.05 {
        return;
    }
    let s_ang = ang.sin() as f32;
    let sh_h = (ph * 0.85).min(ph * s_ang * 0.7 + 12.0 * u);
    let so = (s_ang * 0.48 * shadow_val * 255.0).round().clamp(0.0, 255.0) as u8;
    let (y0, y1, ry) = if hinge_dir > 0.0 {
        (hy, hy - sh_h, hy - sh_h)
    } else {
        (hy, hy + sh_h, hy)
    };
    if let Some(sh) = LinearGradient::new(
        Point::from_xy(0.0, y0),
        Point::from_xy(0.0, y1),
        vec![
            GradientStop::new(0.0, Color::from_rgba8(0, 0, 0, so)),
            GradientStop::new(1.0, Color::from_rgba8(0, 0, 0, 0)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    ) {
        let mut paint = Paint::default();
        paint.shader = sh;
        if let Some(r) = Rect::from_xywh(hx, ry, pw, sh_h) {
            pm.fill_rect(r, &paint, Transform::identity(), None);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_desk_paper_shadow(
    pm: &mut Pixmap,
    u: f32,
    fx: f32,
    fy: f32,
    fw: f32,
    fh: f32,
    prg: f32,
    shadow_val: f32,
    style: &str,
    dir: &str,
) {
    if shadow_val <= 0.0 {
        return;
    }
    let mut cw = fw;
    let mut ch = fh;
    let mut cx = fx;
    let mut cy = fy;
    match style {
        "trifold" => {
            if dir == "horizontal" {
                cw = fw / 3.0 + (2.0 * fw / 3.0) * prg;
                cx = fx + (fw / 3.0) * (1.0 - prg);
            } else {
                ch = fh / 3.0 + (2.0 * fh / 3.0) * prg;
                cy = fy + (fh / 3.0) * (1.0 - prg);
            }
        }
        "quad" => {
            cw = fw * 0.5 + fw * 0.5 * (prg * 2.0).min(1.0);
            ch = fh * 0.5 + fh * 0.5 * ((prg - 0.5) * 2.0).max(0.0);
        }
        "gate" => {
            cw = fw * 0.5 + fw * 0.5 * prg;
            cx = fx + (fw * 0.25) * (1.0 - prg);
        }
        "accordion" => {
            if dir == "horizontal" {
                cw = fw * 0.35 + fw * 0.65 * prg;
                cx = fx + (fw - cw) * 0.5;
            } else {
                ch = fh * 0.35 + fh * 0.65 * prg;
                cy = fy + (fh - ch) * 0.5;
            }
        }
        _ => {}
    }
    fill_round_rect(pm, cx, cy + 6.0 * u, cw, ch, 6.0 * u, [0, 0, 0, 255], 0.35 * shadow_val, Transform::identity());
    let blur_pad = (18.0 + 14.0 * (1.0 - prg)) * u;
    let off_y = (14.0 + 16.0 * (1.0 - prg)) * u;
    fill_round_rect(
        pm,
        cx - blur_pad * 0.4,
        cy + off_y,
        cw + blur_pad * 0.8,
        ch + blur_pad * 0.6,
        12.0 * u,
        [0, 0, 0, 255],
        0.24 * shadow_val,
        Transform::identity(),
    );
}

fn sc_unfold(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let style = ctx.p.style.as_str();
    let dir = ctx.p.dir.as_str();
    let speed = ctx.p.speed.as_str();
    let crease_val = (ctx.p.crease / 100.0) as f32;
    let depth_val = (ctx.p.depth / 100.0) as f32;
    let shadow_val = (ctx.p.shadow / 100.0) as f32;
    let paper_style = ctx.p.paper.as_str();
    let desk_style = ctx.p.desk.as_str();

    let unfold_dur = d * match speed {
        "snappy" => 0.65,
        "cinematic" => 0.92,
        _ => 0.82,
    };
    let prg = (t / unfold_dur.max(0.2)).clamp(0.0, 1.0);
    let prg_f = prg as f32;

    let img = ctx
        .p
        .asset_id
        .and_then(|id| ctx.assets.images.get(&id))
        .unwrap_or_else(|| get_unfold_fallback_poster());
    let sw = img.width as f32;
    let sh = img.height as f32;
    let ar = sw / sh;
    let max_w = w * 0.82;
    let max_h = h * 0.78;
    let (final_w, final_h) = if max_w / max_h > ar {
        (max_h * ar, max_h)
    } else {
        (max_w, max_w / ar)
    };
    let final_x = (w - final_w) * 0.5;
    let final_y = (h - final_h) * 0.5;

    if desk_style == "brand" || desk_style == "clean" {
        let (c0, c1) = if desk_style == "brand" {
            (Color::from_rgba8(16, 54, 36, 255), Color::from_rgba8(6, 19, 13, 255))
        } else {
            (Color::from_rgba8(31, 36, 33, 255), Color::from_rgba8(13, 16, 14, 255))
        };
        if let Some(bg_grad) = RadialGradient::new(
            Point::from_xy(w * 0.5, h * 0.5),
            Point::from_xy(w * 0.5, h * 0.5),
            w.max(h) * 0.85,
            vec![GradientStop::new(0.0, c0), GradientStop::new(1.0, c1)],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            let mut paint = Paint::default();
            paint.shader = bg_grad;
            if let Some(r) = Rect::from_xywh(0.0, 0.0, w, h) {
                ctx.pm.fill_rect(r, &paint, Transform::identity(), None);
            }
        }
    }

    render_desk_paper_shadow(ctx.pm, u, final_x, final_y, final_w, final_h, prg_f, shadow_val, style, dir);

    match style {
        "quad" => {
            let pw = final_w * 0.5;
            let ph = final_h * 0.5;
            let sw_p = sw * 0.5;
            let sh_p = sh * 0.5;
            let p1 = ease_spring_damped(sg(prg, 0.06, 0.48));
            let ang1 = (1.0 - p1) * std::f64::consts::PI;
            let p2 = ease_spring_damped(sg(prg, 0.46, 0.90));
            let ang2 = (1.0 - p2) * std::f64::consts::PI;

            draw_image_subrect(ctx.pm, img, 0.0, 0.0, sw_p, sh_p, final_x, final_y, pw + 0.5, ph + 0.5, 1.0);
            render_flap_cast_shadow_x(ctx.pm, u, final_x + pw, final_y, pw, ph, ang1, 1.0, shadow_val);
            render_strip_panel_x(ctx.pm, img, w, h, u, sw_p, 0.0, sw_p, sh_p, final_x + pw, final_y, pw, ph, ang1, 1.0, depth_val, crease_val, paper_style);
            render_flap_cast_shadow_y(ctx.pm, u, final_x, final_y + ph, pw, ph, ang2, 1.0, shadow_val);
            render_strip_panel_y(ctx.pm, img, w, h, u, 0.0, sh_p, sw_p, sh_p, final_x, final_y + ph, pw, ph, ang2, 1.0, depth_val, crease_val, paper_style);
            if ang1 < 0.1 {
                render_strip_panel_y(ctx.pm, img, w, h, u, sw_p, sh_p, sw_p, sh_p, final_x + pw, final_y + ph, pw, ph, ang2, 1.0, depth_val, crease_val, paper_style);
            } else {
                render_strip_panel_x(ctx.pm, img, w, h, u, sw_p, sh_p, sw_p, sh_p, final_x + pw, final_y + ph, pw, ph, ang1, 1.0, depth_val, crease_val, paper_style);
            }
            if crease_val > 0.0 {
                fill_rect_rgba(ctx.pm, final_x + pw - 0.7 * u, final_y, 1.4 * u, final_h, [0, 0, 0, 255], 0.35 * crease_val);
                fill_rect_rgba(ctx.pm, final_x, final_y + ph - 0.7 * u, final_w, 1.4 * u, [0, 0, 0, 255], 0.35 * crease_val);
            }
        }
        "gate" => {
            let pw_l = final_w * 0.25;
            let pw_r = final_w * 0.25;
            let pw_c = final_w * 0.50;
            let sw_l = sw * 0.25;
            let sw_r = sw * 0.25;
            let sw_c = sw * 0.50;
            let p_l = ease_spring_damped(sg(prg, 0.08, 0.78));
            let ang_l = (1.0 - p_l) * std::f64::consts::PI;
            let p_r = ease_spring_damped(sg(prg, 0.12, 0.82));
            let ang_r = (1.0 - p_r) * std::f64::consts::PI;

            draw_image_subrect(ctx.pm, img, sw_l, 0.0, sw_c, sh, final_x + pw_l, final_y, pw_c + 0.5, final_h, 1.0);
            render_flap_cast_shadow_x(ctx.pm, u, final_x + pw_l, final_y, pw_l, final_h, ang_l, -1.0, shadow_val);
            render_flap_cast_shadow_x(ctx.pm, u, final_x + pw_l + pw_c, final_y, pw_r, final_h, ang_r, 1.0, shadow_val);
            render_strip_panel_x(ctx.pm, img, w, h, u, 0.0, 0.0, sw_l, sh, final_x + pw_l, final_y, pw_l, final_h, ang_l, -1.0, depth_val, crease_val, paper_style);
            render_strip_panel_x(ctx.pm, img, w, h, u, sw_l + sw_c, 0.0, sw_r, sh, final_x + pw_l + pw_c, final_y, pw_r, final_h, ang_r, 1.0, depth_val, crease_val, paper_style);
        }
        "accordion" => {
            let max_ang = 1.42_f64;
            let pa = ease_spring_damped(sg(prg, 0.08, 0.86));
            let cur_ang = max_ang * (1.0 - pa);
            if dir == "horizontal" {
                let pw = final_w * 0.25;
                let sw_p = sw * 0.25;
                draw_image_subrect(ctx.pm, img, 0.0, 0.0, sw_p, sh, final_x, final_y, pw + 0.5, final_h, 1.0);
                render_strip_panel_x(ctx.pm, img, w, h, u, sw_p, 0.0, sw_p, sh, final_x + pw, final_y, pw, final_h, cur_ang, 1.0, depth_val, crease_val, paper_style);
                render_strip_panel_x(ctx.pm, img, w, h, u, 2.0 * sw_p, 0.0, sw_p, sh, final_x + 2.0 * pw, final_y, pw, final_h, cur_ang * 0.9, 1.0, depth_val, crease_val, paper_style);
                render_strip_panel_x(ctx.pm, img, w, h, u, 3.0 * sw_p, 0.0, sw_p, sh, final_x + 3.0 * pw, final_y, pw, final_h, cur_ang * 0.8, 1.0, depth_val, crease_val, paper_style);
            } else {
                let ph = final_h * 0.25;
                let sh_p = sh * 0.25;
                draw_image_subrect(ctx.pm, img, 0.0, 0.0, sw, sh_p, final_x, final_y, final_w, ph + 0.5, 1.0);
                render_strip_panel_y(ctx.pm, img, w, h, u, 0.0, sh_p, sw, sh_p, final_x, final_y + ph, final_w, ph, cur_ang, 1.0, depth_val, crease_val, paper_style);
                render_strip_panel_y(ctx.pm, img, w, h, u, 0.0, 2.0 * sh_p, sw, sh_p, final_x, final_y + 2.0 * ph, final_w, ph, cur_ang * 0.9, 1.0, depth_val, crease_val, paper_style);
                render_strip_panel_y(ctx.pm, img, w, h, u, 0.0, 3.0 * sh_p, sw, sh_p, final_x, final_y + 3.0 * ph, final_w, ph, cur_ang * 0.8, 1.0, depth_val, crease_val, paper_style);
            }
        }
        _ => {
            // "trifold"
            let p1 = ease_spring_damped(sg(prg, 0.06, 0.50));
            let ang1 = (1.0 - p1) * std::f64::consts::PI;
            let p2 = ease_spring_damped(sg(prg, 0.44, 0.90));
            let ang2 = (1.0 - p2) * std::f64::consts::PI;
            if dir == "horizontal" {
                let pw = final_w / 3.0;
                let ph = final_h;
                let sw_p = sw / 3.0;
                draw_image_subrect(ctx.pm, img, sw_p, 0.0, sw_p, sh, final_x + pw, final_y, pw + 0.5, ph, 1.0);
                render_flap_cast_shadow_x(ctx.pm, u, final_x + pw, final_y, pw, ph, ang2, -1.0, shadow_val);
                render_flap_cast_shadow_x(ctx.pm, u, final_x + 2.0 * pw, final_y, pw, ph, ang1, 1.0, shadow_val);
                render_strip_panel_x(ctx.pm, img, w, h, u, 0.0, 0.0, sw_p, sh, final_x + pw, final_y, pw, ph, ang2, -1.0, depth_val, crease_val, paper_style);
                render_strip_panel_x(ctx.pm, img, w, h, u, 2.0 * sw_p, 0.0, sw_p, sh, final_x + 2.0 * pw, final_y, pw, ph, ang1, 1.0, depth_val, crease_val, paper_style);
            } else {
                let pw = final_w;
                let ph = final_h / 3.0;
                let sh_p = sh / 3.0;
                draw_image_subrect(ctx.pm, img, 0.0, sh_p, sw, sh_p, final_x, final_y + ph, pw, ph + 0.5, 1.0);
                render_flap_cast_shadow_y(ctx.pm, u, final_x, final_y + ph, pw, ph, ang2, -1.0, shadow_val);
                render_flap_cast_shadow_y(ctx.pm, u, final_x, final_y + 2.0 * ph, pw, ph, ang1, 1.0, shadow_val);
                render_strip_panel_y(ctx.pm, img, w, h, u, 0.0, 0.0, sw, sh_p, final_x, final_y + ph, pw, ph, ang2, -1.0, depth_val, crease_val, paper_style);
                render_strip_panel_y(ctx.pm, img, w, h, u, 0.0, 2.0 * sh_p, sw, sh_p, final_x, final_y + 2.0 * ph, pw, ph, ang1, 1.0, depth_val, crease_val, paper_style);
            }
        }
    }

    if prg >= 0.94 {
        let sheen_a = (((prg - 0.94) / 0.06 * std::f64::consts::PI).sin() * 0.09) as f32;
        if sheen_a > 0.0 {
            fill_rect_rgba(ctx.pm, final_x, final_y, final_w, final_h, [255, 255, 255, 255], sheen_a);
        }
    }
}

/* ================= Crumpled Paper Ball -> Uncrumple -> Reveal ================= */

fn h_n(a: f64, b: f64) -> f64 {
    ((a * 127.1 + b * 311.7).sin() * 43758.5453).fract().abs()
}

fn h_n3(a: f64, b: f64, s: f64) -> f64 {
    ((a * 127.1 + b * 311.7 + s * 173.3).sin() * 43758.5453).fract().abs()
}

fn ease_spring_crumple(t: f64) -> f64 {
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    let p = 0.35;
    let s = p / 4.0;
    1.0 - 2.0_f64.powf(-10.0 * t) * ((t - s) * std::f64::consts::TAU / p).sin()
}

fn clip_paper_mask(w: f32, h: f32, progress: f64, seed: f64) -> Option<Mask> {
    let t = ease_spring_crumple(progress) as f32;
    let n_pts = 32;
    let cx = w * 0.5;
    let cy = h * 0.5;
    let rx = w * 0.02;
    let ry = h * 0.02;
    let rw = w * 0.96;
    let rh = h * 0.96;
    let mut pb = PathBuilder::new();
    for i in 0..n_pts {
        let angle = (i as f64 / n_pts as f64) * std::f64::consts::TAU;
        let blob_r = w * 0.07 + h_n3(i as f64, 0.0, seed + 500.0) as f32 * w * 0.04;
        let cos_a = angle.cos() as f32;
        let sin_a = angle.sin() as f32;
        let blob_x = cx + cos_a * blob_r;
        let blob_y = cy + sin_a * blob_r;
        let rect_r = (if cos_a.abs() > 1e-5 {
            ((if cos_a > 0.0 { rx + rw - cx } else { rx - cx }) / cos_a).abs()
        } else {
            1e9
        })
        .min(if sin_a.abs() > 1e-5 {
            ((if sin_a > 0.0 { ry + rh - cy } else { ry - cy }) / sin_a).abs()
        } else {
            1e9
        });
        let rect_x = cx + cos_a * rect_r;
        let rect_y = cy + sin_a * rect_r;
        let px = blob_x + (rect_x - blob_x) * t;
        let py = blob_y + (rect_y - blob_y) * t;
        if i == 0 {
            pb.move_to(px, py);
        } else {
            pb.line_to(px, py);
        }
    }
    pb.close();
    let path = pb.finish()?;
    let mut mask = Mask::new(w.ceil() as u32, h.ceil() as u32)?;
    mask.fill_path(&path, FillRule::Winding, false, Transform::identity());
    Some(mask)
}

fn sc_crumple(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let progress = (t / d.max(0.05)).clamp(0.0, 1.0);
    let wrinkle = (ctx.p.wrinkle / 100.0) as f32;
    let shadow_amt = (ctx.p.shadow / 100.0) as f32;
    let bg_type = ctx.p.paper_bg.as_str();
    let seed = 42.0_f64;

    if bg_type != "clear" {
        let (c0, c1) = if bg_type == "clean" {
            (Color::from_rgba8(26, 26, 30, 255), Color::from_rgba8(10, 10, 10, 255))
        } else {
            (Color::from_rgba8(26, 26, 30, 255), Color::from_rgba8(12, 12, 15, 255))
        };
        if let Some(sh) = RadialGradient::new(
            Point::from_xy(w * 0.5, h * 0.4),
            Point::from_xy(w * 0.5, h * 0.5),
            w * 0.75,
            vec![GradientStop::new(0.0, c0), GradientStop::new(1.0, c1)],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            let mut paint = Paint::default();
            paint.shader = sh;
            if let Some(r) = Rect::from_xywh(0.0, 0.0, w, h) {
                ctx.pm.fill_rect(r, &paint, Transform::identity(), None);
            }
        }
    }

    if shadow_amt > 0.0 {
        let st = ease_spring_crumple(progress) as f32;
        let sw = w * 0.12 + (w * 0.85 - w * 0.12) * st;
        let sh_y = h * 0.08 + (h * 0.06 - h * 0.08) * st;
        let sy = h * 0.58 + (h * 0.92 - h * 0.58) * st;
        let op = shadow_amt * (0.4 + (0.15 - 0.4) * st);
        fill_ellipse(ctx.pm, w * 0.5, sy, sw * 0.5, sh_y * 0.5, [0, 0, 0, 255], op * 0.6);
        fill_ellipse(ctx.pm, w * 0.5, sy, sw * 0.5 + 15.0, sh_y * 0.5 + 8.0, [0, 0, 0, 255], op * 0.12);
    }

    let mask = clip_paper_mask(w, h, progress, seed);
    let mut layer = Pixmap::new(ctx.pm.width(), ctx.pm.height()).unwrap();

    if let Some(img) = ctx.p.asset_id.and_then(|id| ctx.assets.images.get(&id)) {
        let iw = img.width as f32;
        let ih = img.height as f32;
        let scale = (w / iw).max(h / ih);
        let dw = iw * scale;
        let dh = ih * scale;
        let dx = (w - dw) * 0.5;
        let dy = (h - dh) * 0.5;
        let img_x = dx / w;
        let img_y = dy / h;
        let img_w = dw / w;
        let img_h = dh / h;

        const GX: usize = 12;
        const GY: usize = 12;
        let t_sp = ease_spring_crumple(progress);
        let mid_jitter = (progress * std::f64::consts::PI).sin() * (1.0 - progress) * 0.015;
        let mut pts = Vec::with_capacity((GY + 1) * (GX + 1));

        for gy in 0..=GY {
            for gx in 0..=GX {
                let fx = img_x + (gx as f32 / GX as f32) * img_w;
                let fy = img_y + (gy as f32 / GY as f32) * img_h;
                let radius = 0.08 + h_n3(gx as f64, gy as f64, seed + 7.0) * 0.06;
                let angle = (gy as f64 / GY as f64 - 0.5).atan2(gx as f64 / GX as f64 - 0.5)
                    + (h_n3(gx as f64, gy as f64, seed) - 0.5) * 2.5;
                let dist = radius * (0.3 + h_n3(gx as f64, gy as f64, seed + 3.0) * 0.7);
                let cx = 0.5 + angle.cos() * dist;
                let cy = 0.5 + angle.sin() * dist;
                let jx = (h_n3(gx as f64, gy as f64, seed + 99.0) - 0.5) * mid_jitter;
                let jy = (h_n3(gx as f64, gy as f64, seed + 88.0) - 0.5) * mid_jitter;
                let px = (cx + (fx as f64 - cx) * t_sp + jx) as f32 * w;
                let py = (cy + (fy as f64 - cy) * t_sp + jy) as f32 * h;
                pts.push((
                    (gx as f32 / GX as f32) * iw,
                    (gy as f32 / GY as f32) * ih,
                    px,
                    py,
                ));
            }
        }

        for gy in 0..GY {
            for gx in 0..GX {
                let tl = pts[gy * (GX + 1) + gx];
                let tr = pts[gy * (GX + 1) + gx + 1];
                let bl = pts[(gy + 1) * (GX + 1) + gx];
                let br = pts[(gy + 1) * (GX + 1) + gx + 1];
                draw_tex_tri(&mut layer, img, tl.0, tl.1, tr.0, tr.1, br.0, br.1, tl.2, tl.3, tr.2, tr.3, br.2, br.3, 1.0);
                draw_tex_tri(&mut layer, img, tl.0, tl.1, br.0, br.1, bl.0, bl.1, tl.2, tl.3, br.2, br.3, bl.2, bl.3, 1.0);
            }
        }

        if wrinkle > 0.0 && progress < 0.95 {
            let wo = (1.0 - progress as f32) * wrinkle * 0.6;
            for i in 0..18 {
                let cx1 = h_n3(i as f64, 0.0, seed + 200.0) as f32 * w;
                let cy1 = h_n3(i as f64, 1.0, seed + 200.0) as f32 * h;
                let cx2 = h_n3(i as f64, 2.0, seed + 200.0) as f32 * w;
                let cy2 = h_n3(i as f64, 3.0, seed + 200.0) as f32 * h;
                let cpx = h_n3(i as f64, 4.0, seed + 200.0) as f32 * w;
                let cpy = h_n3(i as f64, 5.0, seed + 200.0) as f32 * h;

                let mut pb1 = PathBuilder::new();
                pb1.move_to(cx1, cy1);
                pb1.quad_to(cpx, cpy, cx2, cy2);
                if let Some(p1) = pb1.finish() {
                    let mut pnt = Paint::default();
                    pnt.set_color(color_u8([0, 0, 0, 255], wo * 0.4));
                    pnt.anti_alias = true;
                    let lw = (1.5 + h_n(i as f64, seed) as f32 * 2.0) * (1.0 - progress as f32);
                    layer.stroke_path(&p1, &pnt, &Stroke { width: lw, ..Default::default() }, Transform::identity(), None);
                }
                let mut pb2 = PathBuilder::new();
                pb2.move_to(cx1 + 1.0, cy1 + 1.0);
                pb2.quad_to(cpx + 1.0, cpy + 1.0, cx2 + 1.0, cy2 + 1.0);
                if let Some(p2) = pb2.finish() {
                    let mut pnt = Paint::default();
                    pnt.set_color(color_u8([255, 255, 255, 255], wo * 0.15));
                    pnt.anti_alias = true;
                    let lw = (0.8 + h_n(i as f64, seed) as f32) * (1.0 - progress as f32);
                    layer.stroke_path(&p2, &pnt, &Stroke { width: lw, ..Default::default() }, Transform::identity(), None);
                }
            }
        }
    } else {
        fill_rect_rgba(&mut layer, w * 0.1, h * 0.1, w * 0.8, h * 0.8, [26, 26, 30, 255], 1.0);
        draw_text(
            &mut layer,
            "Upload an image to reveal",
            w * 0.5,
            h * 0.5,
            FontSpec::archivo(700, 22.0 * u, 0.0),
            parse_hex_color(crate::model::brand::LIME),
            TextDrawOpts { align: Align::Center, alpha: 0.6, shadow: false },
        );
    }

    if progress < 0.4 {
        let ball_opacity = (1.0 - progress as f32 / 0.4) * 0.35;
        fill_rect_rgba(&mut layer, 0.0, 0.0, w, h, [245, 240, 232, 255], ball_opacity);
    }

    ctx.pm.draw_pixmap(0, 0, layer.as_ref(), &tiny_skia::PixmapPaint::default(), Transform::identity(), mask.as_ref());
}
