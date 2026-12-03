use std::sync::OnceLock;

use tiny_skia::{
    BlendMode, Color, FillRule, FilterQuality, GradientStop, LineCap, LineJoin, LinearGradient,
    Mask, Paint, PathBuilder, Pixmap, PixmapPaint, Point, RadialGradient, Rect, SpreadMode, Stroke,
    Transform,
};

use crate::model::{brand, cl, ebk, eio, eo, parse_hex_color, sg};
use crate::render::{
    color_u8, draw_deco, draw_image_rect, draw_logo_tl, draw_mark, draw_pill, draw_shim,
    draw_stamp_rings, fill_circle, fill_rect_rgba, fill_round_rect, round_rect_path, stroke_arc,
    stroke_round_rect, RenderCtx,
};
use crate::text::{
    block_layout, draw_hl_text, draw_lines_block, draw_text, measure_text, Align, BlockOpts,
    FontSpec, TextDrawOpts,
};

struct MapCache {
    lon: Vec<f32>,
    lat: Vec<f32>,
    h: Vec<f32>,
    ci: Vec<u16>,
    ri: Vec<u16>,
}

static WORLD_MAP: OnceLock<MapCache> = OnceLock::new();

fn world_map() -> &'static MapCache {
    WORLD_MAP.get_or_init(|| {
        let bytes = include_bytes!("../../assets/world_map.bin");
        let mut lon = Vec::new();
        let mut lat = Vec::new();
        let mut h = Vec::new();
        let mut ci = Vec::new();
        let mut ri = Vec::new();
        for r in 0..280u16 {
            for c in 0..720u16 {
                let k = (r as usize) * 720 + (c as usize);
                if (bytes[k >> 3] & (128 >> (k & 7))) != 0 {
                    lon.push(-180.0 + 0.5 * (c as f32 + 0.5));
                    lat.push(82.0 - 0.5 * (r as f32 + 0.5));
                    let hv = ((c as u32).wrapping_mul(73856093) ^ (r as u32).wrapping_mul(19349663)) % 1000;
                    h.push(hv as f32 / 1000.0);
                    ci.push(c);
                    ri.push(r);
                }
            }
        }
        MapCache { lon, lat, h, ci, ri }
    })
}

pub fn render(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    match ctx.p.tpl.as_str() {
        "head" => sc_head(ctx, t, d),
        "lower" => sc_lower(ctx, t, d),
        "banner" => sc_banner(ctx, t, d),
        "num" => sc_num(ctx, t, d),
        "sting" => sc_sting(ctx, t, d),
        "trans" => sc_trans(ctx, t, d),
        "quote" => sc_quote(ctx, t, d),
        "ticker" => sc_ticker(ctx, t, d),
        "recap" => sc_recap(ctx, t, d),
        "ytrecap" => sc_ytrecap(ctx, t, d),
        "ytexplain" => sc_ytexplain(ctx, t, d),
        "spin" => sc_spin(ctx, t, d),
        "chartline" => sc_chartline(ctx, t, d),
        "chartbar" => sc_chartbar(ctx, t, d),
        "chartdonut" => sc_chartdonut(ctx, t, d),
        "newspaper" => sc_newspaper(ctx, t, d),
        "newshl" => sc_newshl(ctx, t, d),
        "map" => sc_map(ctx, t, d),
        "scroll" => sc_scroll(ctx, t, d),
        "card" => sc_card(ctx),
        "logobug" => sc_logobug(ctx, t, d),
        _ => {}
    }
}

fn sc_card(ctx: &mut RenderCtx<'_>) {
    let bg = parse_hex_color(&ctx.theme.bg);
    let hl = parse_hex_color(&ctx.theme.hl);
    fill_rect_rgba(ctx.pm, 0.0, 0.0, ctx.w, ctx.h, bg, 1.0);
    draw_shim(ctx.pm, ctx.w, ctx.h, hl, 1.0);
}

fn sc_logobug(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let a = (eo(sg(t, 0.0, 0.5)) * (1.0 - sg(t, d - 0.4, d))) as f32;
    let z = ctx.w.min(ctx.h) * 0.036;
    let x = ctx.w.min(ctx.h) * 0.05;
    let y = ctx.w.min(ctx.h) * 0.06;
    let hl = parse_hex_color(&ctx.theme.hl);
    let head = parse_hex_color(&ctx.theme.head);
    let ink = parse_hex_color(brand::INK);
    draw_mark(ctx.pm, x, y, z, Some(hl), ink, 1.0, a);
    draw_text(
        ctx.pm,
        "TECH UNWIND",
        x + z * 1.35,
        y + z * 0.74,
        FontSpec::archivo(800, z * 0.46, -0.02 * z),
        head,
        TextDrawOpts {
            align: Align::Left,
            alpha: a,
            shadow: false,
        },
    );
}

fn sc_head(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let m = 64.0 * u;
    let b = block_layout(
        &ctx.p.head,
        BlockOpts {
            w: if w > h { w * 0.74 } else { w - 2.0 * m },
            h: h * 0.6,
            s0: (if w > h { 150.0 } else { 128.0 }) * u,
            s1: 34.0 * u,
            ..Default::default()
        },
    );
    let y = h - m * 1.7 - b.total_h;
    let q = sg(t, d - 0.7, d - 0.1) as f32;
    draw_deco(ctx, None, None, 0.0, None, None);
    draw_logo_tl(ctx, (sg(t, 0.1, 0.6) * (1.0 - sg(t, d - 0.4, d))) as f32);
    let head_col = parse_hex_color(&ctx.theme.head);
    let hl_col = parse_hex_color(&ctx.theme.hl);
    draw_lines_block(ctx.pm, &b, m, y, head_col, hl_col, Align::Left, w, u, |i, _| {
        let p = eo(sg(t, 0.3 + i as f64 * 0.14, 1.0 + i as f64 * 0.14)) as f32;
        (1.0, (1.0 - p) * b.size * 1.05 - q * b.size * 1.05)
    });
    let bar_w = 150.0 * u * eo(sg(t, 1.1, 1.7)) as f32 * (1.0 - q);
    fill_rect_rgba(ctx.pm, m, y - 34.0 * u, bar_w, 10.0 * u, hl_col, 1.0);
}

fn sc_lower(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let ch = 118.0 * u;
    let m = 64.0 * u;
    let x = m;
    let y = ctx.h - m - ch * 1.3;
    let tp = (eo(sg(t, 0.1, 0.7)) * (1.0 - eo(sg(t, d - 0.5, d - 0.05)))) as f32;
    let bp = (eo(sg(t, 0.45, 1.05)) * (1.0 - eo(sg(t, d - 0.9, d - 0.4)))) as f32;
    let ns = 44.0 * u;
    let rs = 27.0 * u;
    let head_up = ctx.p.head.to_uppercase();
    let nw = measure_text(&head_up, FontSpec::archivo(900, ns, -1.0));
    let rw = measure_text(&ctx.p.sub, FontSpec::archivo(700, rs, 0.0));
    let bw = nw.max(rw) + 56.0 * u;

    if bp > 0.005 {
        let vis_w = bw * bp;
        if let Some(rect) = Rect::from_xywh(x + ch, y, vis_w, ch) {
            let mut mask = Mask::new(ctx.pm.width(), ctx.pm.height()).unwrap();
            let mut pb = PathBuilder::new();
            pb.push_rect(rect);
            if let Some(path) = pb.finish() {
                mask.fill_path(&path, FillRule::Winding, false, Transform::identity());
            }
            let mut tmp = Pixmap::new(ctx.pm.width(), ctx.pm.height()).unwrap();
            let head_col = parse_hex_color(&ctx.theme.head);
            let bg_col = parse_hex_color(&ctx.theme.bg);
            fill_rect_rgba(&mut tmp, x + ch, y, bw, ch, head_col, 1.0);
            draw_text(
                &mut tmp,
                &head_up,
                x + ch + 28.0 * u,
                y + ch * 0.5,
                FontSpec::archivo(900, ns, -1.0),
                bg_col,
                TextDrawOpts::default(),
            );
            draw_text(
                &mut tmp,
                &ctx.p.sub,
                x + ch + 28.0 * u,
                y + ch * 0.5 + rs * 1.45,
                FontSpec::archivo(700, rs, 0.0),
                bg_col,
                TextDrawOpts {
                    align: Align::Left,
                    alpha: 0.7,
                    shadow: false,
                },
            );
            ctx.pm.draw_pixmap(
                0,
                0,
                tmp.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                Some(&mask),
            );
        }
    }

    let tx0 = x - (1.0 - tp) * (ch + m + 10.0);
    let hl_col = parse_hex_color(&ctx.theme.hl);
    let ink = parse_hex_color(brand::INK);
    fill_round_rect(ctx.pm, tx0, y, ch, ch, 16.0 * u, hl_col, 1.0, Transform::identity());
    draw_mark(ctx.pm, tx0 + ch * 0.2, y + ch * 0.2, ch * 0.6, None, ink, 1.0, 1.0);
}

fn sc_banner(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let m = 64.0 * u;
    let sh = 104.0 * u;
    let sy = h * 0.3;
    let x0 = w * eo(sg(t, d - 0.6, d - 0.1)) as f32;
    let x1 = w * eo(sg(t, 0.2, 0.8)) as f32;
    let b = block_layout(
        &ctx.p.head,
        BlockOpts {
            w: if w > h { w * 0.74 } else { w - 2.0 * m },
            h: h * 0.42,
            s0: (if w > h { 118.0 } else { 110.0 }) * u,
            s1: 34.0 * u,
            ..Default::default()
        },
    );
    draw_deco(ctx, None, None, 0.0, None, None);
    draw_logo_tl(ctx, (sg(t, 0.1, 0.5) * (1.0 - sg(t, d - 0.4, d))) as f32);

    let bar_w = (x1 - x0).max(0.0);
    if bar_w > 0.5 {
        let hl_col = parse_hex_color(&ctx.theme.hl);
        let bg_col = parse_hex_color(&ctx.theme.bg);
        if let Some(rect) = Rect::from_xywh(x0, sy, bar_w, sh) {
            let mut mask = Mask::new(ctx.pm.width(), ctx.pm.height()).unwrap();
            let mut pb = PathBuilder::new();
            pb.push_rect(rect);
            if let Some(path) = pb.finish() {
                mask.fill_path(&path, FillRule::Winding, false, Transform::identity());
            }
            let mut tmp = Pixmap::new(ctx.pm.width(), ctx.pm.height()).unwrap();
            fill_rect_rgba(&mut tmp, 0.0, sy, w, sh, hl_col, 1.0);
            let tag = if ctx.p.tag.is_empty() {
                "BREAKING".to_string()
            } else {
                ctx.p.tag.to_uppercase()
            };
            draw_text(
                &mut tmp,
                &tag,
                m,
                sy + sh * 0.66,
                FontSpec::archivo(900, 50.0 * u, -1.0),
                bg_col,
                TextDrawOpts::default(),
            );
            ctx.pm.draw_pixmap(
                0,
                0,
                tmp.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                Some(&mask),
            );
        }
    }

    let q = sg(t, d - 0.7, d - 0.1) as f32;
    let head_col = parse_hex_color(&ctx.theme.head);
    let hl_col = parse_hex_color(&ctx.theme.hl);
    draw_lines_block(
        ctx.pm,
        &b,
        m,
        sy + sh + 44.0 * u,
        head_col,
        hl_col,
        Align::Left,
        w,
        u,
        |i, _| {
            let p = eo(sg(t, 0.8 + i as f64 * 0.14, 1.5 + i as f64 * 0.14)) as f32;
            (1.0, (1.0 - p) * b.size * 1.05 - q * b.size * 1.05)
        },
    );
}

fn parse_number_parts(raw: &str) -> Option<(String, f64, usize, String)> {
    let s = raw.trim();
    let mut start_num = None;
    let mut end_num = None;
    let bytes = s.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b.is_ascii_digit() || (b == b'-' && start_num.is_none()) {
            if start_num.is_none() {
                start_num = Some(i);
            }
            end_num = Some(i + 1);
        } else if start_num.is_some() && (b == b',' || b == b'.') {
            end_num = Some(i + 1);
        } else if start_num.is_some() {
            break;
        }
    }
    let st = start_num?;
    let en = end_num?;
    let pre = s[..st].to_string();
    let num_str = s[st..en].replace(',', "");
    let val = num_str.parse::<f64>().ok()?;
    let dec = num_str.split('.').nth(1).map(|d| d.len()).unwrap_or(0);
    let suf = s[en..].to_string();
    Some((pre, val, dec, suf))
}

fn sc_num(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let a = (1.0 - sg(t, d - 0.5, d)) as f32;
    draw_deco(
        ctx,
        Some(w * 0.5),
        Some(h * 0.46),
        w.min(h) * 0.3 * eo(sg(t, 0.0, 0.8)) as f32,
        None,
        None,
    );
    draw_logo_tl(ctx, sg(t, 0.1, 0.5) as f32 * a);

    let raw = if ctx.p.num.is_empty() { "0" } else { &ctx.p.num };
    let (txt, full_s) = if let Some((pre, v, dec, suf)) = parse_number_parts(raw) {
        let cur = v * eo(sg(t, 0.3, 2.2));
        (
            format!("{pre}{cur:.dec$}{suf}"),
            format!("{pre}{v:.dec$}{suf}"),
        )
    } else {
        (raw.to_string(), raw.to_string())
    };

    let mw100 = measure_text(&full_s, FontSpec::archivo(900, 100.0, -5.0)).max(1.0);
    let sz = (420.0 * u).min(100.0 * (w * 0.84) / mw100);
    let fw = measure_text(&full_s, FontSpec::archivo(900, sz, -0.05 * sz));
    let cy = h * 0.46;
    let hl_col = parse_hex_color(&ctx.theme.hl);
    let head_col = parse_hex_color(&ctx.theme.head);

    draw_text(
        ctx.pm,
        &txt,
        w * 0.5 - fw * 0.5,
        cy + sz * 0.35,
        FontSpec::archivo(900, sz, -0.05 * sz),
        hl_col,
        TextDrawOpts {
            align: Align::Left,
            alpha: a * eo(sg(t, 0.1, 0.5)) as f32,
            shadow: false,
        },
    );
    fill_rect_rgba(
        ctx.pm,
        w * 0.5 - fw * 0.5,
        cy + sz * 0.5,
        fw * eo(sg(t, 1.6, 2.4)) as f32,
        10.0 * u,
        head_col,
        a,
    );
    let b = block_layout(
        &ctx.p.head,
        BlockOpts {
            w: w * 0.8,
            h: h * 0.2,
            s0: 84.0 * u,
            s1: 34.0 * u,
            ..Default::default()
        },
    );
    draw_lines_block(
        ctx.pm,
        &b,
        w * 0.5,
        cy + sz * 0.5 + 40.0 * u,
        head_col,
        hl_col,
        Align::Center,
        w,
        u,
        |i, _| {
            let p = eo(sg(t, 1.9 + i as f64 * 0.14, 2.6 + i as f64 * 0.14)) as f32;
            (a, (1.0 - p) * b.size)
        },
    );
}

fn sc_sting(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let r = w.min(h) * 0.2;
    let e = ebk(sg(t, 0.05, 0.75)) as f32;
    let s2 = eio(sg(t, 1.4, 2.2)) as f32;
    let cy = h * 0.5 - s2 * r * 0.5;
    let cx = w * 0.5;
    let wo = sg(t, d - 0.6, d - 0.05);
    let hl_col = parse_hex_color(&ctx.theme.hl);
    let head_col = parse_hex_color(&ctx.theme.head);
    let ink = parse_hex_color(brand::INK);

    draw_deco(ctx, Some(cx), Some(cy), r * 1.28 * e, None, None);
    fill_circle(ctx.pm, cx, cy, (r * e).max(0.0), hl_col, 1.0);
    draw_mark(
        ctx.pm,
        cx - r * 0.62,
        cy - r * 0.62 + r * 0.04,
        r * 1.24,
        None,
        ink,
        eo(sg(t, 0.5, 1.4)),
        1.0,
    );

    let sz = (150.0 * u).min(w * 0.8 / 9.2);
    let font = FontSpec::archivo(900, sz, -0.04 * sz);
    let total_w = measure_text("TECH UNWIND.", font);
    let ty = cy + r + sz * 1.15;
    let reveal_p = eo(sg(t, 1.7, 2.5)) as f32;
    if reveal_p > 0.01 {
        let clip_x = cx - total_w * 0.5 - 20.0;
        let clip_w = (total_w + 40.0) * reveal_p;
        if let Some(rect) = Rect::from_xywh(clip_x, ty - sz, clip_w, sz * 1.3) {
            let mut mask = Mask::new(ctx.pm.width(), ctx.pm.height()).unwrap();
            let mut pb = PathBuilder::new();
            pb.push_rect(rect);
            if let Some(path) = pb.finish() {
                mask.fill_path(&path, FillRule::Winding, false, Transform::identity());
            }
            let mut tmp = Pixmap::new(ctx.pm.width(), ctx.pm.height()).unwrap();
            draw_text(&mut tmp, "TECH UNWIND", cx - total_w * 0.5, ty, font, head_col, TextDrawOpts::default());
            let w1 = measure_text("TECH UNWIND", font);
            draw_text(&mut tmp, ".", cx - total_w * 0.5 + w1, ty, font, hl_col, TextDrawOpts::default());
            ctx.pm.draw_pixmap(0, 0, tmp.as_ref(), &PixmapPaint::default(), Transform::identity(), Some(&mask));
        }
    }
    fill_rect_rgba(ctx.pm, -w + w * eo(wo) as f32, 0.0, w, h, hl_col, 1.0);
}

fn sc_trans(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let style = ctx.p.style.as_str();
    let dir = ctx.p.dir.as_str();
    let col = parse_hex_color(&ctx.p.color);
    let p = (t / d.max(0.05)).clamp(0.0, 1.0);
    let ease = match ctx.p.easing.as_str() {
        "ease-in" => p * p,
        "ease-out" => p * (2.0 - p),
        _ => {
            if p < 0.5 { 2.0 * p * p } else { -1.0 + (4.0 - 2.0 * p) * p }
        }
    } as f32;
    let w = ctx.w;
    let h = ctx.h;

    match style {
        "fade" => {
            let alpha = if p < 0.5 { p * 2.0 } else { (1.0 - p) * 2.0 } as f32;
            fill_rect_rgba(ctx.pm, 0.0, 0.0, w, h, col, alpha);
        }
        "wipe" => {
            let bar_w = ease * w * 2.0;
            let offset_x = match dir {
                "right" => -w,
                "center" => -w * 0.5,
                _ => 0.0,
            };
            let x0 = offset_x + if dir == "left" { w - bar_w } else { 0.0 };
            fill_rect_rgba(ctx.pm, x0, 0.0, bar_w.min(w), h, col, 1.0);
        }
        "dissolve" => {
            let bsize = (16.0 * (1.0 - ease)).round().max(4.0) as i32;
            let mut by = 0;
            while (by as f32) < h {
                let mut bx = 0;
                while (bx as f32) < w {
                    let seed = (bx as f64 / bsize as f64) * 1.3 + (by as f64 / bsize as f64) * 7.9 + 0.001;
                    let thresh = (seed.sin() * 43758.5453).fract().abs();
                    if thresh as f32 > ease {
                        fill_rect_rgba(ctx.pm, bx as f32, by as f32, bsize as f32, bsize as f32, col, 1.0);
                    }
                    bx += bsize;
                }
                by += bsize;
            }
        }
        "zoom" => {
            let sc = if p < 0.5 { 1.0 - ease * 0.4 } else { 0.6 + ease * 0.4 };
            fill_rect_rgba(ctx.pm, 0.0, 0.0, w, h, col, 1.0);
            let alpha2 = if p < 0.5 { (1.0 - p as f32 * 2.0) * 0.6 } else { 0.0 };
            fill_rect_rgba(ctx.pm, w * 0.5 * (1.0 - sc), h * 0.5 * (1.0 - sc), w * sc, h * sc, col, alpha2);
        }
        "slide" => {
            let dist = ease * w;
            let disth = ease * h;
            match dir {
                "left" => fill_rect_rgba(ctx.pm, w - dist, 0.0, dist, h, col, 1.0),
                "right" => fill_rect_rgba(ctx.pm, 0.0, 0.0, dist, h, col, 1.0),
                "up" => fill_rect_rgba(ctx.pm, 0.0, h - disth, w, disth, col, 1.0),
                "down" => fill_rect_rgba(ctx.pm, 0.0, 0.0, w, disth, col, 1.0),
                _ => fill_rect_rgba(ctx.pm, 0.0, 0.0, w * ease, h, col, 1.0),
            }
        }
        "flash" => {
            let a3 = if p < 0.5 { ease } else { 1.0 - ease };
            fill_rect_rgba(ctx.pm, 0.0, 0.0, w, h, col, a3.max(0.0).powf(0.4));
        }
        "circle" => {
            let max_r = (w * w + h * h).sqrt() * 0.5;
            let r = ease * max_r;
            let mut tmp = Pixmap::new(ctx.pm.width(), ctx.pm.height()).unwrap();
            fill_rect_rgba(&mut tmp, 0.0, 0.0, w, h, col, 1.0);
            if r > 0.5 {
                if let Some(circle) = PathBuilder::from_circle(w * 0.5, h * 0.5, r) {
                    let mut paint = Paint::default();
                    paint.set_color(Color::from_rgba8(0, 0, 0, 255));
                    paint.blend_mode = BlendMode::DestinationOut;
                    paint.anti_alias = true;
                    tmp.fill_path(&circle, &paint, FillRule::Winding, Transform::identity(), None);
                }
            }
            ctx.pm.draw_pixmap(0, 0, tmp.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        }
        _ => {
            // Legacy Tech Unwind 4-bar wipe + mark flash
            let hl = parse_hex_color(&ctx.theme.hl);
            let forest = parse_hex_color(brand::FOREST);
            let ink = parse_hex_color(brand::INK);
            let cols = [hl, forest, hl, forest];
            let bh = h / 4.0;
            for i in 0..4 {
                let a = eo(sg(t, i as f64 * 0.07, i as f64 * 0.07 + 0.45)) as f32;
                let b = eo(sg(t, 0.95 + i as f64 * 0.07, 0.95 + i as f64 * 0.07 + 0.45)) as f32;
                fill_rect_rgba(ctx.pm, -w + w * a + w * b, i as f32 * bh, w, bh + 1.0, cols[i], 1.0);
            }
            let mp = (ebk(sg(t, 0.5, 0.8)) * (1.0 - sg(t, 0.9, 1.05))) as f32;
            let z = w.min(h) * 0.3 * mp;
            if mp > 0.0 {
                draw_mark(ctx.pm, w * 0.5 - z * 0.5, h * 0.5 - z * 0.5, z, Some(ink), hl, 1.0, 1.0);
            }
        }
    }
}

fn sc_quote(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let m = 64.0 * u;
    let a = (1.0 - sg(t, d - 0.5, d)) as f32;
    let b = block_layout(
        &ctx.p.head,
        BlockOpts {
            w: if w > h { w * 0.74 } else { w - 2.0 * m },
            h: h * 0.55,
            s0: (if w > h { 84.0 } else { 72.0 }) * u,
            s1: 30.0 * u,
            serif: true,
            weight: 500,
            lh: 1.28,
            sp: 0.0,
            up: false,
        },
    );
    let y = h * 0.5 - b.total_h * 0.35;
    draw_deco(ctx, None, None, 0.0, None, None);
    draw_logo_tl(ctx, sg(t, 0.1, 0.5) as f32 * a);

    let hl = parse_hex_color(&ctx.theme.hl);
    let head = parse_hex_color(&ctx.theme.head);
    let qp = eo(sg(t, 0.15, 0.8)) as f32;
    draw_text(
        ctx.pm,
        "“",
        m - 8.0 * u,
        y - 30.0 * u,
        FontSpec::archivo(900, 360.0 * u * (0.8 + 0.2 * qp), 0.0),
        hl,
        TextDrawOpts {
            align: Align::Left,
            alpha: qp * a,
            shadow: false,
        },
    );

    let font = FontSpec::serif(500, false, b.size, 0.0);
    let mut i = 0usize;
    for (li, line) in b.lines.iter().enumerate() {
        let mut px = m;
        let by = y + li as f32 * b.size * b.lh + b.size * 0.82;
        for (j, k) in line.iter().enumerate() {
            if j > 0 && !k.g {
                px += b.sp;
            }
            let p = eo(sg(t, 0.7 + i as f64 * 0.15, 1.1 + i as f64 * 0.15)) as f32;
            i += 1;
            draw_text(
                ctx.pm,
                &k.w,
                px,
                by + (1.0 - p) * 16.0 * u,
                font,
                if k.h { hl } else { head },
                TextDrawOpts {
                    align: Align::Left,
                    alpha: p * a,
                    shadow: false,
                },
            );
            px += k.tw;
        }
    }
    let e = 0.7 + i as f64 * 0.15 + 0.3;
    draw_text(
        ctx.pm,
        &ctx.p.sub,
        m,
        y + b.total_h + 60.0 * u,
        FontSpec::archivo(800, 30.0 * u, 0.0),
        hl,
        TextDrawOpts {
            align: Align::Left,
            alpha: eo(sg(t, e, e + 0.5)) as f32 * a,
            shadow: false,
        },
    );
}

fn sc_ticker(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let bh = 96.0 * u;
    let y = h - 64.0 * u * 0.6 - bh
        + (1.0 - eo(sg(t, 0.0, 0.5)) as f32) * bh * 2.0
        + eo(sg(t, d - 0.5, d)) as f32 * bh * 2.0;
    let tag = if ctx.p.tag.is_empty() {
        "LIVE".to_string()
    } else {
        ctx.p.tag.to_uppercase()
    };
    let ts = 34.0 * u;
    let tw = measure_text(&tag, FontSpec::archivo(900, ts, -1.0));
    let cap = bh + tw + 44.0 * u;
    let hl = parse_hex_color(&ctx.theme.hl);
    let bg = parse_hex_color(&ctx.theme.bg);

    fill_rect_rgba(ctx.pm, 0.0, y, w, bh, hl, 1.0);
    let base = format!(
        "{}     •     ",
        if ctx.p.head.is_empty() { "Tech Unwind" } else { &ctx.p.head }
    );
    let mut unit = base.clone();
    let ufont = FontSpec::archivo(800, 36.0 * u, 0.0);
    while measure_text(&unit, ufont) < w * 0.7 && unit.len() < 800 {
        unit.push_str(&base);
    }
    let uw = measure_text(&unit, ufont).max(1.0);
    let off = (t / d.max(0.1)) as f32 * uw;

    if let Some(rect) = Rect::from_xywh(cap, y, (w - cap).max(1.0), bh) {
        let mut mask = Mask::new(ctx.pm.width(), ctx.pm.height()).unwrap();
        let mut pb = PathBuilder::new();
        pb.push_rect(rect);
        if let Some(path) = pb.finish() {
            mask.fill_path(&path, FillRule::Winding, false, Transform::identity());
        }
        let mut tmp = Pixmap::new(ctx.pm.width(), ctx.pm.height()).unwrap();
        let count = (w / uw).ceil() as i32 + 2;
        for k in -1..count {
            draw_text(
                &mut tmp,
                &unit,
                cap + k as f32 * uw - off,
                y + bh * 0.64,
                ufont,
                bg,
                TextDrawOpts::default(),
            );
        }
        ctx.pm.draw_pixmap(0, 0, tmp.as_ref(), &PixmapPaint::default(), Transform::identity(), Some(&mask));
    }

    fill_rect_rgba(ctx.pm, 0.0, y, cap, bh, bg, 1.0);
    draw_mark(ctx.pm, bh * 0.2, y + bh * 0.2, bh * 0.6, None, hl, 1.0, 1.0);
    draw_text(
        ctx.pm,
        &tag,
        bh + 8.0 * u,
        y + bh * 0.64,
        FontSpec::archivo(900, ts, -1.0),
        hl,
        TextDrawOpts::default(),
    );
}

fn sc_recap(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let r = w.min(h) * 0.2;
    let cy = h * 0.4;
    let a = (1.0 - sg(t, d - 0.5, d)) as f32;
    let e = ebk(sg(t, 0.2, 0.9)) as f32;
    let head = parse_hex_color(&ctx.theme.head);
    let hl = parse_hex_color(&ctx.theme.hl);
    let bg = parse_hex_color(&ctx.theme.bg);

    draw_deco(ctx, Some(w * 0.5), Some(cy), r * 1.5 * e, None, None);
    draw_logo_tl(ctx, sg(t, 0.1, 0.5) as f32 * a);
    fill_circle(ctx.pm, w * 0.5, cy, (r * e).max(0.0), head, a);
    if e > 0.05 {
        stroke_arc(
            ctx.pm,
            w * 0.5,
            cy,
            (r + 28.0 * u) * e,
            0.0,
            std::f32::consts::TAU,
            hl,
            a,
            6.0 * u,
            Some((16.0 * u, 16.0 * u, (-t as f32) * 40.0 * u)),
            false,
        );
    }
    draw_text(
        ctx.pm,
        "EP.",
        w * 0.5,
        cy - r * 0.5,
        FontSpec::archivo(800, r * 0.17, 0.0),
        bg,
        TextDrawOpts {
            align: Align::Center,
            alpha: a * eo(sg(t, 0.7, 1.1)) as f32,
            shadow: false,
        },
    );
    let mut nz = r * 0.95;
    while nz > 20.0 && measure_text(&ctx.p.num, FontSpec::archivo(900, nz, -0.05 * nz)) > r * 1.5 {
        nz -= 4.0;
    }
    draw_text(
        ctx.pm,
        &ctx.p.num,
        w * 0.5,
        cy + nz * 0.4,
        FontSpec::archivo(900, nz, -0.05 * nz),
        bg,
        TextDrawOpts {
            align: Align::Center,
            alpha: a * eo(sg(t, 0.8, 1.3)) as f32,
            shadow: false,
        },
    );
    draw_text(
        ctx.pm,
        &ctx.p.tag.to_uppercase(),
        w * 0.5,
        cy - r * 1.5 - 26.0 * u,
        FontSpec::archivo(800, 36.0 * u, 0.0),
        hl,
        TextDrawOpts {
            align: Align::Center,
            alpha: a * eo(sg(t, 0.9, 1.4)) as f32,
            shadow: false,
        },
    );
    let b = block_layout(
        &ctx.p.head,
        BlockOpts {
            w: w * 0.84,
            h: h * 0.22,
            s0: 100.0 * u,
            s1: 34.0 * u,
            ..Default::default()
        },
    );
    draw_lines_block(
        ctx.pm,
        &b,
        w * 0.5,
        cy + r + 70.0 * u,
        head,
        hl,
        Align::Center,
        w,
        u,
        |i, _| {
            let p = eo(sg(t, 1.2 + i as f64 * 0.14, 1.9 + i as f64 * 0.14)) as f32;
            (a, (1.0 - p) * b.size)
        },
    );
}

struct YtLay {
    m: f32,
    landscape: bool,
    r: f32,
    cx: f32,
    cy: f32,
    ph: f32,
    hy: f32,
}

fn yt_lay(w: f32, h: f32, u: f32) -> YtLay {
    let m = 64.0 * u;
    let landscape = w > h;
    let r = w.min(h) * if landscape { 0.3 } else { 0.2 };
    let cy = if landscape { h * 0.56 } else { h * 0.32 };
    let ph = 70.0 * u;
    let cx = if landscape { w * 0.77 } else { w * 0.5 };
    let hy = if landscape { m + ph + 44.0 * u } else { cy + r * 1.45 + 24.0 * u };
    YtLay { m, landscape, r, cx, cy, ph, hy }
}

fn sc_ytrecap(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let yl = yt_lay(w, h, u);
    let a = (1.0 - sg(t, d - 0.5, d)) as f32;
    let e = ebk(sg(t, 0.5, 1.2)) as f32;
    let q = sg(t, d - 0.7, d - 0.1) as f32;
    let hl = parse_hex_color(&ctx.theme.hl);
    let bg = parse_hex_color(&ctx.theme.bg);
    let head = parse_hex_color(&ctx.theme.head);

    draw_deco(
        ctx,
        Some(yl.cx),
        Some(yl.cy),
        0.0,
        Some(if yl.landscape { w * 0.28 } else { w * 0.5 }),
        Some(if yl.landscape { h * 0.5 } else { h * 0.7 }),
    );
    draw_pill(
        ctx.pm,
        &ctx.p.tag,
        yl.m,
        yl.m,
        yl.ph,
        hl,
        bg,
        ebk(sg(t, 0.1, 0.6)) as f32,
        eo(sg(t, 0.1, 0.5)) as f32 * a,
    );
    let b = block_layout(
        &ctx.p.head,
        BlockOpts {
            w: if yl.landscape { w * 0.5 } else { w - 2.0 * yl.m },
            h: h - yl.hy - yl.m,
            s0: (if yl.landscape { 210.0 } else { 170.0 }) * u,
            s1: 40.0 * u,
            ..Default::default()
        },
    );
    draw_lines_block(ctx.pm, &b, yl.m, yl.hy, head, hl, Align::Left, w, u, |i, _| {
        let p = eo(sg(t, 0.5 + i as f64 * 0.15, 1.2 + i as f64 * 0.15)) as f32;
        (1.0, (1.0 - p) * b.size * 1.05 - q * b.size * 1.05)
    });
    draw_stamp_rings(ctx.pm, yl.cx, yl.cy, yl.r, t, a, hl, e, u);
    fill_circle(ctx.pm, yl.cx, yl.cy, (yl.r * e).max(0.0), hl, a);
    draw_text(
        ctx.pm,
        "EP.",
        yl.cx,
        yl.cy - yl.r * 0.28 * e.max(0.0),
        FontSpec::archivo(800, (yl.r * 0.22 * e.max(0.1)).max(4.0), 0.0),
        bg,
        TextDrawOpts {
            align: Align::Center,
            alpha: a,
            shadow: false,
        },
    );
    let mut nz = yl.r * 0.9;
    while nz > 20.0 && measure_text(&ctx.p.num, FontSpec::archivo(900, nz, -0.05 * nz)) > yl.r * 1.3 {
        nz -= 4.0;
    }
    let nz_e = (nz * e.max(0.0)).max(1.0);
    draw_text(
        ctx.pm,
        &ctx.p.num,
        yl.cx,
        yl.cy + yl.r * 0.45 * e.max(0.0),
        FontSpec::archivo(900, nz_e, -0.05 * nz_e),
        bg,
        TextDrawOpts {
            align: Align::Center,
            alpha: a,
            shadow: false,
        },
    );
}

fn sc_ytexplain(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let yl = yt_lay(w, h, u);
    let a = (1.0 - sg(t, d - 0.5, d)) as f32;
    let e = ebk(sg(t, 0.5, 1.2)) as f32;
    let q = sg(t, d - 0.7, d - 0.1) as f32;
    let head = parse_hex_color(&ctx.theme.head);
    let bg = parse_hex_color(&ctx.theme.bg);
    let hl = parse_hex_color(&ctx.theme.hl);

    draw_pill(
        ctx.pm,
        &ctx.p.tag,
        yl.m,
        yl.m,
        yl.ph,
        head,
        bg,
        ebk(sg(t, 0.1, 0.6)) as f32,
        eo(sg(t, 0.1, 0.5)) as f32 * a,
    );
    let b = block_layout(
        &ctx.p.head,
        BlockOpts {
            w: if yl.landscape { w * 0.5 } else { w - 2.0 * yl.m },
            h: h - yl.hy - yl.m,
            s0: (if yl.landscape { 210.0 } else { 170.0 }) * u,
            s1: 40.0 * u,
            ..Default::default()
        },
    );
    draw_lines_block(ctx.pm, &b, yl.m, yl.hy, head, hl, Align::Left, w, u, |i, _| {
        let p = eo(sg(t, 0.5 + i as f64 * 0.15, 1.2 + i as f64 * 0.15)) as f32;
        (1.0, (1.0 - p) * b.size * 1.05 - q * b.size * 1.05)
    });
    draw_stamp_rings(ctx.pm, yl.cx, yl.cy, yl.r, t, a, head, e, u);
    fill_circle(ctx.pm, yl.cx, yl.cy, (yl.r * e).max(0.0), head, a);

    // Flipping mark inside circle
    let fl = std::f64::consts::PI * 4.0 * eo(sg(t, 0.9, 2.7))
        + std::f64::consts::PI * 2.0 * eio(sg(t, 4.2, 5.2));
    let cos_f = fl.cos() as f32;
    let sx = if cos_f.abs() < 0.02 { 0.02 } else { cos_f.abs() };
    let z = yl.r;
    let ma = a * eo(sg(t, 0.8, 1.2)) as f32;
    let mut tmp = Pixmap::new((z * 1.2).ceil().max(4.0) as u32, (z * 1.2).ceil().max(4.0) as u32).unwrap();
    draw_mark(&mut tmp, z * 0.1, z * 0.1, z, None, bg, 1.0, ma);
    let xf = Transform::from_translate(-(tmp.width() as f32) * 0.5, -(tmp.height() as f32) * 0.5)
        .post_scale(sx, 1.0)
        .post_translate(yl.cx, yl.cy);
    ctx.pm.draw_pixmap(0, 0, tmp.as_ref(), &PixmapPaint::default(), xf, None);
}

fn sc_spin(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let r = w.min(h) * 0.2;
    let cx = w * 0.5;
    let cy = h * 0.44;
    let fl = std::f64::consts::PI * 2.0 * (eio(sg(t, 0.3, 1.7)) + eio(sg(t, 2.1, 3.5)));
    let cos_f = fl.cos() as f32;
    let sx = if cos_f.abs() < 0.02 { 0.02 } else { cos_f.abs() };
    let z = r * 1.5;
    let hl = parse_hex_color(&ctx.theme.hl);
    let head = parse_hex_color(&ctx.theme.head);
    let ink = parse_hex_color(brand::INK);

    draw_deco(ctx, Some(cx), Some(cy), 0.0, None, None);
    stroke_arc(
        ctx.pm,
        cx,
        cy,
        r * 1.3,
        0.0,
        std::f32::consts::TAU,
        hl,
        0.6,
        5.0 * u,
        Some((12.0 * u, 28.0 * u, -(t / d.max(0.1)) as f32 * 40.0 * u * 6.0)),
        true,
    );
    stroke_arc(
        ctx.pm,
        cx,
        cy,
        r * 1.5,
        0.0,
        std::f32::consts::TAU,
        head,
        0.4,
        4.0 * u,
        Some((5.0 * u, 23.0 * u, (t / d.max(0.1)) as f32 * 28.0 * u * 9.0)),
        true,
    );

    let sz_box = (z * 1.2).ceil().max(4.0) as u32;
    let mut tmp = Pixmap::new(sz_box, sz_box).unwrap();
    draw_mark(&mut tmp, z * 0.1, z * 0.1, z, Some(hl), ink, 1.0, 1.0);
    let xf = Transform::from_translate(-(sz_box as f32) * 0.5, -(sz_box as f32) * 0.5)
        .post_scale(sx, 1.0)
        .post_translate(cx, cy);
    ctx.pm.draw_pixmap(0, 0, tmp.as_ref(), &PixmapPaint::default(), xf, None);

    let sz = (120.0 * u).min(w * 0.7 / 9.0);
    let font = FontSpec::archivo(900, sz, -0.04 * sz);
    let total_w = measure_text("TECH UNWIND.", font);
    let ty = cy + r * 1.5 + sz * 1.5;
    draw_text(ctx.pm, "TECH UNWIND", cx - total_w * 0.5, ty, font, head, TextDrawOpts::default());
    let w1 = measure_text("TECH UNWIND", font);
    draw_text(ctx.pm, ".", cx - total_w * 0.5 + w1, ty, font, hl, TextDrawOpts::default());
}

struct DataRow {
    label: String,
    val: f64,
    pre: String,
    suf: String,
    dec: usize,
}

fn parse_data(raw: &str) -> Vec<DataRow> {
    raw.lines()
        .filter_map(|s| {
            let idx = s.rfind(',')?;
            let label = s[..idx].trim().to_string();
            let rhs = s[idx + 1..].trim();
            if label.is_empty() {
                return None;
            }
            let (pre, val, dec, suf) = parse_number_parts(rhs)?;
            Some(DataRow { label, val, pre, suf, dec })
        })
        .take(12)
        .collect()
}

fn fmt_val(r: &DataRow, v: f64) -> String {
    format!("{}{:.prec$}{}", r.pre, v, r.suf, prec = r.dec)
}

fn nice_axis(v: f64) -> f64 {
    let p = 10.0_f64.powf(v.abs().max(1e-6).log10().floor());
    let f = v / p;
    let m = if f <= 1.0 {
        1.0
    } else if f <= 2.0 {
        2.0
    } else if f <= 2.5 {
        2.5
    } else if f <= 5.0 {
        5.0
    } else {
        10.0
    };
    m * p
}

fn chart_head(ctx: &mut RenderCtx<'_>, t: f64, a: f32, q: f32, no_sub: bool) -> (f32, f32) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let m = 64.0 * u;
    let ph = 64.0 * u;
    let hl = parse_hex_color(&ctx.theme.hl);
    let bg = parse_hex_color(&ctx.theme.bg);
    let head = parse_hex_color(&ctx.theme.head);
    let sm = parse_hex_color(&ctx.theme.sm);

    draw_pill(
        ctx.pm,
        &ctx.p.tag,
        m,
        m,
        ph,
        hl,
        bg,
        ebk(sg(t, 0.1, 0.6)) as f32,
        eo(sg(t, 0.1, 0.5)) as f32 * a,
    );
    let hy = m + ph + 30.0 * u;
    let b = block_layout(
        &ctx.p.head,
        BlockOpts {
            w: w - 2.0 * m,
            h: h * if w > h { 0.26 } else { 0.2 },
            s0: (if w > h { 100.0 } else { 84.0 }) * u,
            s1: 34.0 * u,
            ..Default::default()
        },
    );
    draw_lines_block(ctx.pm, &b, m, hy, head, hl, Align::Left, w, u, |i, _| {
        let p = eo(sg(t, 0.3 + i as f64 * 0.14, 1.0 + i as f64 * 0.14)) as f32;
        (1.0, (1.0 - p) * b.size * 1.05 - q * b.size * 1.05)
    });
    let sy = hy + b.total_h + 14.0 * u;
    if !ctx.p.sub.is_empty() && !no_sub {
        draw_text(
            ctx.pm,
            &ctx.p.sub,
            m,
            sy + 26.0 * u,
            FontSpec::archivo(600, 26.0 * u, 0.0),
            sm,
            TextDrawOpts {
                align: Align::Left,
                alpha: eo(sg(t, 0.9, 1.4)) as f32 * a,
                shadow: false,
            },
        );
    }
    let top = sy + if !ctx.p.sub.is_empty() { 76.0 * u } else { 36.0 * u };
    (m, top)
}

fn sc_chartline(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let a = (1.0 - sg(t, d - 0.5, d)) as f32;
    let q = sg(t, d - 0.7, d - 0.1) as f32;
    draw_deco(ctx, Some(w * 0.7), Some(h * 0.6), 0.0, None, None);
    let (m, top) = chart_head(ctx, t, a, q, false);
    let rows = parse_data(&ctx.p.data);
    let n = rows.len();
    if n < 2 {
        draw_text(
            ctx.pm,
            "Add at least two rows of data",
            w * 0.5,
            h * 0.5,
            FontSpec::archivo(700, 36.0 * u, 0.0),
            parse_hex_color(&ctx.theme.sm),
            TextDrawOpts { align: Align::Center, alpha: 1.0, shadow: false },
        );
        return;
    }
    let l = m + 80.0 * u;
    let rr = w - m - 40.0 * u;
    let tp = top + 20.0 * u;
    let bt = h - m - 70.0 * u;
    let max_v = rows.iter().map(|r| r.val).fold(1.0_f64, f64::max);
    let mx = nice_axis(max_v).max(1.0);
    let px = |i: usize| l + (rr - l) * (i as f32) / ((n - 1) as f32);
    let py = |v: f64| bt - (bt - tp) * (v as f32 / mx as f32);

    let head = parse_hex_color(&ctx.theme.head);
    let sm = parse_hex_color(&ctx.theme.sm);
    let hl = parse_hex_color(&ctx.theme.hl);
    let bg = parse_hex_color(&ctx.theme.bg);

    let ga = eo(sg(t, 0.2, 0.8)) as f32 * a;
    for k in 0..=4 {
        let gy = bt - (bt - tp) * (k as f32 / 4.0);
        let gv = mx * (k as f64 / 4.0);
        fill_rect_rgba(ctx.pm, l, gy - u, rr - l, 2.0 * u, head, 0.14 * ga);
        let lbl = if gv.fract().abs() > 0.05 {
            format!("{}{:.1}{}", rows[0].pre, gv, rows[0].suf)
        } else {
            format!("{}{:.0}{}", rows[0].pre, gv, rows[0].suf)
        };
        draw_text(
            ctx.pm,
            &lbl,
            l - 16.0 * u,
            gy + 8.0 * u,
            FontSpec::archivo(600, 24.0 * u, 0.0),
            sm,
            TextDrawOpts { align: Align::Right, alpha: ga, shadow: false },
        );
    }

    let f = eo(sg(t, 0.9, 3.9)) * (n - 1) as f64;
    let i0 = (f.floor() as usize).min(n - 1);
    let mut pb_line = PathBuilder::new();
    pb_line.move_to(px(0), py(rows[0].val));
    for i in 1..=i0 {
        pb_line.line_to(px(i), py(rows[i].val));
    }
    let xe = if i0 < n - 1 {
        let fr = (f - i0 as f64) as f32;
        let x_end = px(i0) + (px(i0 + 1) - px(i0)) * fr;
        let y_end = py(rows[i0].val + (rows[i0 + 1].val - rows[i0].val) * fr as f64);
        pb_line.line_to(x_end, y_end);
        x_end
    } else {
        px(n - 1)
    };

    if let Some(line_path) = pb_line.clone().finish() {
        // Area gradient under curve
        pb_line.line_to(xe, bt);
        pb_line.line_to(px(0), bt);
        pb_line.close();
        if let Some(area_path) = pb_line.finish() {
            if let Some(shader) = LinearGradient::new(
                Point::from_xy(0.0, tp),
                Point::from_xy(0.0, bt),
                vec![
                    GradientStop::new(0.0, Color::from_rgba8(hl[0], hl[1], hl[2], (0.32 * a * 255.0) as u8)),
                    GradientStop::new(1.0, Color::from_rgba8(hl[0], hl[1], hl[2], 0)),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            ) {
                let mut paint = Paint::default();
                paint.shader = shader;
                ctx.pm.fill_path(&area_path, &paint, FillRule::Winding, Transform::identity(), None);
            }
        }
        let mut spaint = Paint::default();
        spaint.set_color(color_u8(hl, a));
        spaint.anti_alias = true;
        let stroke = Stroke {
            width: 9.0 * u,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Default::default()
        };
        ctx.pm.stroke_path(&line_path, &spaint, &stroke, Transform::identity(), None);
    }

    for i in 0..n {
        let pp = ebk(sg(f, i as f64 - 0.05, i as f64 + 0.35)) as f32;
        let lp = eo(sg(t, 0.9 + i as f64 * 0.35, 1.4 + i as f64 * 0.35)) as f32 * a;
        if pp > 0.0 {
            let cx = px(i);
            let cy = py(rows[i].val);
            fill_circle(ctx.pm, cx, cy, (11.0 * u * pp).max(0.0), bg, a);
            stroke_arc(ctx.pm, cx, cy, (11.0 * u * pp).max(0.1), 0.0, std::f32::consts::TAU, hl, a, 5.0 * u, None, false);
        }
        let lsize = (26.0 * u).min((rr - l) / n as f32 * 0.32);
        draw_text(
            ctx.pm,
            &rows[i].label,
            px(i),
            bt + 50.0 * u,
            FontSpec::archivo(600, lsize, 0.0),
            sm,
            TextDrawOpts { align: Align::Center, alpha: lp, shadow: false },
        );
    }

    let lx = px(n - 1);
    let ly = py(rows[n - 1].val);
    let cp = sg(t, 3.9, 4.6);
    if cp > 0.0 {
        stroke_arc(
            ctx.pm,
            lx,
            ly,
            (20.0 + 8.0 * (t * 3.0).sin() as f32) * u,
            0.0,
            std::f32::consts::TAU,
            hl,
            0.45 * a,
            4.0 * u,
            None,
            false,
        );
        let vt = fmt_val(&rows[n - 1], rows[n - 1].val * eo(cp));
        let bs = 34.0 * u;
        let bfont = FontSpec::archivo(900, bs, -1.0);
        let bw = measure_text(&vt, bfont) + bs * 1.2;
        let bh = bs * 1.9;
        let bx = (lx - bw * 0.5).min(w - m - bw);
        let by = ly - bh - 34.0 * u;
        let sc = ebk(cp) as f32;
        if sc > 0.01 {
            let xf = Transform::from_translate(-bw * 0.5, -bh)
                .post_scale(sc, sc)
                .post_translate(bx + bw * 0.5, by + bh);
            fill_round_rect(ctx.pm, 0.0, 0.0, bw, bh, bh * 0.5, hl, a, xf);
            draw_text(
                ctx.pm,
                &vt,
                bx + bw * 0.5,
                by + bh - bh * 0.5 * sc + bs * 0.35 * sc,
                FontSpec::archivo(900, bs * sc, -1.0 * sc),
                bg,
                TextDrawOpts { align: Align::Center, alpha: a, shadow: false },
            );
        }
    }
}

fn sc_chartbar(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let a = (1.0 - sg(t, d - 0.5, d)) as f32;
    let q = sg(t, d - 0.7, d - 0.1) as f32;
    draw_deco(ctx, Some(w * 0.7), Some(h * 0.6), 0.0, None, None);
    let (m, top) = chart_head(ctx, t, a, q, false);
    let rows = parse_data(&ctx.p.data);
    let n = rows.len();
    if n < 2 {
        draw_text(
            ctx.pm,
            "Add at least two rows of data",
            w * 0.5,
            h * 0.5,
            FontSpec::archivo(700, 36.0 * u, 0.0),
            parse_hex_color(&ctx.theme.sm),
            TextDrawOpts { align: Align::Center, alpha: 1.0, shadow: false },
        );
        return;
    }
    let l = m;
    let rr = w - m;
    let tp = top + 50.0 * u;
    let bt = h - m - 70.0 * u;
    let sl = (rr - l) / n as f32;
    let bw = sl * 0.62;
    let mv = rows.iter().map(|r| r.val).fold(0.0_f64, f64::max);
    let mx = nice_axis(mv).max(1.0);
    let im = rows.iter().enumerate().max_by(|a, b| a.1.val.total_cmp(&b.1.val)).map(|x| x.0).unwrap_or(0);

    let head = parse_hex_color(&ctx.theme.head);
    let hl = parse_hex_color(&ctx.theme.hl);
    let sm = parse_hex_color(&ctx.theme.sm);
    fill_rect_rgba(ctx.pm, l, bt - 1.5 * u, rr - l, 3.0 * u, head, 0.25 * a * eo(sg(t, 0.2, 0.8)) as f32);

    for (i, r) in rows.iter().enumerate() {
        let p = eo(sg(t, 0.7 + i as f64 * 0.12, 1.7 + i as f64 * 0.12));
        let bh = (bt - tp) * (r.val / mx) as f32 * p as f32;
        let x0 = l + sl * i as f32 + (sl - bw) * 0.5;
        let col = if i == im { hl } else { head };
        let col_a = if i == im { a } else { a * 0.3 };
        fill_round_rect(ctx.pm, x0, bt - bh, bw, bh.max(0.0), 12.0 * u, col, col_a, Transform::identity());
        let fs = (40.0 * u).min(bw * 0.34);
        draw_text(
            ctx.pm,
            &fmt_val(r, r.val * p),
            x0 + bw * 0.5,
            bt - bh - 18.0 * u,
            FontSpec::archivo(900, fs, -1.0),
            if i == im { hl } else { head },
            TextDrawOpts { align: Align::Center, alpha: a * sg(p, 0.1, 0.5) as f32, shadow: false },
        );
        draw_text(
            ctx.pm,
            &r.label,
            x0 + bw * 0.5,
            bt + 48.0 * u,
            FontSpec::archivo(600, (26.0 * u).min(sl * 0.3), 0.0),
            sm,
            TextDrawOpts { align: Align::Center, alpha: a * eo(sg(t, 0.6 + i as f64 * 0.12, 1.1 + i as f64 * 0.12)) as f32, shadow: false },
        );
    }
}

fn sc_chartdonut(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let a = (1.0 - sg(t, d - 0.5, d)) as f32;
    let q = sg(t, d - 0.7, d - 0.1) as f32;
    let (m, top) = chart_head(ctx, t, a, q, false);
    let rows = parse_data(&ctx.p.data);
    let n = rows.len();
    if n < 2 {
        draw_text(
            ctx.pm,
            "Add at least two rows of data",
            w * 0.5,
            h * 0.5,
            FontSpec::archivo(700, 36.0 * u, 0.0),
            parse_hex_color(&ctx.theme.sm),
            TextDrawOpts { align: Align::Center, alpha: 1.0, shadow: false },
        );
        return;
    }
    let lc = w > h;
    let rad = (if lc { (h - top - m) * 0.46 } else { (w - 2.0 * m) * 0.36 }).min(w.min(h) * 0.3);
    let cx = if lc { w * 0.3 } else { w * 0.5 };
    let cy = if lc { top + (h - top - m) * 0.5 } else { top + rad + 30.0 * u };
    let e0 = eo(sg(t, 0.0, 0.8)) as f32;
    let sum = rows.iter().map(|r| r.val.max(0.0)).sum::<f64>().max(1.0);
    let pr = (eo(sg(t, 0.9, 3.4)) * std::f64::consts::TAU) as f32;
    let lw = rad * 0.34;
    let rr = rad - lw * 0.5;
    let hl = parse_hex_color(&ctx.theme.hl);
    let head = parse_hex_color(&ctx.theme.head);
    let sm = parse_hex_color(&ctx.theme.sm);
    let cols = [
        hl,
        parse_hex_color(brand::GREEN),
        parse_hex_color(brand::MINT),
        parse_hex_color(brand::MOSS),
        parse_hex_color(brand::PAPER),
        parse_hex_color(brand::MUTED),
    ];
    let mi = rows.iter().enumerate().max_by(|a, b| a.1.val.total_cmp(&b.1.val)).map(|x| x.0).unwrap_or(0);

    draw_deco(ctx, Some(cx), Some(cy), rad * 1.25 * e0, None, None);
    let mut st = 0.0_f32;
    for (i, r) in rows.iter().enumerate() {
        let sw = (r.val.max(0.0) / sum * std::f64::consts::TAU) as f32;
        let s0 = st;
        let s1 = st + sw;
        let e1 = s1.min(pr);
        st = s1;
        if e1 > s0 + 0.02 {
            stroke_arc(
                ctx.pm,
                cx,
                cy,
                rr,
                -std::f32::consts::FRAC_PI_2 + s0 + 0.012,
                -std::f32::consts::FRAC_PI_2 + e1 - 0.012,
                cols[i % cols.len()],
                a,
                lw,
                None,
                false,
            );
        }
    }

    let bs = rad * 0.5;
    let pct_val = (rows[mi].val / sum * 100.0 * eo(sg(t, 1.0, 3.4))).round() as i32;
    draw_text(
        ctx.pm,
        &format!("{pct_val}%"),
        cx,
        cy + bs * 0.3,
        FontSpec::archivo(900, bs, -0.05 * bs),
        hl,
        TextDrawOpts { align: Align::Center, alpha: a * e0, shadow: false },
    );
    draw_text(
        ctx.pm,
        &rows[mi].label,
        cx,
        cy + bs * 0.3 + rad * 0.22,
        FontSpec::archivo(600, rad * 0.13, 0.0),
        sm,
        TextDrawOpts { align: Align::Center, alpha: a * e0, shadow: false },
    );

    let rh = if lc {
        (86.0 * u).min((h - top - m) / n as f32)
    } else {
        (72.0 * u).min((h - (cy + rad + 50.0 * u) - m) / n as f32)
    };
    let x0 = if lc { w * 0.56 } else { w * 0.18 };
    let x1 = if lc { w - m } else { w * 0.82 };
    let y0 = if lc { cy - rh * n as f32 * 0.5 } else { cy + rad + 50.0 * u };
    let fs = (36.0 * u).min(rh * 0.5);

    for (i, r) in rows.iter().enumerate() {
        let la = eo(sg(t, 1.2 + i as f64 * 0.2, 1.7 + i as f64 * 0.2)) as f32 * a;
        let by = y0 + rh * i as f32 + rh * 0.62;
        fill_circle(ctx.pm, x0 + 14.0 * u, by - fs * 0.32, fs * 0.36, cols[i % cols.len()], la);
        draw_text(ctx.pm, &r.label, x0 + fs * 1.1, by, FontSpec::archivo(700, fs, 0.0), head, TextDrawOpts { align: Align::Left, alpha: la, shadow: false });
        let pct = (r.val / sum * 100.0).round() as i32;
        draw_text(ctx.pm, &format!("{pct}%"), x1, by, FontSpec::archivo(900, fs, 0.0), head, TextDrawOpts { align: Align::Right, alpha: la, shadow: false });
    }
}

fn draw_paper_page<F>(ctx: &mut RenderCtx<'_>, t: f64, d: f64, zoom: f64, mut f: F)
where
    F: FnMut(&mut Pixmap, f32, f32, f32, f32),
{
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let lc = w > h;
    let pw = if lc { w * 0.8 } else { w - 80.0 * u };
    let ph = if lc { h * 0.88 } else { h * 0.8 };
    let a = (1.0 - sg(t, d - 0.4, d)) as f32;
    let ein = eo(sg(t, 0.0, 0.9));
    let q = eo(sg(t, d - 0.6, d - 0.05)) as f32;
    let sc = ((0.88 + 0.12 * ein) * (1.0 + zoom * eo(sg(t, 0.8, d - 0.6)))) as f32;
    let ang = (-6.0 + 4.6 * ein) as f32;

    draw_deco(ctx, Some(w * 0.5), Some(h * 0.5), 0.0, None, None);

    let mut page_pm = Pixmap::new(pw.ceil().max(4.0) as u32, ph.ceil().max(4.0) as u32).unwrap();
    let page_col = parse_hex_color(&ctx.theme.head);
    fill_round_rect(&mut page_pm, 0.0, 0.0, pw, ph, 6.0 * u, page_col, 1.0, Transform::identity());
    if let Some(shader) = LinearGradient::new(
        Point::from_xy(0.0, 0.0),
        Point::from_xy(pw, 0.0),
        vec![
            GradientStop::new(0.0, Color::from_rgba8(0, 0, 0, 18)),
            GradientStop::new(0.1, Color::from_rgba8(0, 0, 0, 0)),
            GradientStop::new(0.9, Color::from_rgba8(0, 0, 0, 0)),
            GradientStop::new(1.0, Color::from_rgba8(0, 0, 0, 20)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    ) {
        let mut paint = Paint::default();
        paint.shader = shader;
        if let Some(r) = Rect::from_xywh(0.0, 0.0, pw, ph) {
            page_pm.fill_rect(r, &paint, Transform::identity(), None);
        }
    }
    fill_rect_rgba(&mut page_pm, pw * 0.5 - u, 0.0, 2.0 * u, ph, [0, 0, 0, 255], 0.06);
    f(&mut page_pm, 0.0, 0.0, pw, ph);

    let tx = w * 0.5;
    let ty = h * 0.5 + (1.0 - ein as f32) * h * 0.2 - q * h * 0.95;
    // Drop shadow behind page
    let sh_xf = Transform::from_translate(-pw * 0.5, -ph * 0.5)
        .post_scale(sc, sc)
        .post_rotate(ang)
        .post_translate(tx, ty + 20.0 * u);
    fill_round_rect(ctx.pm, -10.0 * u, -10.0 * u, pw + 20.0 * u, ph + 20.0 * u, 14.0 * u, [0, 0, 0, 255], 0.35 * a, sh_xf);

    let xf = Transform::from_translate(-pw * 0.5, -ph * 0.5)
        .post_scale(sc, sc)
        .post_rotate(ang)
        .post_translate(tx, ty);
    let paint = PixmapPaint {
        opacity: a.clamp(0.0, 1.0),
        blend_mode: BlendMode::SourceOver,
        quality: FilterQuality::Bilinear,
    };
    ctx.pm.draw_pixmap(0, 0, page_pm.as_ref(), &paint, xf, None);
}

fn draw_mast(
    pm: &mut Pixmap,
    ox: f32,
    oy: f32,
    pw: f32,
    pad: f32,
    sm: [u8; 4],
    hl: [u8; 4],
    tag: &str,
    t: f64,
    small: bool,
    u: f32,
) -> f32 {
    let ms = (if small { 36.0 } else { 56.0 }) * u;
    let y = oy + pad;
    let a = eo(sg(t, 0.3, 0.9)) as f32;
    draw_mark(pm, ox + pad, y, ms, Some(sm), hl, 1.0, a);
    let sz = ms * 0.95;
    let font = FontSpec::archivo(900, sz, -0.04 * sz);
    let w = measure_text("TECH UNWIND", font);
    draw_text(pm, "TECH UNWIND", ox + pw * 0.5 - w * 0.5, y + ms * 0.8, font, sm, TextDrawOpts { align: Align::Left, alpha: a, shadow: false });
    draw_text(pm, &tag.to_uppercase(), ox + pw - pad, y + ms * 0.78, FontSpec::archivo(800, ms * 0.36, 1.0), sm, TextDrawOpts { align: Align::Right, alpha: 0.7 * a, shadow: false });
    let ry = y + ms + ms * 0.35;
    let rp = eo(sg(t, 0.5, 1.3)) as f32;
    fill_rect_rgba(pm, ox + pad, ry, (pw - 2.0 * pad) * rp, (if small { 3.0 } else { 5.0 }) * u, sm, 1.0);
    fill_rect_rgba(pm, ox + pad, ry + (if small { 8.0 } else { 11.0 }) * u, (pw - 2.0 * pad) * rp, 1.5 * u, sm, 1.0);
    ry + (if small { 8.0 } else { 11.0 }) * u + 14.0 * u
}

fn sc_newspaper(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let lc = ctx.w > ctx.h;
    let sm = parse_hex_color(&ctx.theme.sm);
    let hl = parse_hex_color(&ctx.theme.hl);
    let tag = ctx.p.tag.clone();
    let head_txt = ctx.p.head.clone();
    let sub_txt = ctx.p.sub.clone();
    let img_opt = ctx.p.asset_id.and_then(|id| ctx.assets.images.get(&id).cloned());

    draw_paper_page(ctx, t, d, 0.05, |pm, ox, oy, pw, ph| {
        let pad = (if lc { 56.0 } else { 44.0 }) * u;
        let ry = draw_mast(pm, ox, oy, pw, pad, sm, hl, &tag, t, false, u);
        if !sub_txt.is_empty() {
            draw_text(
                pm,
                &sub_txt.to_uppercase(),
                ox + pad,
                ry + 28.0 * u,
                FontSpec::archivo(700, 20.0 * u, 1.0),
                sm,
                TextDrawOpts { align: Align::Left, alpha: 0.65 * eo(sg(t, 0.9, 1.4)) as f32, shadow: false },
            );
        }
        let hy = ry + if !sub_txt.is_empty() { 60.0 } else { 30.0 } * u;
        let b = block_layout(
            &head_txt,
            BlockOpts {
                w: pw - 2.0 * pad,
                h: ph * 0.4,
                s0: (if lc { 118.0 } else { 96.0 }) * u,
                s1: 40.0 * u,
                lh: 1.0,
                sp: -0.035,
                ..Default::default()
            },
        );
        draw_hl_text(pm, &b, ox + pad, hy, t, 1.9, 0.7, sm, hl, u, |i| {
            let p = eo(sg(t, 0.4 + i as f64 * 0.15, 1.1 + i as f64 * 0.15)) as f32;
            (p, (1.0 - p) * b.size * 0.5)
        });
        let cy = hy + b.total_h + 36.0 * u;
        let nc = if lc { 3 } else { 2 };
        let col_w = pw - 2.0 * pad;
        let col_h = oy + ph - pad - cy;
        let gap = 36.0 * u;
        let cw = (col_w - gap * (nc - 1) as f32) / nc as f32;
        let lh = 26.0 * u;
        for c_idx in 0..nc {
            let cx = ox + pad + c_idx as f32 * (cw + gap);
            let mut top = cy;
            if c_idx > 0 {
                fill_rect_rgba(pm, cx - gap * 0.5, cy, 1.5 * u, col_h, sm, 0.15 * eo(sg(t, 1.0, 1.6)) as f32);
            }
            if c_idx == nc - 1 {
                let ia = eo(sg(t, 1.0, 1.6)) as f32;
                if let Some(ref im) = img_opt {
                    let ih_box = col_h * 0.45;
                    let sc = (cw / im.width as f32).max(ih_box / im.height as f32);
                    let iw2 = im.width as f32 * sc;
                    let ih2 = im.height as f32 * sc;
                    if let Some(rect) = Rect::from_xywh(cx, top, cw, ih_box) {
                        let mut mask = Mask::new(pm.width(), pm.height()).unwrap();
                        let mut pb = PathBuilder::new();
                        pb.push_rect(rect);
                        if let Some(path) = pb.finish() {
                            mask.fill_path(&path, FillRule::Winding, false, Transform::identity());
                        }
                        let mut tmp = Pixmap::new(pm.width(), pm.height()).unwrap();
                        draw_image_rect(&mut tmp, im, cx + (cw - iw2) * 0.5, top + (ih_box - ih2) * 0.5, iw2, ih2, ia);
                        pm.draw_pixmap(0, 0, tmp.as_ref(), &PixmapPaint::default(), Transform::identity(), Some(&mask));
                    }
                    fill_rect_rgba(pm, cx, top, cw, ih_box, sm, ia * 0.08);
                } else {
                    fill_rect_rgba(pm, cx, top, cw, col_h * 0.4, sm, 0.14 * ia);
                }
                top += col_h * 0.4 + 22.0 * u;
            }
            let n_rows = ((oy + ph - pad - top) / lh).floor().max(0.0) as usize;
            for i in 0..n_rows {
                let r = ((i as f64 * 12.9898 + c_idx as f64 * 78.233).sin() * 43758.5453).fract().abs() as f32;
                let lw = cw * if i == n_rows - 1 { 0.55 } else { 0.8 + 0.2 * r };
                let al = eo(sg(t, 1.0 + (c_idx * n_rows + i) as f64 * 0.012, 1.5 + (c_idx * n_rows + i) as f64 * 0.012)) as f32;
                fill_rect_rgba(pm, cx, top + i as f32 * lh + 6.0 * u, lw, 9.0 * u, sm, 0.2 * al);
            }
        }
    });
}

fn sc_newshl(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let lc = ctx.w > ctx.h;
    let sm = parse_hex_color(&ctx.theme.sm);
    let hl = parse_hex_color(&ctx.theme.hl);
    let tag = ctx.p.tag.clone();
    let head_txt = ctx.p.head.clone();
    let data_txt = ctx.p.data.clone();

    draw_paper_page(ctx, t, d, 0.05, |pm, ox, oy, pw, ph| {
        let pad = (if lc { 64.0 } else { 44.0 }) * u;
        let ry = draw_mast(pm, ox, oy, pw, pad, sm, hl, &tag, t, true, u);
        let hy = ry + 26.0 * u;
        let b = block_layout(
            &head_txt,
            BlockOpts {
                w: pw - 2.0 * pad,
                h: ph * 0.2,
                s0: (if lc { 76.0 } else { 62.0 }) * u,
                s1: 34.0 * u,
                lh: 1.0,
                sp: -0.035,
                ..Default::default()
            },
        );
        draw_hl_text(pm, &b, ox + pad, hy, t, 1.4, 0.6, sm, hl, u, |i| {
            let p = eo(sg(t, 0.4 + i as f64 * 0.15, 1.1 + i as f64 * 0.15)) as f32;
            (p, (1.0 - p) * b.size * 0.5)
        });
        let by = hy + b.total_h + 34.0 * u;
        let bd = block_layout(
            &data_txt,
            BlockOpts {
                w: pw - 2.0 * pad,
                h: (oy + ph - pad - by).max(40.0),
                s0: (if lc { 78.0 } else { 56.0 }) * u,
                s1: 24.0 * u,
                serif: true,
                weight: 500,
                up: false,
                sp: 0.0,
                lh: 1.4,
            },
        );
        draw_hl_text(pm, &bd, ox + pad, by, t, 2.8, 0.75, sm, hl, u, |i| {
            let p = eo(sg(t, 0.8 + i as f64 * 0.12, 1.4 + i as f64 * 0.12)) as f32;
            (p, (1.0 - p) * 14.0 * u)
        });
    });
}

struct Loc {
    name: String,
    lat: f64,
    lon: f64,
}

fn parse_locs(raw: &str) -> Vec<Loc> {
    raw.lines()
        .filter_map(|s| {
            let p: Vec<&str> = s.split(',').map(|v| v.trim()).collect();
            if p.len() < 3 {
                return None;
            }
            let la = p[p.len() - 2].parse::<f64>().ok()?;
            let lo = p[p.len() - 1].parse::<f64>().ok()?;
            if la.abs() > 85.0 || lo.abs() > 180.0 {
                return None;
            }
            let name = p[..p.len() - 2].join(", ");
            Some(Loc {
                name: if name.is_empty() { "Location".into() } else { name },
                lat: la,
                lon: lo,
            })
        })
        .take(6)
        .collect()
}

fn fmt_coord(la: f64, lo: f64) -> String {
    format!(
        "{:.2}° {}, {:.2}° {}",
        la.abs(),
        if la >= 0.0 { "N" } else { "S" },
        lo.abs(),
        if lo >= 0.0 { "E" } else { "W" }
    )
}

fn sc_map(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let a = (1.0 - sg(t, d - 0.5, d)) as f32;
    let q = sg(t, d - 0.7, d - 0.1) as f32;
    let ls = parse_locs(&ctx.p.data);
    let lc = w > h;
    let m = 64.0 * u;
    let mk = world_map();

    let head = parse_hex_color(&ctx.theme.head);
    let hl = parse_hex_color(&ctx.theme.hl);
    let bg = parse_hex_color(&ctx.theme.bg);
    let sm = parse_hex_color(&ctx.theme.sm);

    if ls.is_empty() {
        draw_text(
            ctx.pm,
            "Add a location: Place, latitude, longitude",
            w * 0.5,
            h * 0.5,
            FontSpec::archivo(700, 36.0 * u, 0.0),
            sm,
            TextDrawOpts { align: Align::Center, alpha: 1.0, shadow: false },
        );
        return;
    }

    let tg = &ls[0];
    let sx0 = w as f64 * 0.96 / 360.0;
    let sx_t = w as f64 / if lc { 60.0 } else { 36.0 };
    let zin = eio(sg(t, 1.2, 4.2));
    let pp = 1.0 - (1.0 - zin).powi(2);
    let ax = if lc { w as f64 * 0.64 } else { w as f64 * 0.5 };
    let ay = if lc { h as f64 * 0.5 } else { h as f64 * 0.42 };
    let lon_f = tg.lon - (ax - w as f64 * 0.5) / sx_t;
    let lat_f = tg.lat + (ay - h as f64 * 0.5) / sx_t;
    let sx = sx0 * (sx_t / sx0).powf(zin);
    let lon0 = 10.0 + (lon_f - 10.0) * pp;
    let lat0 = 15.0 + (lat_f - 15.0) * pp;
    let px_fn = |lo: f64| (w as f64 * 0.5 + (lo - lon0) * sx) as f32;
    let py_fn = |la: f64| (h as f64 * 0.5 - (la - lat0) * sx) as f32;

    let px = px_fn(tg.lon);
    let py = py_fn(tg.lat);
    draw_deco(ctx, Some(px), Some(py), 0.0, None, None);
    let _ = chart_head(ctx, t, a, q, true);

    // Gridlines
    for g in (-150..=180).step_by(30) {
        let gx = px_fn(g as f64);
        if gx > 0.0 && gx < w {
            fill_rect_rgba(ctx.pm, gx - u, 0.0, 2.0 * u, h, head, 0.07 * a);
        }
    }
    for g2 in (-60..=80).step_by(30) {
        let gy = py_fn(g2 as f64);
        if gy > 0.0 && gy < h {
            fill_rect_rgba(ctx.pm, 0.0, gy - u, w, 2.0 * u, head, 0.07 * a);
        }
    }

    let mut cs: u16 = 1;
    while (cs as f64) * 0.5 * sx < 5.5 * u as f64 {
        cs *= 2;
    }
    let rd = (0.9 * u).max((cs as f64 * 0.5 * sx * 0.34) as f32);
    let rev = (eo(sg(t, 0.1, 1.6)) * 1.15) as f32;
    let rad = (eo(sg(t, 3.3, 4.7)) * if lc { 5.5 } else { 4.0 }) as f32;
    let cos_lat = tg.lat.to_radians().cos() as f32;

    let mut pb_dots = PathBuilder::new();
    let mut hp = Vec::new();
    for i in 0..mk.lon.len() {
        if mk.ci[i] % cs != 0 || mk.ri[i] % cs != 0 {
            continue;
        }
        let x = px_fn(mk.lon[i] as f64);
        if x < -9.0 || x > w + 9.0 {
            continue;
        }
        let y = py_fn(mk.lat[i] as f64);
        if y < -9.0 || y > h + 9.0 {
            continue;
        }
        if mk.h[i] * 0.45 + (mk.lon[i] + 180.0) / 360.0 * 0.7 > rev {
            continue;
        }
        let dx = (mk.lon[i] - tg.lon as f32) * cos_lat;
        let dy = mk.lat[i] - tg.lat as f32;
        if rad > 0.0 && dx * dx + dy * dy < rad * rad {
            hp.push((x, y));
        } else {
            pb_dots.push_circle(x, y, rd);
        }
    }
    if let Some(p_dots) = pb_dots.finish() {
        let mut paint = Paint::default();
        paint.set_color(color_u8(head, 0.34 * a));
        paint.anti_alias = true;
        ctx.pm.fill_path(&p_dots, &paint, FillRule::Winding, Transform::identity(), None);
    }
    if !hp.is_empty() {
        let mut pb_hp = PathBuilder::new();
        for (hx, hy) in hp {
            pb_hp.push_circle(hx, hy, rd * 1.3);
        }
        if let Some(p_hp) = pb_hp.finish() {
            let mut paint = Paint::default();
            paint.set_color(color_u8(hl, a));
            paint.anti_alias = true;
            ctx.pm.fill_path(&p_hp, &paint, FillRule::Winding, Transform::identity(), None);
        }
    }

    // Secondary pins
    for (s, loc) in ls.iter().enumerate().skip(1) {
        let sxp = px_fn(loc.lon);
        let syp = py_fn(loc.lat);
        let sa = (eo(sg(t, 0.7 + s as f64 * 0.2, 1.3 + s as f64 * 0.2)) * (1.0 - sg(t, 3.2, 4.2))) as f32 * a;
        if sa > 0.0 && sxp > 0.0 && sxp < w && syp > 0.0 && syp < h {
            fill_circle(ctx.pm, sxp, syp, 9.0 * u, hl, sa);
            let rr = (16.0 + 10.0 * ((t * 0.8 + s as f64 * 0.3) % 1.0) as f32) * u;
            stroke_arc(ctx.pm, sxp, syp, rr, 0.0, std::f32::consts::TAU, hl, sa * 0.5, 3.0 * u, None, false);
            let short = loc.name.split(',').next().unwrap_or("").to_uppercase();
            draw_text(ctx.pm, &short, sxp + 18.0 * u, syp + 8.0 * u, FontSpec::archivo(800, 24.0 * u, 1.0), sm, TextDrawOpts { align: Align::Left, alpha: sa, shadow: false });
        }
    }

    let pa = sg(t, 3.5, 4.2);
    let ca = eo(sg(t, 4.2, 5.0)) as f32;
    let ex = (1.0 - eo(sg(t, d - 0.6, d - 0.1))) as f32;
    if t > 3.6 {
        for k in 0..3 {
            let ph = (((t - 3.6) / 1.7 + k as f64 / 3.0) % 1.0) as f32;
            stroke_arc(ctx.pm, px, py, (14.0 + ph * 110.0) * u, 0.0, std::f32::consts::TAU, hl, (1.0 - ph) * 0.75 * a, 4.0 * u, None, false);
        }
    }
    if pa > 0.0 {
        let dy = -(1.0 - eo(pa)) as f32 * 150.0 * u;
        let pal = (pa * 2.0).min(1.0) as f32 * a;
        fill_circle(ctx.pm, px, py + dy, 18.0 * u, hl, pal);
        stroke_arc(ctx.pm, px, py + dy, 18.0 * u, 0.0, std::f32::consts::TAU, bg, pal, 5.0 * u, None, false);
        fill_circle(ctx.pm, px, py + dy, 6.0 * u, bg, pal);
    }
    if ca > 0.0 {
        let cw = if lc { (w * 0.34).min(640.0 * u) } else { w - 2.0 * m };
        let ns = block_layout(
            &tg.name.to_uppercase(),
            BlockOpts {
                w: cw - 56.0 * u,
                h: 140.0 * u,
                s0: (if lc { 58.0 } else { 54.0 }) * u,
                s1: 26.0 * u,
                lh: 1.0,
                sp: -0.035,
                ..Default::default()
            },
        );
        let cs2 = 26.0 * u;
        let sb = &ctx.p.sub;
        let ch = 28.0 * u + ns.total_h + 14.0 * u + cs2 + (if sb.is_empty() { 0.0 } else { 46.0 * u }) + 28.0 * u;
        let cx0 = m;
        let cy0 = if lc { h - m - ch - 40.0 * u } else { h - m - ch };
        let off = -(1.0 - ca) * (cw + m) - (1.0 - ex) * (cw + m);
        fill_round_rect(ctx.pm, cx0 + off, cy0, cw, ch, 18.0 * u, head, a, Transform::identity());
        draw_lines_block(ctx.pm, &ns, cx0 + off + 28.0 * u, cy0 + 28.0 * u, bg, bg, Align::Left, w, u, |_, _| (a, 0.0));
        draw_text(
            ctx.pm,
            &fmt_coord(tg.lat, tg.lon),
            cx0 + off + 28.0 * u,
            cy0 + 28.0 * u + ns.total_h + 14.0 * u + cs2 * 0.8,
            FontSpec::archivo(700, cs2, 0.0),
            bg,
            TextDrawOpts { align: Align::Left, alpha: 0.7 * a, shadow: false },
        );
        if !sb.is_empty() {
            draw_text(
                ctx.pm,
                sb,
                cx0 + off + 28.0 * u,
                cy0 + ch - 30.0 * u,
                FontSpec::serif(500, false, 28.0 * u, 0.0),
                bg,
                TextDrawOpts { align: Align::Left, alpha: a, shadow: false },
            );
        }
        let lp = eo(sg(t, 4.6, 5.4)) as f32 * ex;
        let sx1 = if lc { cx0 + cw + off } else { px };
        let sy1 = if lc { cy0 + ch * 0.5 } else { cy0 };
        let mut pb = PathBuilder::new();
        pb.move_to(sx1, sy1);
        pb.line_to(sx1 + (px - sx1) * lp, sy1 + (py + (if lc { 0.0 } else { 22.0 * u }) - sy1) * lp);
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color(color_u8(hl, a));
            paint.anti_alias = true;
            let stroke = Stroke { width: 3.0 * u, ..Default::default() };
            ctx.pm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }
}

fn draw_heart_path(cx: f32, cy: f32, s: f32) -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    pb.move_to(cx, cy + s * 0.9);
    pb.cubic_to(cx - s * 1.6, cy - s * 0.2, cx - s * 0.9, cy - s * 1.2, cx, cy - s * 0.5);
    pb.cubic_to(cx + s * 0.9, cy - s * 1.2, cx + s * 1.6, cy - s * 0.2, cx, cy + s * 0.9);
    pb.close();
    pb.finish()
}

fn sc_scroll(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let a = (1.0 - sg(t, d - 0.5, d)) as f32;
    let q = sg(t, d - 0.7, d - 0.1) as f32;
    let lc = w > h;
    let m = 64.0 * u;
    let mut posts: Vec<String> = ctx.p.data.lines().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).take(6).collect();
    if posts.is_empty() {
        posts.push("Add post headlines in the box on the left".into());
    }

    let pht = h * if lc { 0.78 } else { 0.58 };
    let k = pht / 1000.0;
    let cx = if lc { w * 0.72 } else { w * 0.5 };
    let cy = if lc { h * 0.44 } else { h * 0.6 };
    let ein = eo(sg(t, 0.0, 1.0)) as f32;
    let out = eo(sg(t, d - 0.6, d - 0.05)) as f32;
    let pw = 470.0_f32;
    let sw = 426.0_f32;
    let sl = -213.0_f32;
    let st = -478.0_f32;
    let sb = 478.0_f32;
    let pitch = 772.0_f32;
    let ft = -358.0_f32;
    let sws = [1.2_f64, 4.5, 7.8];
    let taps = [3.2_f64, 6.5];

    let hl = parse_hex_color(&ctx.theme.hl);
    let head = parse_hex_color(&ctx.theme.head);
    let bg = parse_hex_color(&ctx.theme.bg);
    let ink = parse_hex_color(brand::INK);
    let forest = parse_hex_color(brand::FOREST);
    let green = parse_hex_color(brand::GREEN);
    let moss = parse_hex_color(brand::MOSS);
    let skin = parse_hex_color(&ctx.theme.sm);

    draw_deco(ctx, Some(cx), Some(cy), 0.0, None, None);
    let p_h = 64.0 * u;
    draw_pill(ctx.pm, &ctx.p.tag, m, m, p_h, hl, bg, ebk(sg(t, 0.1, 0.6)) as f32, eo(sg(t, 0.1, 0.5)) as f32 * a);
    let hy = m + p_h + 34.0 * u;
    let b = block_layout(
        &ctx.p.head,
        BlockOpts {
            w: if lc { w * 0.4 } else { w - 2.0 * m },
            h: if lc { h * 0.5 } else { h * 0.14 },
            s0: (if lc { 110.0 } else { 90.0 }) * u,
            s1: 34.0 * u,
            ..Default::default()
        },
    );
    draw_lines_block(ctx.pm, &b, m, hy, head, hl, Align::Left, w, u, |i, _| {
        let p = eo(sg(t, 0.3 + i as f64 * 0.14, 1.0 + i as f64 * 0.14)) as f32;
        (1.0, (1.0 - p) * b.size * 1.05 - q * b.size * 1.05)
    });
    if !ctx.p.sub.is_empty() {
        draw_text(ctx.pm, &ctx.p.sub, m, hy + b.total_h + 40.0 * u, FontSpec::archivo(600, 28.0 * u, 0.0), head, TextDrawOpts { align: Align::Left, alpha: 0.7 * eo(sg(t, 0.9, 1.4)) as f32 * a, shadow: false });
    }

    let mut scr = 0.0_f32;
    for (ix, &s) in sws.iter().enumerate() {
        let tau = t - s;
        if tau > 0.0 {
            let lam = 0.3;
            let tt = 2.6;
            let fg = |v: f64| 1.0 - (1.0 + v / lam) * (-v / lam).exp();
            let dist = if ix > 0 { pitch } else { pitch - 100.0 };
            scr += dist * if tau >= tt { 1.0 } else { (fg(tau) / fg(tt)) as f32 };
        }
    }

    let en = eio(sg(t, 0.5, 1.2)) as f32;
    let mut tip_x = 250.0 + (130.0 - 250.0) * en;
    let mut tip_y = 150.0 + (330.0 - 150.0) * en;
    let mut press = 0.0_f32;
    for &s in &sws {
        tip_y -= 140.0 * (eio(sg(t, s, s + 0.3)) - eio(sg(t, s + 0.38, s + 1.15))) as f32;
        tip_x += 70.0 * (std::f64::consts::PI * sg(t, s + 0.3, s + 1.15)).sin() as f32;
    }
    let pulse = |s: f64| (eio(sg(t, s, s + 0.1)) * (1.0 - eio(sg(t, s + 0.1, s + 0.24)))) as f32;
    for &tp in &taps {
        let mv = (eio(sg(t, tp - 0.55, tp - 0.05)) * (1.0 - eio(sg(t, tp + 0.65, tp + 1.2)))) as f32;
        tip_x += (110.0 - tip_x) * mv;
        tip_y += (300.0 - tip_y) * mv;
        press = press.max(pulse(tp)).max(pulse(tp + 0.25));
    }

    // Render phone + hand into an offscreen 1200x2000 buffer centered at (600, 750) then transform onto stage
    let mut ph_pm = Pixmap::new(1200, 2200).unwrap();
    let ox = 600.0_f32;
    let oy = 750.0_f32;

    // Sleeve & cuff polygons
    let draw_poly = |pm: &mut Pixmap, pts: &[(f32, f32)], col: [u8; 4], al: f32| {
        let mut pb = PathBuilder::new();
        for (i, &(x, y)) in pts.iter().enumerate() {
            if i == 0 { pb.move_to(ox + x, oy + y); } else { pb.line_to(ox + x, oy + y); }
        }
        pb.close();
        if let Some(p) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color(color_u8(col, al));
            paint.anti_alias = true;
            pm.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
        }
    };
    draw_poly(&mut ph_pm, &[(-10.0, 1080.0), (450.0, 1080.0), (520.0, 1750.0), (-60.0, 1750.0)], hl, 1.0);
    draw_poly(&mut ph_pm, &[(-11.0, 1080.0), (449.0, 1080.0), (455.0, 1150.0), (-14.0, 1150.0)], forest, 1.0);
    draw_poly(&mut ph_pm, &[
        (236.0, 300.0), (300.0, 255.0), (362.0, 330.0), (392.0, 430.0), (392.0, 560.0),
        (366.0, 700.0), (366.0, 860.0), (408.0, 1000.0), (430.0, 1500.0), (20.0, 1500.0),
        (14.0, 1100.0), (10.0, 900.0), (-10.0, 740.0), (-70.0, 640.0), (-171.0, 520.0),
        (-235.0, 500.0), (-235.0, 300.0),
    ], skin, 1.0);

    let draw_capsule = |pm: &mut Pixmap, cx0: f32, cy0: f32, ln: f32, wd: f32, ang: f32, col: [u8; 4], al: f32| {
        let xf = Transform::from_rotate(ang).post_translate(ox + cx0, oy + cy0);
        fill_round_rect(pm, -ln * 0.5, -wd * 0.5, ln, wd, wd * 0.5, col, al, xf);
    };
    draw_capsule(&mut ph_pm, -326.0, -185.0, 230.0, 110.0, 40.0, skin, 1.0);

    // Phone shadow + body + screen
    fill_round_rect(&mut ph_pm, ox - pw * 0.5 - 10.0, oy - 500.0 + 34.0, pw + 20.0, 1020.0, 78.0, [0, 0, 0, 255], 0.45, Transform::identity());
    fill_round_rect(&mut ph_pm, ox - pw * 0.5, oy - 500.0, pw, 1000.0, 74.0, [10, 26, 18, 255], 1.0, Transform::identity());
    stroke_round_rect(&mut ph_pm, ox - pw * 0.5, oy - 500.0, pw, 1000.0, 74.0, [255, 255, 255, 255], 0.14, 4.0, Transform::identity());
    fill_rect_rgba(&mut ph_pm, ox - pw * 0.5 - 5.0, oy - 260.0, 6.0, 90.0, [20, 42, 30, 255], 1.0);
    fill_rect_rgba(&mut ph_pm, ox + pw * 0.5 - 1.0, oy - 200.0, 6.0, 150.0, [20, 42, 30, 255], 1.0);

    // Clipped screen
    if let Some(scr_path) = round_rect_path(ox + sl, oy + st, sw, 956.0, 54.0) {
        let mut mask = Mask::new(ph_pm.width(), ph_pm.height()).unwrap();
        mask.fill_path(&scr_path, FillRule::Winding, false, Transform::identity());
        let mut scr_pm = Pixmap::new(ph_pm.width(), ph_pm.height()).unwrap();
        fill_rect_rgba(&mut scr_pm, ox + sl, oy + st, sw, 956.0, ink, 1.0);

        for i in 0..5 {
            let y0 = ft + i as f32 * pitch - scr;
            if y0 > sb || y0 + pitch < st {
                continue;
            }
            let txt = &posts[i % posts.len()];
            let liked = taps.iter().enumerate().any(|(n, &tp)| i == n + 1 && t > tp + 0.1);
            let im = y0 + 64.0;
            fill_circle(&mut scr_pm, ox + sl + 36.0, oy + y0 + 32.0, 21.0, hl, 1.0);
            draw_mark(&mut scr_pm, ox + sl + 25.0, oy + y0 + 21.0, 22.0, None, ink, 1.0, 1.0);
            draw_text(&mut scr_pm, "techunwind", ox + sl + 70.0, oy + y0 + 40.0, FontSpec::archivo(700, 23.0, 0.0), [242, 245, 234, 255], TextDrawOpts::default());
            draw_text(&mut scr_pm, "•••", ox + sl + sw - 34.0, oy + y0 + 38.0, FontSpec::archivo(800, 22.0, 0.0), [242, 245, 234, 255], TextDrawOpts { align: Align::Right, alpha: 1.0, shadow: false });

            let sty = i % 4;
            let card_bg = [ink, hl, [242, 245, 234, 255], forest][sty];
            let hc = [[242, 245, 234, 255], ink, ink, [242, 245, 234, 255]][sty];
            let ac = [hl, forest, moss, hl][sty];
            fill_rect_rgba(&mut scr_pm, ox + sl, oy + im, sw, 532.0, card_bg, 1.0);
            if sty == 0 {
                if let Some(shader) = RadialGradient::new(
                    Point::from_xy(ox + sl, oy + im + 200.0),
                    Point::from_xy(ox + sl, oy + im + 200.0),
                    300.0,
                    vec![
                        GradientStop::new(0.0, Color::from_rgba8(green[0], green[1], green[2], 140)),
                        GradientStop::new(1.0, Color::from_rgba8(green[0], green[1], green[2], 0)),
                    ],
                    SpreadMode::Pad,
                    Transform::identity(),
                ) {
                    let mut p = Paint::default();
                    p.shader = shader;
                    if let Some(r) = Rect::from_xywh(ox + sl, oy + im, sw, 532.0) {
                        scr_pm.fill_rect(r, &p, Transform::identity(), None);
                    }
                }
                stroke_arc(&mut scr_pm, ox + sl, oy + im + 200.0, 118.0, 0.0, std::f32::consts::TAU, hl, 0.35, 3.0, None, false);
            }
            let (mbg, mfg) = if sty == 0 || sty == 3 { (hl, ink) } else { (ink, hl) };
            draw_mark(&mut scr_pm, ox + sl + 26.0, oy + im + 26.0, 46.0, Some(mbg), mfg, 1.0, 1.0);
            let cb = block_layout(
                txt,
                BlockOpts {
                    w: sw * 0.84,
                    h: 260.0,
                    s0: 62.0,
                    s1: 22.0,
                    lh: 0.98,
                    sp: -0.035,
                    ..Default::default()
                },
            );
            draw_lines_block(&mut scr_pm, &cb, ox + sl + sw * 0.08, oy + im + 532.0 - cb.total_h - 40.0, hc, ac, Align::Left, 1200.0, 1.0, |_, _| (1.0, 0.0));

            let ay = oy + im + 532.0 + 34.0;
            if let Some(hp) = draw_heart_path(ox + sl + 30.0, ay, 14.0) {
                if liked {
                    let mut p = Paint::default();
                    p.set_color(color_u8(hl, 1.0));
                    p.anti_alias = true;
                    scr_pm.fill_path(&hp, &p, FillRule::Winding, Transform::identity(), None);
                } else {
                    let mut p = Paint::default();
                    p.set_color(color_u8([242, 245, 234, 255], 1.0));
                    p.anti_alias = true;
                    scr_pm.stroke_path(&hp, &p, &Stroke { width: 3.2, ..Default::default() }, Transform::identity(), None);
                }
            }
            draw_text(&mut scr_pm, "12.4K likes", ox + sl + 22.0, ay + 48.0, FontSpec::archivo(800, 22.0, 0.0), [242, 245, 234, 255], TextDrawOpts::default());
            fill_rect_rgba(&mut scr_pm, ox + sl + 22.0, ay + 64.0, sw * 0.82, 9.0, [242, 245, 234, 255], 0.22);
            fill_rect_rgba(&mut scr_pm, ox + sl + 22.0, ay + 84.0, sw * 0.5, 9.0, [242, 245, 234, 255], 0.22);
        }

        // Status bar & dynamic island
        fill_rect_rgba(&mut scr_pm, ox + sl, oy + st, sw, 124.0, ink, 1.0);
        fill_round_rect(&mut scr_pm, ox - 58.0, oy + st + 14.0, 116.0, 34.0, 17.0, [0, 0, 0, 255], 1.0, Transform::identity());
        draw_text(&mut scr_pm, "9:41", ox + sl + 34.0, oy + st + 42.0, FontSpec::archivo(800, 22.0, 0.0), [242, 245, 234, 255], TextDrawOpts::default());
        stroke_round_rect(&mut scr_pm, ox + sl + sw - 76.0, oy + st + 26.0, 34.0, 17.0, 5.0, [242, 245, 234, 255], 0.7, 2.5, Transform::identity());
        fill_rect_rgba(&mut scr_pm, ox + sl + sw - 73.0, oy + st + 29.0, 22.0, 11.0, [242, 245, 234, 255], 0.7);
        draw_mark(&mut scr_pm, ox + sl + 22.0, oy + st + 66.0, 38.0, Some(hl), ink, 1.0, 1.0);
        draw_text(&mut scr_pm, "TECH UNWIND", ox + sl + 70.0, oy + st + 96.0, FontSpec::archivo(900, 26.0, -1.0), [242, 245, 234, 255], TextDrawOpts::default());

        // Tap burst hearts
        for &tp in &taps {
            let p = sg(t, tp + 0.05, tp + 0.85);
            if p > 0.0 && p < 1.0 {
                let s = 60.0 * ebk((p * 2.2).min(1.0)) as f32;
                let al = (1.0 - sg(p, 0.6, 1.0)) as f32;
                if let Some(hp) = draw_heart_path(ox + 110.0, oy + 300.0, s) {
                    let mut pnt = Paint::default();
                    pnt.set_color(color_u8(hl, al));
                    pnt.anti_alias = true;
                    scr_pm.fill_path(&hp, &pnt, FillRule::Winding, Transform::identity(), None);
                }
            }
        }
        ph_pm.draw_pixmap(0, 0, scr_pm.as_ref(), &PixmapPaint::default(), Transform::identity(), Some(&mask));
    }

    // Fingers & thumb
    draw_capsule(&mut ph_pm, -244.0, -10.0, 250.0, 114.0, 40.0, skin, 1.0);
    draw_capsule(&mut ph_pm, -260.0, 130.0, 240.0, 108.0, 40.0, skin, 1.0);
    draw_capsule(&mut ph_pm, -274.0, 250.0, 200.0, 92.0, 40.0, skin, 1.0);
    draw_thumb(&mut ph_pm, ox, oy, tip_x, tip_y + 8.0 * press, press, skin);

    if press > 0.0 {
        stroke_arc(&mut ph_pm, ox + tip_x, oy + tip_y + 8.0 * press, 64.0 + 50.0 * press, 0.0, std::f32::consts::TAU, [242, 245, 234, 255], 0.5 * press, 5.0, None, false);
    }

    let xf = Transform::from_translate(-ox, -oy)
        .post_scale(k, k)
        .post_rotate(-(1.0 - ein) * 6.0)
        .post_translate(cx, cy + (1.0 - ein) * h * 0.6 + out * h * 0.6);
    ctx.pm.draw_pixmap(0, 0, ph_pm.as_ref(), &PixmapPaint { opacity: 1.0, blend_mode: BlendMode::SourceOver, quality: FilterQuality::Bilinear }, xf, None);
}

fn draw_thumb(pm: &mut Pixmap, ox: f32, oy: f32, tx2: f32, ty2: f32, pr: f32, skin: [u8; 4]) {
    let b0 = [330.0_f32, 560.0_f32];
    let dx = tx2 - b0[0];
    let dy = ty2 - b0[1];
    let d = dx.hypot(dy).max(1.0);
    let ux = dx / d;
    let uy = dy / d;
    let cv = 0.24 - 0.15 * cl(((d - 300.0) / 130.0) as f64) as f32;
    let mxp = (b0[0] + tx2) * 0.5 + (-uy) * cv * d;
    let myp = (b0[1] + ty2) * 0.5 + ux * cv * d;
    let n = 24usize;
    let mut pts = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let s2 = i as f32 / n as f32;
        let a = 1.0 - s2;
        let px = a * a * b0[0] + 2.0 * a * s2 * mxp + s2 * s2 * tx2;
        let py = a * a * b0[1] + 2.0 * a * s2 * myp + s2 * s2 * ty2;
        let qx = 2.0 * a * (mxp - b0[0]) + 2.0 * s2 * (tx2 - mxp);
        let qy = 2.0 * a * (myp - b0[1]) + 2.0 * s2 * (ty2 - myp);
        let l = qx.hypot(qy).max(1.0);
        let w = (142.0 - 46.0 * s2) * (if i == n { 1.0 - 0.05 * pr } else { 1.0 }) * 0.5;
        pts.push((px, py, qx / l, qy / l, -qy / l, qx / l, w));
    }
    let build_shape = |pad: f32, shx: f32, shy: f32| -> Option<tiny_skia::Path> {
        let mut pb = PathBuilder::new();
        for (i, &(px, py, _, _, nx, ny, w)) in pts.iter().enumerate() {
            let x = ox + px + nx * (w + pad) + shx;
            let y = oy + py + ny * (w + pad) + shy;
            if i == 0 { pb.move_to(x, y); } else { pb.line_to(x, y); }
        }
        for &(px, py, _, _, nx, ny, w) in pts.iter().rev() {
            let x = ox + px - nx * (w + pad) + shx;
            let y = oy + py - ny * (w + pad) + shy;
            pb.line_to(x, y);
        }
        pb.close();
        pb.finish()
    };
    if let Some(sh) = build_shape(0.0, 16.0, 24.0) {
        let mut p = Paint::default();
        p.set_color(color_u8([0, 0, 0, 255], 0.28));
        p.anti_alias = true;
        pm.fill_path(&sh, &p, FillRule::Winding, Transform::identity(), None);
    }
    if let Some(bd) = build_shape(0.0, 0.0, 0.0) {
        let mut p = Paint::default();
        p.set_color(color_u8(skin, 1.0));
        p.anti_alias = true;
        pm.fill_path(&bd, &p, FillRule::Winding, Transform::identity(), None);
    }
    let t3 = pts[n];
    fill_circle(pm, ox + t3.0, oy + t3.1, t3.6, skin, 1.0);
    let nail_col = [
        (skin[0] as f32 * 0.62 + 255.0 * 0.38) as u8,
        (skin[1] as f32 * 0.62 + 233.0 * 0.38) as u8,
        (skin[2] as f32 * 0.62 + 218.0 * 0.38) as u8,
        255,
    ];
    let ang = t3.3.atan2(t3.2).to_degrees() + 90.0;
    let xf = Transform::from_rotate(ang).post_translate(ox + t3.0 - t3.2 * 50.0, oy + t3.1 - t3.3 * 50.0);
    fill_round_rect(pm, -23.0, -34.0, 46.0, 60.0, 19.0, nail_col, 1.0, xf);
}
