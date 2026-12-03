use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, Vec2};

use crate::model::{eval_prop, remove_keyframe, ClipKind, TrackKind, TF_PROPS};
use crate::srt_whisper::{apply_chunks_to_timeline, is_srt_format, parse_srt};
use crate::ui::{theme, EditorApp, KfPopoverState, TimelineDrag};

const GUT: f32 = 136.0;
const RUL: f32 = 24.0;
const LH: f32 = 54.0;

pub fn ui(app: &mut EditorApp, ui: &mut egui::Ui, _now: f64) {
    // ── Resizer Handle ────────────────────────────────────────
    if !app.timeline_collapsed {
        let (res_rect, res_resp) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), 6.0),
            Sense::click_and_drag(),
        );
        let res_col = if res_resp.hovered() || res_resp.dragged() {
            theme::LIME
        } else {
            theme::BORDER
        };
        ui.painter().rect_filled(res_rect, CornerRadius::ZERO, res_col);
        if res_resp.dragged() {
            app.timeline_height = (app.timeline_height - res_resp.drag_delta().y).clamp(90.0, 520.0);
        }
        if res_resp.double_clicked() {
            app.timeline_height = if app.timeline_height < 210.0 { 300.0 } else { 170.0 };
        }
    }

    // ── Toolbar ───────────────────────────────────────────────
    egui::Frame::new()
        .fill(theme::SURFACE)
        .inner_margin(egui::Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Split").clicked() { app.split_at(); }
                if ui.button("Duplicate").clicked() { app.dup_selected(); }
                if ui.button("Delete").clicked() { app.del_selected(); }

                if !app.prj.sels.is_empty() {
                    egui::Frame::new()
                        .fill(theme::LIME_DIM)
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(egui::Margin::symmetric(8, 2))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(format!("{} selected", app.prj.sels.len()))
                                    .size(10.5)
                                    .strong()
                                    .color(theme::LIME),
                            );
                        });
                }

                if ui.button("📋 Paste SRT").clicked() {
                    app.srt_modal_open = true;
                }
                if ui.button("Text Layer").clicked() {
                    let n = app.prj.select_track(1);
                    app.status_msg = format!("Selected {n} text/caption clips.");
                }
                if ui.button("Media Layer").clicked() {
                    let n = app.prj.select_track(2);
                    app.status_msg = format!("Selected {n} media clips.");
                }
                if ui.button("Select All").clicked() {
                    let n = app.prj.select_all();
                    app.status_msg = format!("Selected all {n} clips.");
                }
                if ui.button("➕ Visual").clicked() {
                    app.push_undo();
                    app.prj.add_visual_track(None);
                }
                if ui.button("➕ Audio").clicked() {
                    app.push_undo();
                    app.prj.add_audio_track(None);
                }
                if !app.prj.sels.is_empty() && ui.small_button("Clear").clicked() {
                    app.prj.select(None);
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let tgl_lbl = if app.timeline_collapsed { "▴ Timeline" } else { "▾ Timeline" };
                    if ui.button(tgl_lbl).clicked() {
                        app.timeline_collapsed = !app.timeline_collapsed;
                    }
                    ui.checkbox(&mut app.snap, "Snap");
                    ui.add(egui::Slider::new(&mut app.prj.pps, 20.0..=220.0).show_value(false).text("Zoom"));
                });
            });
        });

    if app.timeline_collapsed {
        return;
    }

    // ── Scrollable Timeline Canvas ────────────────────────────
    let pps = app.prj.pps as f32;
    let dur = app.prj.duration().max(10.0) + 8.0;
    let total_w = GUT + (dur as f32) * pps;
    let tracks = app.prj.tracks.clone();
    let total_h = RUL + tracks.len() as f32 * LH + 24.0;

    egui::ScrollArea::both()
        .id_salt("tl_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let (rect, resp) = ui.allocate_exact_size(
                Vec2::new(total_w.max(ui.available_width()), total_h.max(ui.available_height())),
                Sense::click_and_drag(),
            );
            let origin = rect.min;
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, CornerRadius::ZERO, theme::DEEP);

            // Ruler background & ticks
            let rul_rect = Rect::from_min_size(origin, Vec2::new(rect.width(), RUL));
            painter.rect_filled(rul_rect, CornerRadius::ZERO, theme::BASE);
            let step = if pps >= 100.0 { 1 } else if pps >= 45.0 { 2 } else { 5 };
            let max_s = dur.ceil() as i32;
            for s in (0..=max_s).step_by(step) {
                let tx = origin.x + GUT + s as f32 * pps;
                painter.line_segment(
                    [Pos2::new(tx, origin.y + RUL - 7.0), Pos2::new(tx, origin.y + RUL)],
                    Stroke::new(1.0_f32, theme::BORDER_HI),
                );
                painter.text(
                    Pos2::new(tx + 3.0, origin.y + 5.0),
                    egui::Align2::LEFT_TOP,
                    format!("{s}s"),
                    egui::FontId::proportional(10.5),
                    theme::MUTED,
                );
            }

            // Track Lanes & Headers
            let mut track_mute_toggle: Option<i32> = None;
            let mut track_select_id: Option<i32> = None;
            for (i, trk) in tracks.iter().enumerate() {
                let y0 = origin.y + RUL + i as f32 * LH;
                let lane_rect = Rect::from_min_size(Pos2::new(origin.x, y0), Vec2::new(rect.width(), LH));
                let lane_bg = if trk.kind == TrackKind::Audio {
                    Color32::from_rgba_unmultiplied(200, 242, 58, if i % 2 == 0 { 6 } else { 10 })
                } else if i % 2 == 0 {
                    theme::DEEP
                } else {
                    Color32::from_rgb(18, 18, 21)
                };
                painter.rect_filled(lane_rect, CornerRadius::ZERO, lane_bg);
                painter.line_segment(
                    [Pos2::new(origin.x, y0 + LH), Pos2::new(origin.x + rect.width(), y0 + LH)],
                    Stroke::new(1.0_f32, theme::BORDER),
                );

                // Gutter header
                let lab_rect = Rect::from_min_size(Pos2::new(origin.x, y0), Vec2::new(GUT - 2.0, LH));
                let trk_clips: Vec<u64> = app.prj.clips.iter().filter(|c| c.track == trk.id).map(|c| c.id).collect();
                let all_sel = !trk_clips.is_empty() && trk_clips.iter().all(|id| app.prj.sels.contains(id));
                painter.rect_filled(
                    lab_rect,
                    CornerRadius::ZERO,
                    if all_sel { theme::LIME_DIM } else { theme::SURFACE },
                );
                let icon = if trk.kind == TrackKind::Audio { "🎵" } else { "🖼" };
                let short_name = if trk.name.len() > 16 {
                    format!("{}…", &trk.name[..15])
                } else {
                    trk.name.clone()
                };
                painter.text(
                    Pos2::new(origin.x + 8.0, y0 + LH * 0.5),
                    egui::Align2::LEFT_CENTER,
                    format!("{icon} {short_name}"),
                    egui::FontId::proportional(10.5),
                    if all_sel { theme::LIME } else { theme::PAPER },
                );

                // Mute button hitbox inside gutter
                let mute_rect = Rect::from_min_size(
                    Pos2::new(origin.x + GUT - 28.0, y0 + LH * 0.5 - 10.0),
                    Vec2::new(22.0, 20.0),
                );
                painter.rect_filled(
                    mute_rect,
                    CornerRadius::same(4),
                    if trk.mute { Color32::from_rgba_unmultiplied(255, 90, 90, 45) } else { Color32::TRANSPARENT },
                );
                painter.text(
                    mute_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    if trk.mute { "🔇" } else { "🔊" },
                    egui::FontId::proportional(11.0),
                    if trk.mute { theme::DANGER } else { theme::MUTED },
                );

                if resp.clicked() {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        if mute_rect.contains(pos) {
                            track_mute_toggle = Some(trk.id);
                        } else if lab_rect.contains(pos) {
                            track_select_id = Some(trk.id);
                        }
                    }
                }
            }
            if let Some(tid) = track_mute_toggle {
                if let Some(trk) = app.prj.tracks.iter_mut().find(|t| t.id == tid) {
                    trk.mute = !trk.mute;
                }
                app.audio.sync_project(&app.prj, &app.assets);
                app.dirty = true;
            }
            if let Some(tid) = track_select_id {
                let n = app.prj.select_track(tid);
                app.status_msg = format!("Selected {n} clips on track.");
            }

            // Draw Clips & Keyframe Diamonds
            let mut clip_rects: Vec<(u64, Rect)> = Vec::new();
            let mut kf_hits: Vec<(u64, String, f64, Rect)> = Vec::new();

            for c in &app.prj.clips {
                let trk_idx = app.prj.track_index(c.track).unwrap_or(0);
                let cx = origin.x + GUT + (c.start as f32) * pps;
                let cw = ((c.dur as f32) * pps).max(14.0);
                let cy = origin.y + RUL + trk_idx as f32 * LH + 4.0;
                let ch = LH - 8.0;
                let crect = Rect::from_min_size(Pos2::new(cx, cy), Vec2::new(cw, ch));
                clip_rects.push((c.id, crect));

                let is_sel = app.prj.sels.contains(&c.id) || app.prj.sel == Some(c.id);
                let fill = match c.kind {
                    ClipKind::Anim => Color32::from_rgb(35, 62, 52),
                    ClipKind::Text => Color32::from_rgb(56, 48, 86),
                    ClipKind::Image => Color32::from_rgb(40, 58, 82),
                    ClipKind::Video => Color32::from_rgb(34, 72, 88),
                    ClipKind::Audio => Color32::from_rgb(48, 66, 26),
                };
                painter.rect_filled(crect, CornerRadius::same(6), fill);
                let border = if is_sel {
                    Stroke::new(2.0_f32, theme::LIME)
                } else {
                    Stroke::new(1.0_f32, theme::BORDER_HI)
                };
                painter.rect_stroke(crect, CornerRadius::same(6), border, egui::StrokeKind::Inside);

                // Audio waveform peaks
                if c.kind == ClipKind::Audio {
                    if let Some(aid) = c.asset_id {
                        if let Some(aud) = app.assets.audios.get(&aid) {
                            let peaks = &aud.peaks;
                            let n = peaks.len().max(1);
                            let src_d = c.src_dur.max(0.01);
                            let i0 = c.trim / src_d * n as f64;
                            let i1 = (c.trim + c.dur) / src_d * n as f64;
                            let w_px = cw.floor() as i32;
                            let mid_y = crect.center().y + 4.0;
                            for px in (0..w_px).step_by(2) {
                                let k = ((i0 + (i1 - i0) * (px as f64 / w_px.max(1) as f64)).floor() as usize).min(n - 1);
                                let v = peaks[k];
                                let hh = (v * 14.0).max(1.0);
                                painter.line_segment(
                                    [Pos2::new(cx + px as f32, mid_y - hh), Pos2::new(cx + px as f32, mid_y + hh)],
                                    Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(200, 242, 58, 170)),
                                );
                            }
                        }
                    }
                }

                // Clip Label
                let clip_painter = painter.with_clip_rect(crect.shrink(3.0));
                clip_painter.text(
                    Pos2::new(cx + 6.0, cy + 5.0),
                    egui::Align2::LEFT_TOP,
                    &c.name,
                    egui::FontId::proportional(10.5),
                    theme::PAPER,
                );

                // Keyframe Diamonds
                for (prop, arr) in &c.kf {
                    let is_fx = prop.starts_with("fx.");
                    let is_pin = prop.starts_with("pin.");
                    let d_col = if is_fx {
                        Color32::from_rgb(56, 189, 248)
                    } else if is_pin {
                        Color32::from_rgb(232, 121, 249)
                    } else {
                        theme::LIME
                    };
                    for k in arr {
                        let kx = cx + (k.t as f32) * pps;
                        let ky = cy + ch - 9.0;
                        let is_active = ((c.start + k.t) - app.ph).abs() < 0.03;
                        let r = 5.0;
                        let pts = vec![
                            Pos2::new(kx, ky - r),
                            Pos2::new(kx + r, ky),
                            Pos2::new(kx, ky + r),
                            Pos2::new(kx - r, ky),
                        ];
                        painter.add(egui::Shape::convex_polygon(
                            pts,
                            d_col,
                            Stroke::new(if is_active { 1.5 } else { 1.0_f32 }, if is_active { Color32::WHITE } else { theme::INK }),
                        ));
                        let krect = Rect::from_center_size(Pos2::new(kx, ky), Vec2::splat(12.0));
                        kf_hits.push((c.id, prop.clone(), k.t, krect));
                    }
                }
            }

            // Marquee overlay
            if let Some(TimelineDrag::Marquee { start_pos, cur_pos, .. }) = app.tl_drag {
                let mrect = Rect::from_two_pos(start_pos, cur_pos);
                painter.rect_filled(mrect, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(200, 242, 58, 30));
                painter.rect_stroke(mrect, CornerRadius::ZERO, Stroke::new(1.0_f32, theme::LIME), egui::StrokeKind::Inside);
            }

            // Playhead vertical line
            let ph_x = origin.x + GUT + (app.ph as f32) * pps;
            painter.line_segment(
                [Pos2::new(ph_x, origin.y), Pos2::new(ph_x, origin.y + rect.height())],
                Stroke::new(2.0_f32, theme::LIME),
            );
            painter.circle_filled(Pos2::new(ph_x, origin.y + 8.0), 5.0, theme::LIME);

            // ── Pointer Interactions ─────────────────────────────────
            let snap_enabled = app.snap;
            let prj_pps = app.prj.pps;
            let ph_val = app.ph;
            let clip_bounds: Vec<(u64, f64, f64)> = app
                .prj
                .clips
                .iter()
                .map(|c| (c.id, c.start, c.start + c.dur))
                .collect();
            let snap_t = |raw: f64, ignore_ids: &[u64]| -> f64 {
                if !snap_enabled {
                    return raw;
                }
                let mut best = raw;
                let mut bd = 8.0 / prj_pps;
                let mut pts = vec![0.0, ph_val];
                for &(id, start, end) in &clip_bounds {
                    if !ignore_ids.contains(&id) {
                        pts.push(start);
                        pts.push(end);
                    }
                }
                for p in pts {
                    if (p - raw).abs() < bd {
                        bd = (p - raw).abs();
                        best = p;
                    }
                }
                best
            };

            let x_to_t = |px: f32| -> f64 { ((px - origin.x - GUT) / pps).max(0.0) as f64 };
            let modifiers = ui.ctx().input(|i| i.modifiers);

            // Double-click -> Keyframe diamond editor OR quick add keyframe
            if resp.double_clicked() {
                if let Some(pos) = resp.interact_pointer_pos() {
                    if let Some((cid, prop, kt, _)) = kf_hits.iter().rev().find(|h| h.3.contains(pos)) {
                        app.prj.select(Some(*cid));
                        if let Some(c) = app.prj.by_id(*cid) {
                            let start_c = c.start;
                            app.seek(start_c + *kt);
                            app.kf_popover = Some(KfPopoverState {
                                clip_id: *cid,
                                prop: prop.clone(),
                                key_t: *kt,
                                is_new: false,
                                new_val: 0.0,
                                screen_pos: pos,
                            });
                        }
                    } else if let Some((cid, _)) = clip_rects.iter().rev().find(|r| r.1.contains(pos)) {
                        app.prj.select(Some(*cid));
                        if let Some(c) = app.prj.by_id(*cid) {
                            if c.is_visual() {
                                let click_t = (x_to_t(pos.x) - c.start).clamp(0.0, c.dur);
                                let start_c = c.start;
                                let def_v = eval_prop(c, TF_PROPS[0].key, click_t) * TF_PROPS[0].scale;
                                app.seek(start_c + click_t);
                                app.kf_popover = Some(KfPopoverState {
                                    clip_id: *cid,
                                    prop: TF_PROPS[0].key.into(),
                                    key_t: click_t,
                                    is_new: true,
                                    new_val: def_v,
                                    screen_pos: pos,
                                });
                            }
                        }
                    }
                }
            }

            // Right-click on keyframe diamond -> quick delete
            if resp.secondary_clicked() {
                if let Some(pos) = resp.interact_pointer_pos() {
                    if let Some((cid, prop, kt, _)) = kf_hits.iter().rev().find(|h| h.3.contains(pos)) {
                        app.push_undo();
                        if let Some(c) = app.prj.by_id_mut(*cid) {
                            remove_keyframe(c, prop, *kt);
                        }
                        app.dirty = true;
                        app.status_msg = "Removed keyframe.".into();
                    }
                }
            }

            // Pointer down / drag start
            if resp.drag_started() || resp.clicked() {
                if let Some(pos) = resp.interact_pointer_pos() {
                    if pos.y <= origin.y + RUL && pos.x >= origin.x + GUT {
                        app.tl_drag = Some(TimelineDrag::Seek);
                        app.seek(x_to_t(pos.x));
                    } else if let Some((cid, prop, kt, _)) = kf_hits.iter().rev().find(|h| h.3.contains(pos)) {
                        app.prj.select(Some(*cid));
                        if modifiers.alt {
                            app.push_undo();
                            if let Some(c) = app.prj.by_id_mut(*cid) {
                                remove_keyframe(c, prop, *kt);
                            }
                            app.dirty = true;
                        } else {
                            app.push_undo();
                            app.tl_drag = Some(TimelineDrag::MoveKeyframe {
                                clip_id: *cid,
                                prop: prop.clone(),
                                orig_t: *kt,
                                start_pointer_x: pos.x,
                            });
                        }
                    } else if let Some((cid, crect)) = clip_rects.iter().rev().find(|r| r.1.contains(pos)) {
                        if modifiers.shift {
                            app.prj.select_range(*cid);
                        } else if modifiers.command || modifiers.ctrl {
                            app.prj.select_toggle(*cid);
                        } else if !app.prj.sels.contains(cid) {
                            app.prj.select(Some(*cid));
                        }

                        if resp.drag_started() {
                            app.push_undo();
                            let c = app.prj.by_id(*cid).unwrap().clone();
                            if (pos.x - crect.left()).abs() <= 7.0 {
                                app.tl_drag = Some(TimelineDrag::TrimLeft {
                                    id: *cid,
                                    orig_start: c.start,
                                    orig_dur: c.dur,
                                    orig_trim: c.trim,
                                    start_pointer_x: pos.x,
                                });
                            } else if (pos.x - crect.right()).abs() <= 7.0 {
                                app.tl_drag = Some(TimelineDrag::TrimRight {
                                    id: *cid,
                                    orig_start: c.start,
                                    orig_dur: c.dur,
                                    orig_trim: c.trim,
                                    start_pointer_x: pos.x,
                                });
                            } else if app.prj.sels.len() > 1 && app.prj.sels.contains(cid) {
                                let items = app
                                    .prj
                                    .sels
                                    .iter()
                                    .filter_map(|&id| app.prj.by_id(id).map(|cl| (cl.id, cl.start, cl.track)))
                                    .collect();
                                app.tl_drag = Some(TimelineDrag::MoveGroup {
                                    items,
                                    start_pointer_x: pos.x,
                                });
                            } else {
                                app.tl_drag = Some(TimelineDrag::MoveClip {
                                    id: *cid,
                                    orig_start: c.start,
                                    orig_track: c.track,
                                    start_pointer_x: pos.x,
                                });
                            }
                        }
                    } else if pos.x > origin.x + GUT && pos.y > origin.y + RUL {
                        if resp.clicked() && !modifiers.shift && !modifiers.command && !modifiers.ctrl {
                            app.prj.select(None);
                        }
                        if resp.drag_started() {
                            let init = if modifiers.shift || modifiers.command || modifiers.ctrl {
                                app.prj.sels.clone()
                            } else {
                                Vec::new()
                            };
                            app.tl_drag = Some(TimelineDrag::Marquee {
                                start_pos: pos,
                                cur_pos: pos,
                                init_sels: init,
                            });
                        }
                    }
                }
            }

            if resp.dragged() {
                if let (Some(drag), Some(pos)) = (app.tl_drag.clone(), resp.interact_pointer_pos()) {
                    match drag {
                        TimelineDrag::Seek => {
                            app.seek(x_to_t(pos.x));
                        }
                        TimelineDrag::MoveKeyframe {
                            clip_id,
                            prop,
                            orig_t,
                            start_pointer_x,
                        } => {
                            let dt = ((pos.x - start_pointer_x) / pps) as f64;
                            let mut seek_t = None;
                            if let Some(c) = app.prj.by_id_mut(clip_id) {
                                let c_start = c.start;
                                let c_dur = c.dur;
                                if let Some(arr) = c.kf.get_mut(&prop) {
                                    if let Some(k) = arr.iter_mut().find(|k| (k.t - orig_t).abs() < 0.025) {
                                        k.t = (orig_t + dt).clamp(0.0, c_dur);
                                        seek_t = Some(c_start + k.t);
                                    }
                                    arr.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
                                }
                            }
                            if let Some(TimelineDrag::MoveKeyframe { orig_t: ref mut ot, start_pointer_x: ref mut spx, .. }) = app.tl_drag {
                                *ot = (*ot + dt).clamp(0.0, app.prj.by_id(clip_id).map(|c| c.dur).unwrap_or(10.0));
                                *spx = pos.x;
                            }
                            if let Some(st) = seek_t {
                                app.seek(st);
                            }
                            app.dirty = true;
                        }
                        TimelineDrag::MoveGroup { items, start_pointer_x } => {
                            let dt = ((pos.x - start_pointer_x) / pps) as f64;
                            for (id, os, _) in items {
                                if let Some(c) = app.prj.by_id_mut(id) {
                                    c.start = (os + dt).max(0.0);
                                }
                            }
                            app.dirty = true;
                        }
                        TimelineDrag::MoveClip {
                            id,
                            orig_start,
                            orig_track: _,
                            start_pointer_x,
                        } => {
                            let dt = ((pos.x - start_pointer_x) / pps) as f64;
                            let new_start = snap_t((orig_start + dt).max(0.0), &[id]);
                            let row = (((pos.y - origin.y - RUL) / LH).floor() as isize)
                                .clamp(0, (tracks.len() as isize - 1).max(0)) as usize;
                            let target_trk = tracks.get(row).cloned();
                            if let Some(c) = app.prj.by_id_mut(id) {
                                c.start = new_start;
                                if let Some(tt) = target_trk {
                                    if c.is_visual() == (tt.kind == TrackKind::Visual) {
                                        c.track = tt.id;
                                    }
                                }
                            }
                            app.dirty = true;
                        }
                        TimelineDrag::TrimLeft {
                            id,
                            orig_start,
                            orig_dur,
                            orig_trim,
                            start_pointer_x,
                        } => {
                            let dt = ((pos.x - start_pointer_x) / pps) as f64;
                            let ns = snap_t((orig_start + dt).max(0.0), &[id]);
                            let mut dl = ns - orig_start;
                            if let Some(c) = app.prj.by_id_mut(id) {
                                let src_ok = c.kind == ClipKind::Video || c.kind == ClipKind::Audio;
                                if src_ok && orig_trim + dl < 0.0 {
                                    dl = -orig_trim;
                                }
                                if orig_dur - dl < 0.2 {
                                    dl = orig_dur - 0.2;
                                }
                                c.start = orig_start + dl;
                                c.dur = orig_dur - dl;
                                c.trim = orig_trim + dl;
                            }
                            app.dirty = true;
                        }
                        TimelineDrag::TrimRight {
                            id,
                            orig_start,
                            orig_dur,
                            orig_trim,
                            start_pointer_x,
                        } => {
                            let dt = ((pos.x - start_pointer_x) / pps) as f64;
                            let mut nd = (snap_t(orig_start + orig_dur + dt, &[id]) - orig_start).max(0.2);
                            if let Some(c) = app.prj.by_id_mut(id) {
                                if c.kind == ClipKind::Video || c.kind == ClipKind::Audio {
                                    nd = nd.min((c.src_dur - orig_trim).max(0.2));
                                }
                                c.dur = nd;
                            }
                            app.dirty = true;
                        }
                        TimelineDrag::Marquee { start_pos, init_sels, .. } => {
                            let mrect = Rect::from_two_pos(start_pos, pos);
                            let mut sels = init_sels;
                            for (cid, crect) in &clip_rects {
                                if mrect.intersects(*crect) && !sels.contains(cid) {
                                    sels.push(*cid);
                                }
                            }
                            app.prj.sel = sels.first().copied();
                            app.prj.sels = sels;
                            app.tl_drag = Some(TimelineDrag::Marquee {
                                start_pos,
                                cur_pos: pos,
                                init_sels: app.tl_drag.as_ref().and_then(|d| {
                                    if let TimelineDrag::Marquee { init_sels, .. } = d {
                                        Some(init_sels.clone())
                                    } else {
                                        None
                                    }
                                }).unwrap_or_default(),
                            });
                        }
                    }
                }
            }

            if resp.drag_stopped() {
                if let Some(TimelineDrag::MoveClip { id, orig_start, orig_track, .. }) = app.tl_drag.take() {
                    if let Some(c) = app.prj.by_id(id).cloned() {
                        if app.prj.overlaps(c.id, c.track, c.start, c.dur) {
                            if let Some(cm) = app.prj.by_id_mut(id) {
                                cm.start = orig_start;
                                cm.track = orig_track;
                            }
                            app.status_msg = "Clips cannot overlap on the same layer.".into();
                        }
                    }
                    app.audio.sync_project(&app.prj, &app.assets);
                } else {
                    app.tl_drag = None;
                    app.audio.sync_project(&app.prj, &app.assets);
                }
                app.dirty = true;
            }

            // Drag & Drop external files onto exact timeline track + time
            if resp.hovered() {
                let dropped: Vec<_> = ui.ctx().input(|i| {
                    i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect()
                });
                if !dropped.is_empty() {
                    if let Some(srt_p) = dropped.iter().find(|p| p.extension().and_then(|e| e.to_str()).map(|s| s.eq_ignore_ascii_case("srt")).unwrap_or(false)) {
                        if let Ok(txt) = std::fs::read_to_string(srt_p) {
                            if is_srt_format(&txt) {
                                let cues = parse_srt(&txt);
                                app.push_undo();
                                let (cnt, sc) = apply_chunks_to_timeline(&mut app.prj, &cues, true, true, true, 11.0);
                                if !sc.is_empty() {
                                    app.sb.script = sc;
                                }
                                app.dirty = true;
                                app.status_msg = format!("Loaded {cnt} captions from {}!", srt_p.file_name().unwrap_or_default().to_string_lossy());
                            }
                        }
                    } else {
                        let ptr = ui.ctx().pointer_hover_pos().unwrap_or(origin);
                        let t_drop = snap_t(x_to_t(ptr.x), &[]);
                        let row = (((ptr.y - origin.y - RUL) / LH).floor() as isize)
                            .clamp(0, (tracks.len() as isize - 1).max(0)) as usize;
                        let trk_id = tracks.get(row).map(|t| t.id);
                        app.add_files(&dropped, Some(t_drop), trk_id);
                        app.seek(t_drop);
                    }
                }
                if ui.ctx().input(|i| !i.raw.hovered_files.is_empty()) {
                    if let Some(ptr) = ui.ctx().pointer_hover_pos() {
                        let t_drop = snap_t(x_to_t(ptr.x), &[]);
                        let lx = origin.x + GUT + (t_drop as f32) * pps;
                        painter.line_segment(
                            [Pos2::new(lx, origin.y + RUL), Pos2::new(lx, origin.y + rect.height())],
                            Stroke::new(2.0_f32, theme::LIME),
                        );
                    }
                }
            }
        });
}
