use tiny_skia::{
    Paint, PathBuilder, Pixmap, Stroke, StrokeDash, Transform,
};

use crate::media::DecodedImage;
use crate::model::{
    add_keyframe, eval_prop, Clip, ClipKind, Easing, FitMode, PuppetMode,
    PuppetPin, TemplateParams,
};
use crate::render::{color_u8, fill_circle, fill_rect_rgba, RenderCtx};
use crate::text::{draw_text, measure_text, Align, FontSpec, TextDrawOpts};

#[derive(Debug, Clone, Copy)]
pub struct ImgRect {
    pub dx: f32,
    pub dy: f32,
    pub dw: f32,
    pub dh: f32,
    pub iw: f32,
    pub ih: f32,
}

pub fn puppet_img_rect(img: Option<&DecodedImage>, w: f32, h: f32, fit: FitMode) -> ImgRect {
    let Some(im) = img else {
        return ImgRect {
            dx: w * 0.1,
            dy: h * 0.1,
            dw: w * 0.8,
            dh: h * 0.8,
            iw: 800.0,
            ih: 800.0,
        };
    };
    let iw = im.width.max(1) as f32;
    let ih = im.height.max(1) as f32;
    let (dw, dh) = crate::render::vfit(iw, ih, w, h, fit);
    ImgRect {
        dx: (w - dw) * 0.5,
        dy: (h - dh) * 0.5,
        dw,
        dh,
        iw,
        ih,
    }
}

#[derive(Debug, Clone)]
pub struct EvalPin {
    pub id: u32,
    pub name: String,
    pub rx: f64,
    pub ry: f64,
    pub x: f64,
    pub y: f64,
    pub rot: f64,
}

pub fn eval_pins(clip: Option<&Clip>, p_obj: &TemplateParams, lt: f64) -> Vec<EvalPin> {
    let spd = if p_obj.pin_speed > 0.0 {
        p_obj.pin_speed
    } else {
        1.0
    };
    let mut t_eval = lt * spd;
    if p_obj.pin_loop {
        if let Some(c) = clip {
            let mut max_t = 0.0_f64;
            for (k, arr) in &c.kf {
                if k.starts_with("pin.") && !arr.is_empty() {
                    max_t = max_t.max(arr.last().unwrap().t);
                }
            }
            if max_t > 0.05 {
                t_eval %= max_t;
            }
        }
    }

    p_obj
        .pins
        .iter()
        .map(|pin| {
            let kx = format!("pin.{}.x", pin.id);
            let ky = format!("pin.{}.y", pin.id);
            let kr = format!("pin.{}.r", pin.id);
            let x = clip
                .and_then(|c| c.kf.get(&kx).filter(|a| !a.is_empty()).map(|_| eval_prop(c, &kx, t_eval)))
                .unwrap_or(pin.x);
            let y = clip
                .and_then(|c| c.kf.get(&ky).filter(|a| !a.is_empty()).map(|_| eval_prop(c, &ky, t_eval)))
                .unwrap_or(pin.y);
            let rot = clip
                .and_then(|c| c.kf.get(&kr).filter(|a| !a.is_empty()).map(|_| eval_prop(c, &kr, t_eval)))
                .unwrap_or(pin.rot);
            EvalPin {
                id: pin.id,
                name: pin.name.clone(),
                rx: pin.rx,
                ry: pin.ry,
                x,
                y,
                rot,
            }
        })
        .collect()
}

pub fn mls_deform(vx: f64, vy: f64, evald: &[EvalPin], asp: f64, stiffness: f64) -> (f64, f64) {
    let n = evald.len();
    if n == 0 {
        return (vx, vy);
    }
    let vx_a = vx * asp;
    let vy_a = vy;

    if n == 1 {
        let p0 = &evald[0];
        let dx = vx_a - p0.rx * asp;
        let dy = vy_a - p0.ry;
        let ang = p0.rot.to_radians();
        let ca = ang.cos();
        let sa = ang.sin();
        let rx_a = dx * ca - dy * sa + p0.x * asp;
        let ry_a = dx * sa + dy * ca + p0.y;
        return (rx_a / asp, ry_a);
    }

    let alpha = if stiffness > 0.0 { stiffness } else { 2.2 };
    let eps = 0.0005;
    let mut w_sum = 0.0;
    let mut px_star = 0.0;
    let mut py_star = 0.0;
    let mut qx_star = 0.0;
    let mut qy_star = 0.0;
    let mut ws = vec![0.0; n];

    for (i, pi) in evald.iter().enumerate() {
        let ddx = vx_a - pi.rx * asp;
        let ddy = vy_a - pi.ry;
        let d2 = ddx * ddx + ddy * ddy + eps;
        let wi = 1.0 / d2.powf(alpha);
        ws[i] = wi;
        w_sum += wi;
        px_star += wi * (pi.rx * asp);
        py_star += wi * pi.ry;
        qx_star += wi * (pi.x * asp);
        qy_star += wi * pi.y;
    }

    px_star /= w_sum;
    py_star /= w_sum;
    qx_star /= w_sum;
    qy_star /= w_sum;

    let ux = vx_a - px_star;
    let uy = vy_a - py_star;
    let len_u = ux.hypot(uy);

    let mut fx = 0.0;
    let mut fy = 0.0;
    for (j, pj) in evald.iter().enumerate() {
        let wj = ws[j];
        let phx = pj.rx * asp - px_star;
        let phy = pj.ry - py_star;
        let qhx = pj.x * asp - qx_star;
        let qhy = pj.y - qy_star;
        let c1 = phx * ux + phy * uy;
        let c2 = -phy * ux + phx * uy;
        fx += wj * (qhx * c1 - qhy * c2);
        fy += wj * (qhy * c1 + qhx * c2);
    }

    let len_f = fx.hypot(fy);
    if len_f > 1e-8 && len_u > 1e-8 {
        let s = len_u / len_f;
        fx *= s;
        fy *= s;
    } else {
        fx = ux;
        fy = uy;
    }

    let mut res_x = fx + qx_star;
    let mut res_y = fy + qy_star;

    for (k, pk) in evald.iter().enumerate() {
        if pk.rot.abs() < 0.01 {
            continue;
        }
        let ang_k = pk.rot.to_radians();
        let ck = ang_k.cos();
        let sk = ang_k.sin();
        let qkx = pk.x * asp;
        let qky = pk.y;
        let rel_x = res_x - qkx;
        let rel_y = res_y - qky;
        let rot_x = qkx + rel_x * ck - rel_y * sk;
        let rot_y = qky + rel_x * sk + rel_y * ck;
        let infl = ws[k] / w_sum;
        res_x += (rot_x - res_x) * infl;
        res_y += (rot_y - res_y) * infl;
    }

    (res_x / asp, res_y)
}

#[derive(Debug, Clone, Copy)]
pub struct GridVertex {
    pub sx: f32,
    pub sy: f32,
    pub dx: f32,
    pub dy: f32,
}

pub fn build_deformed_grid(
    p_obj: &TemplateParams,
    clip: Option<&Clip>,
    lt: f64,
    rect: ImgRect,
) -> (Vec<Vec<GridVertex>>, usize, Vec<EvalPin>) {
    let g = p_obj.grid_size.clamp(6, 28);
    let evald = eval_pins(clip, p_obj, lt);
    let asp = rect.dw as f64 / (rect.dh.max(1.0) as f64);
    let stiff = p_obj.stiffness;
    let mut grid = Vec::with_capacity(g + 1);
    for gy in 0..=g {
        let mut row = Vec::with_capacity(g + 1);
        let ny = gy as f64 / g as f64;
        for gx in 0..=g {
            let nx = gx as f64 / g as f64;
            let def = mls_deform(nx, ny, &evald, asp, stiff);
            row.push(GridVertex {
                sx: nx as f32 * rect.iw,
                sy: ny as f32 * rect.ih,
                dx: rect.dx + def.0 as f32 * rect.dw,
                dy: rect.dy + def.1 as f32 * rect.dh,
            });
        }
        grid.push(row);
    }
    (grid, g, evald)
}

/// Fast software barycentric textured triangle rasterizer directly onto `Pixmap`
/// (with 0.65px centroid expansion to eliminate hairline gaps between mesh triangles).
#[allow(clippy::too_many_arguments)]
pub fn draw_tex_tri(
    pm: &mut Pixmap,
    img: &DecodedImage,
    sx0: f32,
    sy0: f32,
    sx1: f32,
    sy1: f32,
    sx2: f32,
    sy2: f32,
    dx0: f32,
    dy0: f32,
    dx1: f32,
    dy1: f32,
    dx2: f32,
    dy2: f32,
    alpha: f32,
) {
    if alpha <= 0.001 {
        return;
    }
    // Expand dest triangle slightly from centroid to prevent hairline seams
    let cx = (dx0 + dx1 + dx2) / 3.0;
    let cy = (dy0 + dy1 + dy2) / 3.0;
    let exp = |px: f32, py: f32| -> (f32, f32) {
        let lx = px - cx;
        let ly = py - cy;
        let l = lx.hypot(ly).max(1.0);
        (px + (lx / l) * 0.65, py + (ly / l) * 0.65)
    };
    let (ex0, ey0) = exp(dx0, dy0);
    let (ex1, ey1) = exp(dx1, dy1);
    let (ex2, ey2) = exp(dx2, dy2);

    let area = (ex1 - ex0) * (ey2 - ey0) - (ey1 - ey0) * (ex2 - ex0);
    if area.abs() < 1e-4 {
        return;
    }
    let inv_area = 1.0 / area;

    let pm_w = pm.width() as i32;
    let pm_h = pm.height() as i32;
    let min_x = (ex0.min(ex1).min(ex2).floor() as i32).max(0);
    let max_x = (ex0.max(ex1).max(ex2).ceil() as i32).min(pm_w - 1);
    let min_y = (ey0.min(ey1).min(ey2).floor() as i32).max(0);
    let max_y = (ey0.max(ey1).max(ey2).ceil() as i32).min(pm_h - 1);
    if min_x > max_x || min_y > max_y {
        return;
    }

    let img_w = img.width as i32;
    let img_h = img.height as i32;
    let src = &img.premul_rgba;
    let dst = pm.data_mut();

    for py in min_y..=max_y {
        let fy = py as f32 + 0.5;
        for px in min_x..=max_x {
            let fx = px as f32 + 0.5;
            let w0 = ((ex1 - fx) * (ey2 - fy) - (ey1 - fy) * (ex2 - fx)) * inv_area;
            let w1 = ((ex2 - fx) * (ey0 - fy) - (ey2 - fy) * (ex0 - fx)) * inv_area;
            let w2 = 1.0 - w0 - w1;
            if w0 < -0.002 || w1 < -0.002 || w2 < -0.002 {
                continue;
            }
            let su = (w0 * sx0 + w1 * sx1 + w2 * sx2).clamp(0.0, (img_w - 1) as f32);
            let sv = (w0 * sy0 + w1 * sy1 + w2 * sy2).clamp(0.0, (img_h - 1) as f32);

            let x0 = su.floor() as i32;
            let y0 = sv.floor() as i32;
            let x1 = (x0 + 1).min(img_w - 1);
            let y1 = (y0 + 1).min(img_h - 1);
            let tx = su - x0 as f32;
            let ty = sv - y0 as f32;

            let i00 = ((y0 * img_w + x0) * 4) as usize;
            let i10 = ((y0 * img_w + x1) * 4) as usize;
            let i01 = ((y1 * img_w + x0) * 4) as usize;
            let i11 = ((y1 * img_w + x1) * 4) as usize;

            let w00 = (1.0 - tx) * (1.0 - ty);
            let w10 = tx * (1.0 - ty);
            let w01 = (1.0 - tx) * ty;
            let w11 = tx * ty;

            let sr = (src[i00] as f32 * w00 + src[i10] as f32 * w10 + src[i01] as f32 * w01 + src[i11] as f32 * w11) * alpha;
            let sg = (src[i00 + 1] as f32 * w00 + src[i10 + 1] as f32 * w10 + src[i01 + 1] as f32 * w01 + src[i11 + 1] as f32 * w11) * alpha;
            let sb = (src[i00 + 2] as f32 * w00 + src[i10 + 2] as f32 * w10 + src[i01 + 2] as f32 * w01 + src[i11 + 2] as f32 * w11) * alpha;
            let sa = (src[i00 + 3] as f32 * w00 + src[i10 + 3] as f32 * w10 + src[i01 + 3] as f32 * w01 + src[i11 + 3] as f32 * w11) * alpha / 255.0;

            let didx = ((py * pm_w + px) * 4) as usize;
            let inv = 1.0 - sa.clamp(0.0, 1.0);
            dst[didx] = (sr + dst[didx] as f32 * inv).round().clamp(0.0, 255.0) as u8;
            dst[didx + 1] = (sg + dst[didx + 1] as f32 * inv).round().clamp(0.0, 255.0) as u8;
            dst[didx + 2] = (sb + dst[didx + 2] as f32 * inv).round().clamp(0.0, 255.0) as u8;
            dst[didx + 3] = (sa * 255.0 + dst[didx + 3] as f32 * inv).round().clamp(0.0, 255.0) as u8;
        }
    }
}

pub fn render_scene(ctx: &mut RenderCtx<'_>, t: f64, _d: f64) {
    let img_opt = ctx.p.asset_id.and_then(|id| ctx.assets.images.get(&id));
    let Some(img) = img_opt else {
        let u = ctx.u;
        let w = ctx.w;
        let h = ctx.h;
        fill_rect_rgba(ctx.pm, w * 0.15, h * 0.15, w * 0.7, h * 0.7, [24, 24, 28, 255], 1.0);
        draw_text(
            ctx.pm,
            "Puppet Pin Warp",
            w * 0.5,
            h * 0.5 - 22.0 * u,
            FontSpec::archivo(700, 28.0 * u, 0.0),
            [232, 121, 249, 255],
            TextDrawOpts { align: Align::Center, alpha: 1.0, shadow: false },
        );
        draw_text(
            ctx.pm,
            "Upload a photo in Inspector (or convert an Image clip)",
            w * 0.5,
            h * 0.5 + 20.0 * u,
            FontSpec::archivo(600, 18.0 * u, 0.0),
            [155, 173, 156, 255],
            TextDrawOpts { align: Align::Center, alpha: 1.0, shadow: false },
        );
        return;
    };

    let lt = ctx
        .clip
        .map(|c| (t - c.trim).max(0.0))
        .unwrap_or(t);
    let rect = puppet_img_rect(Some(img), ctx.w, ctx.h, ctx.p.fit.unwrap_or(FitMode::Contain));
    let (grid, g, _) = build_deformed_grid(ctx.p, ctx.clip, lt, rect);

    for gy in 0..g {
        for gx in 0..g {
            let tl = grid[gy][gx];
            let tr = grid[gy][gx + 1];
            let bl = grid[gy + 1][gx];
            let br = grid[gy + 1][gx + 1];
            draw_tex_tri(ctx.pm, img, tl.sx, tl.sy, tr.sx, tr.sy, br.sx, br.sy, tl.dx, tl.dy, tr.dx, tr.dy, br.dx, br.dy, 1.0);
            draw_tex_tri(ctx.pm, img, tl.sx, tl.sy, br.sx, br.sy, bl.sx, bl.sy, tl.dx, tl.dy, br.dx, br.dy, bl.dx, bl.dy, 1.0);
        }
    }
}

pub fn draw_puppet_overlay(
    pm: &mut Pixmap,
    c: &Clip,
    w: f32,
    h: f32,
    t: f64,
    assets: &crate::media::AssetStore,
) {
    if c.kind != ClipKind::Anim {
        return;
    }
    let Some(ref p_obj) = c.anim else { return };
    if p_obj.tpl != "puppet" {
        return;
    }
    if t < c.start - 1e-6 || t >= c.start + c.dur {
        return;
    }
    if !p_obj.show_pins && !p_obj.show_mesh {
        return;
    }

    let lt = t - c.start;
    let img_opt = p_obj.asset_id.and_then(|id| assets.images.get(&id));
    let rect = puppet_img_rect(img_opt, w, h, p_obj.fit.unwrap_or(FitMode::Contain));
    let (grid, g, evald) = build_deformed_grid(p_obj, Some(c), lt, rect);

    let tf_x = eval_prop(c, "x", lt) as f32;
    let tf_y = eval_prop(c, "y", lt) as f32;
    let tf_s = eval_prop(c, "s", lt) as f32;
    let tf_r = eval_prop(c, "r", lt) as f32;
    let xf = Transform::from_translate(-w * 0.5, -h * 0.5)
        .post_scale(tf_s, tf_s)
        .post_rotate(tf_r)
        .post_translate(w * 0.5 + tf_x / 100.0 * w, h * 0.5 + tf_y / 100.0 * h);

    if p_obj.show_mesh {
        let mut pb = PathBuilder::new();
        for gy in 0..=g {
            for gx in 0..g {
                pb.move_to(grid[gy][gx].dx, grid[gy][gx].dy);
                pb.line_to(grid[gy][gx + 1].dx, grid[gy][gx + 1].dy);
            }
        }
        for gx in 0..=g {
            for gy in 0..g {
                pb.move_to(grid[gy][gx].dx, grid[gy][gx].dy);
                pb.line_to(grid[gy + 1][gx].dx, grid[gy + 1][gx].dy);
            }
        }
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color(color_u8([56, 189, 248, 255], 0.28));
            paint.anti_alias = true;
            pm.stroke_path(&path, &paint, &Stroke { width: 1.0, ..Default::default() }, xf, None);
        }
    }

    if p_obj.show_pins {
        let is_place = p_obj.puppet_mode == PuppetMode::Place;
        for p in &evald {
            let px_local = rect.dx + (if is_place { p.rx } else { p.x }) as f32 * rect.dw;
            let py_local = rect.dy + (if is_place { p.ry } else { p.y }) as f32 * rect.dh;
            let rx_local = rect.dx + p.rx as f32 * rect.dw;
            let ry_local = rect.dy + p.ry as f32 * rect.dh;
            let is_sel = p_obj.sel_pin == Some(p.id);

            let mut pt = tiny_skia::Point::from_xy(px_local, py_local);
            xf.map_point(&mut pt);
            let mut rt = tiny_skia::Point::from_xy(rx_local, ry_local);
            xf.map_point(&mut rt);

            if !is_place && (pt.x - rt.x).hypot(pt.y - rt.y) > 2.0 {
                let mut pb = PathBuilder::new();
                pb.move_to(rt.x, rt.y);
                pb.line_to(pt.x, pt.y);
                if let Some(path) = pb.finish() {
                    let mut paint = Paint::default();
                    paint.set_color(color_u8([232, 121, 249, 255], 0.55));
                    let stroke = Stroke {
                        width: 1.5,
                        dash: StrokeDash::new(vec![4.0, 4.0], 0.0),
                        ..Default::default()
                    };
                    pm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
                }
                fill_circle(pm, rt.x, rt.y, 3.0, [255, 255, 255, 255], 0.4);
            }

            let head_col = if is_sel { [200, 242, 58, 255] } else { [232, 121, 249, 255] };
            let r_pin = if is_sel { 9.0 } else { 7.0 };
            fill_circle(pm, pt.x, pt.y, r_pin, head_col, 1.0);
            crate::render::stroke_arc(pm, pt.x, pt.y, r_pin, 0.0, std::f32::consts::TAU, [10, 10, 12, 255], 1.0, 2.0, None, false);

            if is_sel && !is_place {
                let r_rad = ((p.rot as f32) - 90.0).to_radians();
                let hx = pt.x + r_rad.cos() * 26.0;
                let hy = pt.y + r_rad.sin() * 26.0;
                let mut pb = PathBuilder::new();
                pb.move_to(pt.x, pt.y);
                pb.line_to(hx, hy);
                if let Some(path) = pb.finish() {
                    let mut paint = Paint::default();
                    paint.set_color(color_u8([200, 242, 58, 255], 1.0));
                    pm.stroke_path(&path, &paint, &Stroke { width: 2.0, ..Default::default() }, Transform::identity(), None);
                }
                fill_circle(pm, hx, hy, 5.0, [56, 189, 248, 255], 1.0);
            }

            let font = FontSpec::archivo(700, 11.0, 0.0);
            let tw = measure_text(&p.name, font) + 8.0;
            fill_rect_rgba(pm, pt.x + 11.0, pt.y - 9.0, tw, 16.0, [10, 10, 12, 255], 0.8);
            draw_text(
                pm,
                &p.name,
                pt.x + 15.0,
                pt.y + 3.0,
                font,
                if is_sel { [200, 242, 58, 255] } else { [242, 245, 234, 255] },
                TextDrawOpts::default(),
            );
        }
    }
}

pub fn add_body_rig(p_obj: &mut TemplateParams) {
    let rig = [
        ("Head", 0.50, 0.15),
        ("Chest", 0.50, 0.35),
        ("Shoulder L", 0.36, 0.32),
        ("Elbow L", 0.25, 0.48),
        ("Hand L", 0.18, 0.63),
        ("Shoulder R", 0.64, 0.32),
        ("Elbow R", 0.75, 0.48),
        ("Hand R", 0.82, 0.63),
        ("Hips", 0.50, 0.58),
    ];
    for (name, rx, ry) in rig {
        let id = p_obj.pin_nid.max(1);
        p_obj.pin_nid = id + 1;
        p_obj.pins.push(PuppetPin {
            id,
            name: name.into(),
            rx,
            ry,
            x: rx,
            y: ry,
            rot: 0.0,
            pinned: false,
        });
    }
    if p_obj.sel_pin.is_none() {
        p_obj.sel_pin = p_obj.pins.first().map(|p| p.id);
    }
    p_obj.puppet_mode = PuppetMode::Animate;
}

pub fn apply_wave_preset(c: &mut Clip) -> Option<String> {
    let (wp_id, wp_name, rx, ry) = {
        let anim = c.anim.as_ref()?;
        let wp = anim
            .sel_pin
            .and_then(|sid| anim.pins.iter().find(|p| p.id == sid))
            .or_else(|| anim.pins.first())?;
        (wp.id, wp.name.clone(), wp.rx, wp.ry)
    };
    let kx = format!("pin.{wp_id}.x");
    let ky = format!("pin.{wp_id}.y");
    c.kf.remove(&kx);
    c.kf.remove(&ky);
    let cyc = c.dur.min(1.6);
    let d0 = 0.06;
    add_keyframe(c, &kx, 0.0, rx, Some(Easing::Smooth));
    add_keyframe(c, &ky, 0.0, ry, Some(Easing::Smooth));
    add_keyframe(c, &kx, cyc * 0.25, rx - d0, Some(Easing::Smooth));
    add_keyframe(c, &ky, cyc * 0.25, ry - 0.06, Some(Easing::Smooth));
    add_keyframe(c, &kx, cyc * 0.50, rx + d0, Some(Easing::Smooth));
    add_keyframe(c, &ky, cyc * 0.50, ry - 0.09, Some(Easing::Smooth));
    add_keyframe(c, &kx, cyc * 0.75, rx - d0, Some(Easing::Smooth));
    add_keyframe(c, &ky, cyc * 0.75, ry - 0.05, Some(Easing::Smooth));
    add_keyframe(c, &kx, cyc, rx, Some(Easing::Smooth));
    add_keyframe(c, &ky, cyc, ry, Some(Easing::Smooth));
    if let Some(ref mut anim) = c.anim {
        anim.pin_loop = true;
        anim.puppet_mode = PuppetMode::Animate;
    }
    Some(wp_name)
}
