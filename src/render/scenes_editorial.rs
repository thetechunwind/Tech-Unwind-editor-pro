use tiny_skia::{
    FillRule, Mask, Paint, PathBuilder, Pixmap, PixmapPaint, Rect, Stroke, Transform,
};

use crate::media::DecodedImage;
use crate::model::{brand, ebk, eio, eo, lum, parse_hex_color, sg};
use crate::render::{
    color_u8, draw_deco, draw_image_rect, draw_logo_tl, draw_mark, draw_pill, draw_shim,
    fill_circle, fill_ellipse, fill_rect_rgba, fill_round_rect, mix_hex, round_rect_path,
    stroke_arc, stroke_round_rect, RenderCtx,
};
use crate::text::{
    block_layout, draw_lines_block, draw_text, measure_text, Align, BlockOpts, FontSpec,
    TextDrawOpts,
};

pub fn render(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    match ctx.p.tpl.as_str() {
        "kinword" => sc_kinword(ctx, t, d),
        "kinchips" => sc_kinchips(ctx, t, d),
        "kinfall" => sc_kinfall(ctx, t, d),
        "pixpost" => sc_pixpost(ctx, t, d),
        "storytitle" => sc_storytitle(ctx, t, d),
        "weeklyintro" => sc_weeklyintro(ctx, t, d),
        "divider" => sc_divider(ctx, t, d),
        "chapter" => sc_chapter(ctx, t, d),
        "sourcetag" => sc_sourcetag(ctx, t, d),
        "endcard" => sc_endcard(ctx, t, d),
        "callouts" => sc_callouts(ctx, t, d),
        "quotecard" => sc_quotecard(ctx, t, d),
        _ => {}
    }
}

fn hsh(n: f64) -> f64 {
    let s = (n * 12.9898).sin() * 43758.5453;
    s - s.floor()
}

fn words_of(raw: &str) -> Vec<String> {
    let v: Vec<String> = raw
        .lines()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .take(8)
        .collect();
    if v.is_empty() {
        vec!["Add words".into()]
    } else {
        v
    }
}

fn fit_word(s: &str, max_w: f32, max_h: f32) -> f32 {
    let w = measure_text(s, FontSpec::archivo(900, 100.0, -3.5)).max(1.0);
    max_h.min(100.0 * max_w / w)
}

fn type_word(
    pm: &mut Pixmap,
    s: &str,
    cx: f32,
    cy: f32,
    sz: f32,
    col: [u8; 4],
    t: f64,
    t0: f64,
    step: f64,
    a: f32,
) {
    let font = FontSpec::archivo(900, sz, -0.035 * sz);
    let w = measure_text(s, font);
    let x0 = cx - w * 0.5;
    let chars: Vec<char> = s.chars().collect();
    for (i, &ch) in chars.iter().enumerate() {
        if ch == ' ' {
            continue;
        }
        let prefix: String = chars[..i].iter().collect();
        let xo = measure_text(&prefix, font);
        let al = eo(sg(t, t0 + i as f64 * step, t0 + i as f64 * step + 0.18)) as f32;
        let q = ebk(sg(t, t0 + i as f64 * step, t0 + i as f64 * step + 0.32)) as f32;
        if al <= 0.001 {
            continue;
        }
        let mut buf = [0u8; 4];
        let ch_str = ch.encode_utf8(&mut buf);
        draw_text(
            pm,
            ch_str,
            x0 + xo,
            cy + sz * 0.35 + (1.0 - q) * sz * 0.28,
            font,
            col,
            TextDrawOpts {
                align: Align::Left,
                alpha: al * a,
                shadow: false,
            },
        );
    }
}

fn sc_kinword(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let w = ctx.w;
    let h = ctx.h;
    let ws: Vec<String> = words_of(&ctx.p.data).into_iter().map(|s| s.to_uppercase()).collect();
    let n = ws.len();
    let sl = d / n.max(1) as f64;
    let i = ((t / sl).floor() as usize).min(n - 1);
    let lt = t - i as f64 * sl;
    let tr = 0.32;
    let bg_c = parse_hex_color(&ctx.theme.bg);
    let hd_c = parse_hex_color(&ctx.theme.head);
    let hl_c = parse_hex_color(&ctx.theme.hl);
    let col_pair = |k: usize| -> ([u8; 4], [u8; 4]) {
        if k % 2 == 1 { (hd_c, bg_c) } else { (bg_c, hd_c) }
    };
    let (cb, cf) = col_pair(i);
    let (pb, _) = if i > 0 { col_pair(i - 1) } else { (cb, cf) };

    fill_rect_rgba(ctx.pm, 0.0, 0.0, w, h, pb, 1.0);
    let wp = if i == 0 { 1.0 } else { eio(sg(lt, 0.0, tr)) as f32 };
    fill_rect_rgba(ctx.pm, 0.0, h * (1.0 - wp), w, h * wp + 1.0, cb, 1.0);
    if cb == bg_c {
        draw_shim(ctx.pm, w, h, hl_c, 1.0);
    }
    let sz = fit_word(&ws[i], w * 0.8, h * 0.3);
    type_word(ctx.pm, &ws[i], w * 0.5, h * 0.5, sz, cf, lt, if i == 0 { 0.08 } else { tr * 0.55 }, 0.05, 1.0);
}

fn sc_kinchips(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let ws: Vec<String> = words_of(&ctx.p.data).into_iter().map(|s| s.to_uppercase()).collect();
    let n = ws.len();
    let ch_h = h * 0.13;
    let fs = ch_h * 0.4;
    let pitch = ch_h * 1.32;
    let a = (1.0 - sg(t, d - 0.4, d)) as f32;
    let q = eio(sg(t, 1.1, 1.8)) as f32;

    let bg_hex = &ctx.theme.bg;
    let hd_hex = &ctx.theme.head;
    let hl_hex = &ctx.theme.hl;
    let bg_c = parse_hex_color(bg_hex);
    let hd_c = parse_hex_color(hd_hex);
    let hl_c = parse_hex_color(hl_hex);

    let cw_fn = |k: usize| -> f32 {
        measure_text(&ws[k % n], FontSpec::archivo(800, fs, -0.02 * fs)) + ch_h * 1.15
    };

    fill_rect_rgba(ctx.pm, 0.0, 0.0, w, h, hd_c, 1.0);
    let w0 = cw_fn(0);
    let cx0 = (w - w0) * 0.5;
    let cy0 = (h - ch_h) * 0.5;

    if t < 1.8 {
        let rx = cx0 * q;
        let ry = cy0 * q;
        let rw = w + (w0 - w) * q;
        let rh = h + (ch_h - h) * q;
        fill_round_rect(ctx.pm, rx, ry, rw, rh, ch_h * 0.22 * q, bg_c, 1.0, Transform::identity());
        if q < 0.02 {
            draw_shim(ctx.pm, w, h, hl_c, 1.0);
        }
        let sz0 = fit_word(&ws[0], w * 0.8, h * 0.3);
        let sz = sz0 + (fs - sz0) * q;
        if t < 1.1 {
            type_word(ctx.pm, &ws[0], w * 0.5, h * 0.5, sz0, hd_c, t, 0.08, 0.05, 1.0);
        } else {
            draw_text(
                ctx.pm,
                &ws[0],
                w * 0.5,
                h * 0.5 + sz * 0.35,
                FontSpec::archivo(900, sz, -0.035 * sz),
                hd_c,
                TextDrawOpts { align: Align::Center, alpha: 1.0, shadow: false },
            );
        }
    }

    if t >= 1.5 {
        let mut pos = 0.0_f64;
        for s in 0..10 {
            pos += eio(sg(t, 2.1 + s as f64, 2.7 + s as f64));
        }
        let k_start = ((pos.floor() as isize) - 2).max(0) as usize;
        let k_end = (pos.floor() as usize) + 4;
        for k in k_start..=k_end {
            let dk = k as f64 - pos;
            let e = if k < 1 {
                1.0
            } else {
                eo(sg(t, 1.55 + 0.14 * (k.min(3) as f64), 1.95 + 0.14 * (k.min(3) as f64)))
            };
            if e <= 0.0 {
                continue;
            }
            let wi = k % n;
            let wd = cw_fn(k);
            let y = h * 0.5 + dk as f32 * pitch + (1.0 - e as f32) * h * 0.25;
            let al = e as f32
                * a
                * if dk < 0.0 {
                    1.0 - sg(-dk, 0.5, 1.3) as f32
                } else {
                    1.0 - sg(dk, 2.2, 3.0) as f32
                };
            if al <= 0.001 {
                continue;
            }
            let fill = if dk <= 0.0 {
                bg_c
            } else if dk <= 1.0 {
                mix_hex(bg_hex, hl_hex, dk)
            } else {
                mix_hex(hl_hex, hd_hex, dk - 1.0)
            };
            let tc = if dk <= 0.0 {
                hd_c
            } else if dk <= 1.0 {
                mix_hex(hd_hex, brand::INK, dk)
            } else {
                mix_hex(brand::INK, bg_hex, dk - 1.0)
            };
            fill_round_rect(ctx.pm, (w - wd) * 0.5, y - ch_h * 0.5, wd, ch_h, ch_h * 0.22, fill, al, Transform::identity());
            stroke_round_rect(ctx.pm, (w - wd) * 0.5, y - ch_h * 0.5, wd, ch_h, ch_h * 0.22, bg_c, al, 2.0 * u, Transform::identity());
            draw_text(
                ctx.pm,
                &ws[wi],
                w * 0.5,
                y + fs * 0.35,
                FontSpec::archivo(800, fs, -0.02 * fs),
                tc,
                TextDrawOpts { align: Align::Center, alpha: al, shadow: false },
            );
        }
    }
}

fn sc_kinfall(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let lc = w > h;
    let a = (1.0 - sg(t, d - 0.4, d)) as f32;
    let word: String = (if ctx.p.head.is_empty() { "UNWIND" } else { &ctx.p.head })
        .replace('*', "")
        .to_uppercase()
        .split_whitespace()
        .collect::<String>()
        .chars()
        .take(12)
        .collect();
    let fw = if lc { w * 0.52 } else { w * 0.86 };
    let fh = if lc { h * 0.7 } else { h * 0.46 };
    let fx = (w - fw) * 0.5;
    let fy = (h - fh) * 0.5;

    let bg_c = parse_hex_color(&ctx.theme.bg);
    let hd_c = parse_hex_color(&ctx.theme.head);
    let hl_c = parse_hex_color(&ctx.theme.hl);
    let sm_c = parse_hex_color(&ctx.theme.sm);

    fill_rect_rgba(ctx.pm, 0.0, 0.0, w, h, bg_c, 1.0);
    draw_shim(ctx.pm, w, h, hl_c, 1.0);

    let fa = eo(sg(t, 0.0, 0.5)) as f32;
    fill_round_rect(ctx.pm, fx, fy, fw, fh, 28.0 * u, hd_c, 0.05 * a * fa, Transform::identity());
    stroke_round_rect(ctx.pm, fx, fy, fw, fh, 28.0 * u, hd_c, 0.55 * a * fa, 2.5 * u, Transform::identity());

    #[derive(Clone, Copy)]
    enum FallItem {
        Char(char),
        Icon(usize),
    }
    let mut items = Vec::new();
    let mut ic = 0usize;
    for (i, ch) in word.chars().enumerate() {
        items.push(FallItem::Char(ch));
        if i % 2 == 1 && ic < 4 {
            items.push(FallItem::Icon(ic));
            ic += 1;
        }
    }
    while ic < 4 {
        items.push(FallItem::Icon(ic));
        ic += 1;
    }

    let m = items.len();
    let sz = (fh * 0.34).min(fw / (m as f32 * 0.62));
    let mut rank: Vec<usize> = (0..m).collect();
    rank.sort_by(|&p, &q| {
        hsh(p as f64 + 3.7).total_cmp(&hsh(q as f64 + 3.7))
    });
    let mut slot = vec![0usize; m];
    for (r, &v) in rank.iter().enumerate() {
        slot[v] = r;
    }

    let drop_y = |dd: f64| -> f64 {
        if dd < 0.5 {
            (dd / 0.5).powi(2)
        } else if dd < 0.72 {
            let u2 = (dd - 0.5) / 0.22;
            1.0 - 0.2 * 4.0 * u2 * (1.0 - u2)
        } else if dd < 0.86 {
            let u3 = (dd - 0.72) / 0.14;
            1.0 - 0.07 * 4.0 * u3 * (1.0 - u3)
        } else {
            1.0
        }
    };

    if let Some(clip_path) = round_rect_path(fx, fy, fw, fh, 28.0 * u) {
        let mut mask = Mask::new(ctx.pm.width(), ctx.pm.height()).unwrap();
        mask.fill_path(&clip_path, FillRule::Winding, false, Transform::identity());
        let mut tmp = Pixmap::new(ctx.pm.width(), ctx.pm.height()).unwrap();
        let floor_y = fy + fh - sz * 0.62;

        for (i, &it) in items.iter().enumerate() {
            let tau = (t - (0.5 + i as f64 * 0.17)) / 1.0;
            if tau < 0.0 {
                continue;
            }
            let xf_pos = fx
                + fw * (0.08 + 0.84 * (slot[i] as f32 + 0.5) / m as f32)
                + (hsh(i as f64 * 7.1) as f32 - 0.5) * sz * 0.4;
            let pile = if hsh(i as f64 * 3.3) > 0.62 {
                sz * 0.5 * hsh(i as f64 * 5.9) as f32
            } else {
                0.0
            };
            let y0 = fy - sz;
            let y = y0 + (floor_y - pile - y0) * drop_y(tau) as f32;
            let fa2 = (hsh(i as f64 * 1.7) - 0.5) * 2.0 * 70.0 * std::f64::consts::PI / 180.0;
            let spin = (if hsh(i as f64 * 2.3) > 0.5 { 1.0 } else { -1.0 })
                * (1.0 - eo((tau / 0.5).min(1.0)))
                * 3.2;
            let wob = 0.07 * (-6.0 * (tau - 0.5).max(0.0)).exp() * (18.0 * tau).sin();
            let ang_deg = ((fa2 * eo((tau / 0.6).min(1.0)) + spin + wob) as f32).to_degrees();

            let box_s = (sz * 1.6).ceil().max(16.0) as u32;
            let mut ipm = Pixmap::new(box_s, box_s).unwrap();
            let icx = box_s as f32 * 0.5;
            let icy = box_s as f32 * 0.5;
            match it {
                FallItem::Char(ch) => {
                    let mut b = [0u8; 4];
                    let s = ch.encode_utf8(&mut b);
                    draw_text(
                        &mut ipm,
                        s,
                        icx,
                        icy + sz * 0.34,
                        FontSpec::archivo(900, sz, -0.035 * sz),
                        hd_c,
                        TextDrawOpts { align: Align::Center, alpha: a, shadow: false },
                    );
                }
                FallItem::Icon(k) => {
                    let s = sz * 0.7;
                    match k {
                        0 => {
                            for j in 0..3 {
                                let rot = j as f32 * 60.0;
                                let xform = Transform::from_rotate(rot).post_translate(icx, icy);
                                fill_round_rect(&mut ipm, -s * 0.065, -s * 0.5, s * 0.13, s, s * 0.065, hl_c, a, xform);
                            }
                        }
                        1 => {
                            fill_round_rect(&mut ipm, icx - s * 0.5, icy - s * 0.5, s, s, s * 0.22, sm_c, a, Transform::identity());
                            fill_rect_rgba(&mut ipm, icx - s * 0.22, icy - s * 0.045, s * 0.44, s * 0.09, hd_c, a);
                            fill_rect_rgba(&mut ipm, icx - s * 0.045, icy - s * 0.22, s * 0.09, s * 0.44, hd_c, a);
                        }
                        2 => {
                            fill_circle(&mut ipm, icx, icy, s * 0.5, sm_c, a);
                            fill_circle(&mut ipm, icx, icy, s * 0.18, hd_c, a);
                        }
                        _ => {
                            fill_round_rect(&mut ipm, icx - s * 0.5, icy - s * 0.5, s, s, s * 0.22, hd_c, 0.14 * a, Transform::identity());
                            stroke_round_rect(&mut ipm, icx - s * 0.5, icy - s * 0.5, s, s, s * 0.22, hd_c, a, s * 0.06, Transform::identity());
                        }
                    }
                }
            }
            let xf = Transform::from_translate(-icx, -icy)
                .post_rotate(ang_deg)
                .post_translate(xf_pos, y);
            tmp.draw_pixmap(0, 0, ipm.as_ref(), &PixmapPaint::default(), xf, None);
        }
        ctx.pm.draw_pixmap(0, 0, tmp.as_ref(), &PixmapPaint::default(), Transform::identity(), Some(&mask));
    }
}

fn dots_for(img: Option<&DecodedImage>, cols: usize, rows: usize) -> Vec<f32> {
    let mut out = vec![0.0_f32; cols * rows];
    if let Some(im) = img {
        let iw = im.width as f32;
        let ih = im.height as f32;
        let k = (cols as f32 / iw).max(rows as f32 / ih);
        let ox = (cols as f32 - iw * k) * 0.5;
        let oy = (rows as f32 - ih * k) * 0.5;
        for r in 0..rows {
            for c in 0..cols {
                let sx = (((c as f32 + 0.5 - ox) / k) as i32).clamp(0, im.width as i32 - 1) as u32;
                let sy = (((r as f32 + 0.5 - oy) / k) as i32).clamp(0, im.height as i32 - 1) as u32;
                let idx = ((sy * im.width + sx) * 4) as usize;
                let pr = im.straight_rgba[idx] as f32;
                let pg = im.straight_rgba[idx + 1] as f32;
                let pb = im.straight_rgba[idx + 2] as f32;
                let pa = im.straight_rgba[idx + 3] as f32 / 255.0;
                out[r * cols + c] = pa * (0.3 + 0.7 * (0.299 * pr + 0.587 * pg + 0.114 * pb) / 255.0);
            }
        }
    } else {
        // Fallback procedural icon pattern
        for r in 0..rows {
            for c in 0..cols {
                let dx = (c as f32 / cols as f32) - 0.5;
                let dy = (r as f32 / rows as f32) - 0.5;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist < 0.34 && dist > 0.16 {
                    out[r * cols + c] = 0.9;
                }
            }
        }
    }
    out
}

fn sc_pixpost(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let lc = w > h;
    let a = (1.0 - sg(t, d - 0.45, d)) as f32;
    let mp = eio(sg(t, 2.9, 3.9)) as f32;
    let res = eio(sg(t, 2.8, 3.6)) as f32;
    let fh = h * if lc { 0.8 } else { 0.62 };
    let w0 = fh * 0.5;
    let w1 = fh * 0.78;
    let fw = w0 + (w1 - w0) * mp;
    let fx = (w - fw) * 0.5;
    let fy = (h - fh) * 0.5;
    let rad = (10.0 + 34.0 * mp) * u;

    let bg_c = parse_hex_color(&ctx.theme.bg);
    let hd_c = parse_hex_color(&ctx.theme.head);
    let hl_c = parse_hex_color(&ctx.theme.hl);
    fill_rect_rgba(ctx.pm, 0.0, 0.0, w, h, bg_c, 1.0);
    draw_shim(ctx.pm, w, h, hl_c, 1.0);
    stroke_round_rect(ctx.pm, fx, fy, fw, fh, rad, hd_c, 0.7 * a * eo(sg(t, 0.0, 0.5)) as f32, 2.5 * u, Transform::identity());

    let ix = fx + fw * 0.07;
    let iy = fy + fh * (0.04 + 0.09 * mp);
    let iw = fw * 0.86;
    let ih = fh * (0.92 - 0.19 * mp - 0.04);
    let gw = 30usize;
    let gh = ((gw as f32 * (0.88 * fh)) / (0.86 * w0)).round() as usize;
    let img_opt = ctx.p.asset_id.and_then(|id| ctx.assets.images.get(&id).cloned());
    let dots = dots_for(img_opt.as_ref(), gw, gh.max(1));
    let cwid = iw / gw as f32;
    let chei = ih / gh.max(1) as f32;

    if res < 1.0 {
        let mut pb = PathBuilder::new();
        for j in 0..gh {
            for i in 0..gw {
                let v = dots[j * gw + i];
                if v < 0.06 {
                    continue;
                }
                let h2 = hsh(i as f64 * 31.0 + j as f64 * 17.3);
                let ap = ebk(sg(t, 0.3 + h2 * 0.9, 0.65 + h2 * 0.9)) as f32;
                if ap <= 0.0 {
                    continue;
                }
                let r = cwid.min(chei) * 0.47 * v.sqrt() * ap * (1.0 + 0.07 * (t * 3.2 + h2 * 9.0).sin() as f32) * (1.0 + res * 0.5);
                let px = ix + (i as f32 + 0.5) * cwid;
                let py = iy + (j as f32 + 0.5) * chei;
                if r > 0.2 {
                    pb.push_circle(px, py, r);
                }
            }
        }
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color(color_u8(hd_c, a * (1.0 - res)));
            paint.anti_alias = true;
            ctx.pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
        }
    }

    let ra = eio(sg(t, 3.0, 3.8)) as f32 * a;
    if ra > 0.001 {
        if let Some(clip_path) = round_rect_path(ix, iy, iw, ih, rad * 0.6) {
            let mut mask = Mask::new(ctx.pm.width(), ctx.pm.height()).unwrap();
            mask.fill_path(&clip_path, FillRule::Winding, false, Transform::identity());
            let mut tmp = Pixmap::new(ctx.pm.width(), ctx.pm.height()).unwrap();
            if let Some(ref im) = img_opt {
                let sw = im.width as f32;
                let sh = im.height as f32;
                let k = (iw / sw).max(ih / sh);
                draw_image_rect(&mut tmp, im, ix + (iw - sw * k) * 0.5, iy + (ih - sh * k) * 0.5, sw * k, sh * k, ra);
            } else {
                let ms = iw.min(ih) * 0.5;
                draw_mark(&mut tmp, ix + iw * 0.5 - ms * 0.5, iy + ih * 0.5 - ms * 0.5, ms, Some(hl_c), bg_c, 1.0, ra);
            }
            ctx.pm.draw_pixmap(0, 0, tmp.as_ref(), &PixmapPaint::default(), Transform::identity(), Some(&mask));
        }
    }

    let ca = eo(sg(t, 3.5, 4.2)) as f32 * a;
    if ca > 0.001 {
        let hy = fy + fh * 0.058;
        let r0 = fh * 0.024;
        fill_circle(ctx.pm, fx + fw * 0.09, hy, r0, hl_c, ca);
        draw_mark(ctx.pm, fx + fw * 0.09 - r0 * 0.6, hy - r0 * 0.6, r0 * 1.2, None, bg_c, 1.0, ca);
        let acct = if ctx.p.sub.is_empty() { "techunwind" } else { &ctx.p.sub };
        draw_text(ctx.pm, acct, fx + fw * 0.09 + r0 * 1.7, hy + fh * 0.008, FontSpec::archivo(700, fh * 0.022, 0.0), hd_c, TextDrawOpts { align: Align::Left, alpha: ca, shadow: false });
        for dd in 0..3 {
            fill_circle(ctx.pm, fx + fw * 0.84 + dd as f32 * fh * 0.018, hy, fh * 0.0045, hd_c, ca);
        }
        let fy2 = fy + fh * 0.945;
        let s = fh * 0.02;
        let liked = t > 5.45;
        if let Some(hp) = {
            let mut pb = PathBuilder::new();
            let hx = fx + fw * 0.1;
            pb.move_to(hx, fy2 + s * 0.9);
            pb.cubic_to(hx - s * 1.6, fy2 - s * 0.2, hx - s * 0.9, fy2 - s * 1.2, hx, fy2 - s * 0.5);
            pb.cubic_to(hx + s * 0.9, fy2 - s * 1.2, hx + s * 1.6, fy2 - s * 0.2, hx, fy2 + s * 0.9);
            pb.close();
            pb.finish()
        } {
            let mut paint = Paint::default();
            paint.anti_alias = true;
            if liked {
                paint.set_color(color_u8(hl_c, ca));
                ctx.pm.fill_path(&hp, &paint, FillRule::Winding, Transform::identity(), None);
            } else {
                paint.set_color(color_u8(hd_c, ca));
                ctx.pm.stroke_path(&hp, &paint, &Stroke { width: 2.2 * u, ..Default::default() }, Transform::identity(), None);
            }
        }
        stroke_arc(ctx.pm, fx + fw * 0.2, fy2, s * 0.9, 0.0, std::f32::consts::TAU, hd_c, ca, 2.2 * u, None, false);
    }

    if t > 4.5 && t < 5.8 {
        let hp = sg(t, 4.5, 5.2);
        let hs = fh * 0.11 * ebk((hp * 1.6).min(1.0)) as f32;
        let ha = a * (1.0 - sg(t, 5.4, 5.8)) as f32;
        let hx = ix + iw * 0.5;
        let hy = iy + ih * 0.5;
        let mut pb = PathBuilder::new();
        pb.move_to(hx, hy + hs * 0.9);
        pb.cubic_to(hx - hs * 1.6, hy - hs * 0.2, hx - hs * 0.9, hy - hs * 1.2, hx, hy - hs * 0.5);
        pb.cubic_to(hx + hs * 0.9, hy - hs * 1.2, hx + hs * 1.6, hy - hs * 0.2, hx, hy + hs * 0.9);
        pb.close();
        if let Some(path) = pb.finish() {
            let mut p1 = Paint::default();
            p1.set_color(color_u8(hl_c, ha));
            p1.anti_alias = true;
            ctx.pm.fill_path(&path, &p1, FillRule::Winding, Transform::identity(), None);
        }
    }
}

fn sc_storytitle(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let lc = w > h;
    let m = 64.0 * u;
    let a = (1.0 - sg(t, d - 0.3, d)) as f32;
    let q = eo(sg(t, d - 0.3, d)) as f32;
    let tot: f32 = ctx
        .p
        .sub
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect::<String>()
        .parse::<f32>()
        .unwrap_or(8.0)
        .max(1.0);
    let cur: f32 = ctx
        .p
        .num
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect::<String>()
        .parse::<f32>()
        .unwrap_or(1.0)
        .max(1.0);

    let bg_c = parse_hex_color(&ctx.theme.bg);
    let hd_c = parse_hex_color(&ctx.theme.head);
    let hl_c = parse_hex_color(&ctx.theme.hl);

    fill_rect_rgba(ctx.pm, 0.0, 0.0, w, h, bg_c, 1.0);
    draw_shim(ctx.pm, w, h, hl_c, 1.0);
    fill_rect_rgba(ctx.pm, m, m * 0.9, w - 2.0 * m, 4.0 * u, hd_c, 0.18);
    fill_rect_rgba(ctx.pm, m, m * 0.9, (w - 2.0 * m) * (cur / tot) * eo(sg(t, 0.1, 0.7)) as f32, 4.0 * u, hl_c, 1.0);
    draw_text(ctx.pm, "TECH UNWIND · THIS WEEK", m, m * 0.9 + 44.0 * u, FontSpec::archivo(800, 24.0 * u, 1.0), hd_c, TextDrawOpts { align: Align::Left, alpha: 0.8 * a, shadow: false });

    let ns = format!("{:02}", cur as u32);
    let sz = (h * 0.4).min(w * 0.5);
    let p = eo(sg(t, 0.15, 0.8)) as f32;
    draw_text(ctx.pm, &ns, m - 6.0 * u, h * 0.46 + sz * 0.2 + (1.0 - p) * sz * 0.25, FontSpec::archivo(900, sz, -0.05 * sz), hl_c, TextDrawOpts { align: Align::Left, alpha: p * a, shadow: false });
    draw_pill(ctx.pm, &ctx.p.tag, m, h * 0.54, 60.0 * u, hd_c, bg_c, ebk(sg(t, 0.4, 0.9)) as f32, eo(sg(t, 0.4, 0.8)) as f32 * a);

    let b = block_layout(
        &ctx.p.head,
        BlockOpts {
            w: w - 2.0 * m,
            h: h * 0.28,
            s0: (if lc { 110.0 } else { 96.0 }) * u,
            s1: 34.0 * u,
            ..Default::default()
        },
    );
    draw_lines_block(ctx.pm, &b, m, h * 0.54 + 84.0 * u, hd_c, hl_c, Align::Left, w, u, |i, _| {
        let pp = eo(sg(t, 0.55 + i as f64 * 0.12, 1.15 + i as f64 * 0.12)) as f32;
        (1.0, (1.0 - pp) * b.size * 1.05 - q * b.size * 1.05)
    });
}

fn sc_weeklyintro(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let lc = w > h;
    let m = 64.0 * u;
    let a = (1.0 - sg(t, d - 0.4, d)) as f32;

    let bg_c = parse_hex_color(&ctx.theme.bg);
    let hd_c = parse_hex_color(&ctx.theme.head);
    let hl_c = parse_hex_color(&ctx.theme.hl);

    fill_rect_rgba(ctx.pm, 0.0, 0.0, w, h, bg_c, 1.0);
    draw_deco(
        ctx,
        Some(if lc { w * 0.8 } else { w * 0.5 }),
        Some(if lc { h * 0.45 } else { h * 0.3 }),
        w.min(h) * 0.3 * eo(sg(t, 0.0, 0.9)) as f32,
        Some(if lc { w * 0.72 } else { w * 0.5 }),
        Some(if lc { h * 0.45 } else { h * 0.3 }),
    );
    draw_logo_tl(ctx, sg(t, 0.1, 0.6) as f32 * a);
    draw_pill(ctx.pm, &ctx.p.tag, m, h * 0.15, 60.0 * u, hl_c, bg_c, ebk(sg(t, 0.2, 0.7)) as f32, eo(sg(t, 0.2, 0.6)) as f32 * a);
    let ep = format!("EP. {}", if ctx.p.num.is_empty() { "1" } else { &ctx.p.num });
    draw_text(ctx.pm, &ep, m, h * 0.15 + 130.0 * u, FontSpec::archivo(900, 40.0 * u, -1.0), hd_c, TextDrawOpts { align: Align::Left, alpha: eo(sg(t, 0.3, 0.8)) as f32 * a, shadow: false });

    let head_txt = if ctx.p.head.is_empty() { "The week in tech, *unwound*" } else { &ctx.p.head };
    let b = block_layout(
        head_txt,
        BlockOpts {
            w: if lc { w * 0.55 } else { w - 2.0 * m },
            h: h * 0.3,
            s0: (if lc { 130.0 } else { 108.0 }) * u,
            s1: 40.0 * u,
            ..Default::default()
        },
    );
    draw_lines_block(ctx.pm, &b, m, h * 0.15 + 170.0 * u, hd_c, hl_c, Align::Left, w, u, |i, _| {
        let p = eo(sg(t, 0.4 + i as f64 * 0.14, 1.0 + i as f64 * 0.14)) as f32;
        (1.0, (1.0 - p) * b.size * 1.05)
    });

    let it: Vec<&str> = ctx.p.data.lines().map(|s| s.trim()).filter(|s| !s.is_empty()).take(5).collect();
    let y0 = h * 0.68;
    let rh = (70.0 * u).min((h * 0.28) / it.len().max(1) as f32);
    let rw = if lc { w * 0.5 } else { w - 2.0 * m };
    for (i, s) in it.iter().enumerate() {
        let p = eo(sg(t, 1.5 + i as f64 * 0.18, 2.0 + i as f64 * 0.18)) as f32;
        let y = y0 + i as f32 * rh;
        fill_rect_rgba(ctx.pm, m, y, rw * p, 2.0 * u, hd_c, 0.22 * p * a);
        draw_text(ctx.pm, &format!("0{}", i + 1), m, y + rh * 0.7, FontSpec::archivo(900, rh * 0.42, 0.0), hl_c, TextDrawOpts { align: Align::Left, alpha: p * a, shadow: false });
        draw_text(ctx.pm, s, m + rh * 0.95, y + rh * 0.7, FontSpec::archivo(700, rh * 0.42, 0.0), hd_c, TextDrawOpts { align: Align::Left, alpha: p * a, shadow: false });
    }
}

fn sc_divider(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let m = 64.0 * u;
    let p = eio(sg(t, 0.0, 0.35)) as f32;
    let q = eio(sg(t, d - 0.35, d)) as f32;
    let x0 = w * q;
    let x1 = w * p;
    let vis = (sg(t, 0.2, 0.5) * (1.0 - sg(t, d - 0.3, d - 0.1))) as f32;
    let w_txt = if ctx.p.head.is_empty() { "AI".to_string() } else { ctx.p.head.to_uppercase() };

    let bg_c = parse_hex_color(&ctx.theme.bg);
    let hl_c = parse_hex_color(&ctx.theme.hl);
    fill_rect_rgba(ctx.pm, 0.0, 0.0, w, h, bg_c, 1.0);
    let bw = (x1 - x0).max(0.0);
    if bw > 0.5 {
        if let Some(rect) = Rect::from_xywh(x0, 0.0, bw, h) {
            let mut mask = Mask::new(ctx.pm.width(), ctx.pm.height()).unwrap();
            let mut pb = PathBuilder::new();
            pb.push_rect(rect);
            if let Some(path) = pb.finish() {
                mask.fill_path(&path, FillRule::Winding, false, Transform::identity());
            }
            let mut tmp = Pixmap::new(ctx.pm.width(), ctx.pm.height()).unwrap();
            fill_rect_rgba(&mut tmp, x0, 0.0, bw, h, hl_c, 1.0);
            let num: u32 = ctx.p.num.trim().parse().unwrap_or(1);
            draw_text(&mut tmp, &format!("SECTION {:02}", num), m, h * 0.36, FontSpec::archivo(800, 30.0 * u, 2.0), bg_c, TextDrawOpts { align: Align::Left, alpha: vis, shadow: false });
            let sz = fit_word(&w_txt, w - 2.0 * m, h * 0.34);
            draw_text(&mut tmp, &w_txt, m, h * 0.36 + sz * 0.95, FontSpec::archivo(900, sz, -0.05 * sz), bg_c, TextDrawOpts { align: Align::Left, alpha: vis, shadow: false });
            ctx.pm.draw_pixmap(0, 0, tmp.as_ref(), &PixmapPaint::default(), Transform::identity(), Some(&mask));
        }
    }
}

fn sc_chapter(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let m = 64.0 * u;
    let lc = w > h;
    let a = (1.0 - sg(t, d - 0.4, d)) as f32;
    let tot: usize = ctx
        .p
        .sub
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect::<String>()
        .parse::<usize>()
        .unwrap_or(6)
        .max(1);
    let cur: usize = ctx
        .p
        .num
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect::<String>()
        .parse::<usize>()
        .unwrap_or(1)
        .max(1);

    let bg_c = parse_hex_color(&ctx.theme.bg);
    let hd_c = parse_hex_color(&ctx.theme.head);
    let hl_c = parse_hex_color(&ctx.theme.hl);
    fill_rect_rgba(ctx.pm, 0.0, 0.0, w, h, bg_c, 1.0);
    draw_mark(ctx.pm, m, m * 0.9, 46.0 * u, Some(hd_c), bg_c, 1.0, a * eo(sg(t, 0.0, 0.4)) as f32);
    draw_text(ctx.pm, "TECH TALKS", m + 64.0 * u, m * 0.9 + 34.0 * u, FontSpec::archivo(800, 24.0 * u, 2.0), hd_c, TextDrawOpts { align: Align::Left, alpha: 0.85 * a, shadow: false });
    if !ctx.p.tag.is_empty() {
        draw_text(ctx.pm, &ctx.p.tag, w - m, m * 0.9 + 34.0 * u, FontSpec::serif(500, false, 26.0 * u, 0.0), hd_c, TextDrawOpts { align: Align::Right, alpha: 0.65 * a, shadow: false });
    }
    fill_rect_rgba(ctx.pm, m, h * 0.3, (if lc { w * 0.12 } else { w * 0.2 }) * eo(sg(t, 0.2, 0.7)) as f32, 5.0 * u, hl_c, 1.0);
    draw_text(ctx.pm, &format!("Chapter {cur}"), m, h * 0.3 + 64.0 * u, FontSpec::serif(500, false, 40.0 * u, 0.0), hl_c, TextDrawOpts { align: Align::Left, alpha: eo(sg(t, 0.25, 0.85)) as f32 * a, shadow: false });

    let b = block_layout(
        &ctx.p.head,
        BlockOpts {
            w: w - 2.0 * m,
            h: h * 0.4,
            s0: (if lc { 140.0 } else { 112.0 }) * u,
            s1: 40.0 * u,
            serif: true,
            weight: 500,
            up: false,
            sp: -0.02,
            lh: 1.02,
        },
    );
    draw_lines_block(ctx.pm, &b, m, h * 0.3 + 110.0 * u, hd_c, hl_c, Align::Left, w, u, |i, _| {
        let pp = eo(sg(t, 0.45 + i as f64 * 0.14, 1.1 + i as f64 * 0.14)) as f32;
        (pp * a, (1.0 - pp) * b.size * 0.5)
    });

    for i in 0..tot {
        fill_circle(ctx.pm, m + 8.0 * u + i as f32 * 30.0 * u, h - m, 8.0 * u, if i < cur { hl_c } else { hd_c }, if i < cur { 1.0 } else { 0.2 });
    }
}

fn sc_sourcetag(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let m = 64.0 * u;
    let a = (eo(sg(t, 0.0, 0.4)) * (1.0 - sg(t, d - 0.3, d))) as f32;
    let s = 26.0 * u;
    let lb = if ctx.p.sub.is_empty() { "Reuters" } else { &ctx.p.sub };
    let font = FontSpec::archivo(800, s, 0.0);
    let bw = measure_text(lb, font) + s * 2.8;
    let y = ctx.h - m * 2.3;
    let xoff = (1.0 - a) * -40.0 * u;
    let hl_c = parse_hex_color(&ctx.theme.hl);
    let hd_c = parse_hex_color(&ctx.theme.head);

    fill_round_rect(ctx.pm, m + xoff, y, bw, s * 2.3, s * 1.15, [7, 23, 15, 255], 0.62 * a, Transform::identity());
    fill_circle(ctx.pm, m + xoff + s * 0.95, y + s * 1.15, s * 0.3, hl_c, a);
    draw_text(ctx.pm, "SOURCE", m + xoff + s * 1.7, y + s * 0.95, FontSpec::archivo(700, s * 0.6, 1.5), hd_c, TextDrawOpts { align: Align::Left, alpha: a * 0.7, shadow: false });
    draw_text(ctx.pm, lb, m + xoff + s * 1.7, y + s * 1.8, font, hd_c, TextDrawOpts { align: Align::Left, alpha: a, shadow: false });
}

fn sc_endcard(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let a = (1.0 - sg(t, d - 0.4, d)) as f32;
    let r = w.min(h) * 0.2;
    let cy = h * 0.34;
    let bg_c = parse_hex_color(&ctx.theme.bg);
    let hl_c = parse_hex_color(&ctx.theme.hl);
    let hd_c = parse_hex_color(&ctx.theme.head);
    let ink = parse_hex_color(brand::INK);

    fill_rect_rgba(ctx.pm, 0.0, 0.0, w, h, bg_c, 1.0);
    draw_deco(ctx, Some(w * 0.5), Some(cy), r * 1.5 * eo(sg(t, 0.0, 0.8)) as f32, None, None);
    let z = (r * ebk(sg(t, 0.1, 0.8)) as f32).max(1.0);
    draw_mark(ctx.pm, w * 0.5 - z * 0.5, cy - z * 0.5, z, Some(hl_c), ink, 1.0, a);

    let sz = (110.0 * u).min(w * 0.8 / 12.0);
    let ty = cy + r * 0.5 + sz * 1.5;
    let font = FontSpec::archivo(900, sz, -0.04 * sz);
    let total_w = measure_text("TECH UNWIND.", font);
    let ea = eo(sg(t, 0.5, 1.0)) as f32 * a;
    draw_text(ctx.pm, "TECH UNWIND", w * 0.5 - total_w * 0.5, ty, font, hd_c, TextDrawOpts { align: Align::Left, alpha: ea, shadow: false });
    let w1 = measure_text("TECH UNWIND", font);
    draw_text(ctx.pm, ".", w * 0.5 - total_w * 0.5 + w1, ty, font, hl_c, TextDrawOpts { align: Align::Left, alpha: ea, shadow: false });

    let tag_line = if ctx.p.head.is_empty() { "Daily tech, explained." } else { &ctx.p.head };
    draw_text(ctx.pm, tag_line, w * 0.5, ty + sz * 0.8, FontSpec::serif(500, false, sz * 0.34, 0.0), hd_c, TextDrawOpts { align: Align::Center, alpha: eo(sg(t, 0.8, 1.3)) as f32 * a, shadow: false });

    let it: Vec<String> = ctx.p.data.lines().map(|s| s.trim().to_uppercase()).filter(|s| !s.is_empty()).take(4).collect();
    let fs = (34.0 * u).min(w * 0.04);
    let ph = fs * 2.3;
    let bfont = FontSpec::archivo(800, fs, 0.0);
    let ws: Vec<f32> = it.iter().map(|s| measure_text(s, bfont) + fs * 2.0).collect();
    let tot: f32 = ws.iter().sum::<f32>() + (it.len().saturating_sub(1) as f32) * fs * 0.6;
    let mut px = (w - tot) * 0.5;
    let py = ty + sz * 1.6;
    for (i, s) in it.iter().enumerate() {
        let p = ebk(sg(t, 1.2 + i as f64 * 0.15, 1.6 + i as f64 * 0.15)) as f32;
        draw_pill(ctx.pm, s, px, py, ph, if i == 0 { hl_c } else { hd_c }, ink, p, eo(sg(t, 1.2 + i as f64 * 0.15, 1.5 + i as f64 * 0.15)) as f32 * a);
        px += ws[i] + fs * 0.6;
    }
    if !ctx.p.sub.is_empty() {
        draw_text(ctx.pm, &ctx.p.sub, w * 0.5, py + ph * 2.1, FontSpec::archivo(700, fs * 0.9, 0.0), hd_c, TextDrawOpts { align: Align::Center, alpha: eo(sg(t, 1.8, 2.3)) as f32 * a * 0.8, shadow: false });
    }
}

fn sc_callouts(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let lc = w > h;
    let m = 64.0 * u;
    let a = (1.0 - sg(t, d - 0.4, d)) as f32;
    let s = w.min(h) * 0.5;
    let cx = w * 0.5;
    let cy = h * 0.52;
    let p = ebk(sg(t, 0.2, 0.9)) as f32;

    let bg_c = parse_hex_color(&ctx.theme.bg);
    let hd_c = parse_hex_color(&ctx.theme.head);
    let hl_c = parse_hex_color(&ctx.theme.hl);
    let ink = parse_hex_color(brand::INK);

    fill_rect_rgba(ctx.pm, 0.0, 0.0, w, h, bg_c, 1.0);
    if !ctx.p.head.is_empty() {
        draw_text(ctx.pm, &ctx.p.head, m, m * 1.3, FontSpec::serif(500, false, 44.0 * u, 0.0), hd_c, TextDrawOpts { align: Align::Left, alpha: eo(sg(t, 0.1, 0.6)) as f32 * a, shadow: false });
    }
    fill_ellipse(ctx.pm, cx, cy + s * 0.52, s * 0.34 * p.max(0.0), s * 0.05 * p.max(0.0), [0, 0, 0, 255], a * eo(sg(t, 0.3, 0.9)) as f32 * 0.16);

    let p_sc = p.max(0.001);
    if let Some(im) = ctx.p.asset_id.and_then(|id| ctx.assets.images.get(&id)) {
        let k = (s / im.width as f32).min(s / im.height as f32) * p_sc;
        let dw = im.width as f32 * k;
        let dh = im.height as f32 * k;
        draw_image_rect(ctx.pm, im, cx - dw * 0.5, cy - dh * 0.5, dw, dh, a);
    } else {
        let ms = s * 0.5 * p_sc;
        draw_mark(ctx.pm, cx - ms * 0.5, cy - ms * 0.5, ms, Some(hl_c), ink, 1.0, a);
    }

    let it: Vec<String> = ctx.p.data.lines().map(|l| l.trim().to_uppercase()).filter(|l| !l.is_empty()).take(5).collect();
    let pos = [(-0.66_f32, -0.34_f32), (0.66, -0.38), (-0.7, 0.2), (0.7, 0.16), (0.0, 0.7)];
    let tg = [(-0.16_f32, -0.14_f32), (0.16, -0.2), (-0.2, 0.08), (0.2, 0.04), (0.0, 0.28)];
    let fs = (30.0 * u).min(w * 0.036);
    let tfont = FontSpec::archivo(800, fs, 0.0);
    let txt_col = if lum(&ctx.theme.hl) > 0.55 { ink } else { bg_c };

    for (i, label) in it.iter().enumerate() {
        let lp = eo(sg(t, 1.0 + i as f64 * 0.35, 1.5 + i as f64 * 0.35)) as f32;
        let tw = measure_text(label, tfont) + fs * 1.6;
        let tx0 = cx + pos[i].0 * s * if lc { 1.25 } else { 1.05 };
        let ty0 = cy + pos[i].1 * s;
        let gx = cx + tg[i].0 * s;
        let gy = cy + tg[i].1 * s;

        let mut pb = PathBuilder::new();
        pb.move_to(gx, gy);
        pb.line_to(gx + (tx0 - gx) * lp, gy + (ty0 - gy) * lp);
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color(color_u8(hl_c, a));
            paint.anti_alias = true;
            ctx.pm.stroke_path(&path, &paint, &Stroke { width: 2.5 * u, ..Default::default() }, Transform::identity(), None);
        }
        fill_circle(ctx.pm, gx, gy, 7.0 * u * lp, hl_c, a);
        fill_round_rect(ctx.pm, tx0 - tw * 0.5, ty0 - fs * 0.95, tw, fs * 1.9, fs * 0.4, hl_c, a * lp, Transform::identity());
        draw_text(ctx.pm, label, tx0, ty0 + fs * 0.32, tfont, txt_col, TextDrawOpts { align: Align::Center, alpha: a * lp, shadow: false });
    }
}

fn sc_quotecard(ctx: &mut RenderCtx<'_>, t: f64, d: f64) {
    let u = ctx.u;
    let w = ctx.w;
    let h = ctx.h;
    let m = 64.0 * u;
    let lc = w > h;
    let a = (1.0 - sg(t, d - 0.4, d)) as f32;
    let bg_c = parse_hex_color(&ctx.theme.bg);
    let hd_c = parse_hex_color(&ctx.theme.head);
    let hl_c = parse_hex_color(&ctx.theme.hl);

    fill_rect_rgba(ctx.pm, 0.0, 0.0, w, h, bg_c, 1.0);
    draw_text(ctx.pm, "“", m - 10.0 * u, h * 0.34, FontSpec::serif(500, false, (h * 0.42).min(w * 0.5), 0.0), hl_c, TextDrawOpts { align: Align::Left, alpha: eo(sg(t, 0.1, 0.7)) as f32 * a, shadow: false });

    let b = block_layout(
        &ctx.p.head,
        BlockOpts {
            w: if lc { w * 0.72 } else { w - 2.0 * m },
            h: h * 0.42,
            s0: (if lc { 84.0 } else { 72.0 }) * u,
            s1: 30.0 * u,
            serif: true,
            weight: 500,
            up: false,
            sp: 0.0,
            lh: 1.22,
        },
    );
    let y = h * 0.4;
    let font = FontSpec::serif(500, false, b.size, 0.0);
    let mut i = 0usize;
    for (li, line) in b.lines.iter().enumerate() {
        let mut px = m;
        let by = y + li as f32 * b.size * b.lh + b.size * 0.82;
        for (j, k) in line.iter().enumerate() {
            if j > 0 && !k.g {
                px += b.sp;
            }
            let p = eo(sg(t, 0.5 + i as f64 * 0.09, 0.9 + i as f64 * 0.09)) as f32;
            i += 1;
            draw_text(ctx.pm, &k.w, px, by + (1.0 - p) * 18.0 * u, font, if k.h { hl_c } else { hd_c }, TextDrawOpts { align: Align::Left, alpha: p * a, shadow: false });
            px += k.tw;
        }
    }
    let e = 0.5 + i as f64 * 0.09 + 0.3;
    let ya = y + b.total_h + 56.0 * u;
    fill_rect_rgba(ctx.pm, m, ya, 80.0 * u * eo(sg(t, e, e + 0.4)) as f32, 4.0 * u, hl_c, 1.0);
    draw_text(ctx.pm, &ctx.p.sub, m, ya + 50.0 * u, FontSpec::archivo(700, 30.0 * u, 0.5), hd_c, TextDrawOpts { align: Align::Left, alpha: eo(sg(t, e + 0.1, e + 0.5)) as f32 * a, shadow: false });
}
