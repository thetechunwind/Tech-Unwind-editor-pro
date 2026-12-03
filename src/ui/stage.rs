use eframe::egui::{self, CornerRadius, Pos2, Rect, Sense, Stroke, Vec2};

use crate::model::{add_keyframe, eval_prop, FitMode, PuppetMode, PuppetPin};
use crate::render::puppet::{add_body_rig, eval_pins, puppet_img_rect};
use crate::ui::{theme, EditorApp, PinDrag};

pub fn ui(app: &mut EditorApp, ui: &mut egui::Ui, now: f64) {
    // ── Stage Header Bar ──────────────────────────────────────
    ui.horizontal(|ui| {
        let desc = match (app.prj.w, app.prj.h) {
            (1920, 1080) => "16:9 Landscape • 1920 × 1080".to_string(),
            (1080, 1920) => "9:16 Portrait (TikTok/Reels) • 1080 × 1920".to_string(),
            (1080, 1350) => "4:5 Portrait (IG) • 1080 × 1350".to_string(),
            (1080, 1080) => "1:1 Square • 1080 × 1080".to_string(),
            (w, h) if w < h => format!("Portrait • {w} × {h}"),
            (w, h) => format!("Landscape • {w} × {h}"),
        };
        egui::Frame::new()
            .fill(theme::LIME_DIM)
            .stroke(Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(200, 242, 58, 80)))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(egui::Margin::symmetric(10, 3))
            .show(ui, |ui| {
                ui.label(egui::RichText::new(desc).size(10.5).strong().color(theme::LIME));
            });

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let focus_lbl = if app.focus_mode { "Exit Focus" } else { "⛶ Focus" };
            if ui.selectable_label(app.focus_mode, focus_lbl).clicked() {
                app.focus_mode = !app.focus_mode;
            }
            let deck_lbl = if app.portrait_workspace {
                "Standard View"
            } else {
                "📱 Portrait Deck"
            };
            if ui.selectable_label(app.portrait_workspace, deck_lbl).clicked() {
                app.portrait_workspace = !app.portrait_workspace;
            }
            egui::ComboBox::from_id_salt("prevzoom")
                .selected_text(match app.preview_zoom.as_str() {
                    "0.5" => "50%",
                    "0.75" => "75%",
                    "1.0" => "100%",
                    "1.25" => "125%",
                    _ => "Fit",
                })
                .width(72.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut app.preview_zoom, "fit".into(), "Fit");
                    ui.selectable_value(&mut app.preview_zoom, "0.5".into(), "50%");
                    ui.selectable_value(&mut app.preview_zoom, "0.75".into(), "75%");
                    ui.selectable_value(&mut app.preview_zoom, "1.0".into(), "100%");
                    ui.selectable_value(&mut app.preview_zoom, "1.25".into(), "125%");
                });
        });
    });

    // ── Puppet Pin Toolbar (if puppet clip selected) ──────────
    let is_puppet_sel = app
        .prj
        .sel
        .and_then(|id| app.prj.by_id(id))
        .and_then(|c| c.anim.as_ref().map(|a| a.tpl == "puppet"))
        .unwrap_or(false);

    if is_puppet_sel {
        if let Some(sel_id) = app.prj.sel {
            ui.add_space(4.0);
            egui::Frame::new()
                .fill(theme::SURFACE)
                .stroke(Stroke::new(1.0_f32, theme::BORDER_HI))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::symmetric(8, 4))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new("🎭 Puppet Pin:").strong().color(theme::LIME).size(11.5));
                        let (mode_now, show_mesh) = app
                            .prj
                            .by_id(sel_id)
                            .and_then(|c| c.anim.as_ref())
                            .map(|a| (a.puppet_mode, a.show_mesh))
                            .unwrap_or((PuppetMode::Place, true));

                        if ui.selectable_label(mode_now == PuppetMode::Place, "📌 Place Pins").clicked() {
                            if let Some(c) = app.prj.by_id_mut(sel_id) {
                                if let Some(ref mut a) = c.anim {
                                    a.puppet_mode = PuppetMode::Place;
                                }
                            }
                            app.dirty = true;
                        }
                        if ui.selectable_label(mode_now == PuppetMode::Animate, "🎭 Animate Pins").clicked() {
                            if let Some(c) = app.prj.by_id_mut(sel_id) {
                                if let Some(ref mut a) = c.anim {
                                    a.puppet_mode = PuppetMode::Animate;
                                }
                            }
                            app.dirty = true;
                        }
                        if ui.selectable_label(show_mesh, "🕸 Mesh").clicked() {
                            if let Some(c) = app.prj.by_id_mut(sel_id) {
                                if let Some(ref mut a) = c.anim {
                                    a.show_mesh = !a.show_mesh;
                                }
                            }
                            app.dirty = true;
                        }
                        if ui.button("👤 Body Rig").clicked() {
                            app.push_undo();
                            if let Some(c) = app.prj.by_id_mut(sel_id) {
                                if let Some(ref mut a) = c.anim {
                                    add_body_rig(a);
                                }
                            }
                            app.dirty = true;
                            app.status_msg = "Added anatomical body pins! Drag any pin to animate.".into();
                        }
                        if ui.button("↺ Reset Pose").clicked() {
                            app.push_undo();
                            let ph = app.ph;
                            if let Some(c) = app.prj.by_id_mut(sel_id) {
                                let lt = (ph - c.start).clamp(0.0, c.dur);
                                let pins_copy = c
                                    .anim
                                    .as_ref()
                                    .map(|a| a.pins.clone())
                                    .unwrap_or_default();
                                for p in &pins_copy {
                                    let kx = format!("pin.{}.x", p.id);
                                    let ky = format!("pin.{}.y", p.id);
                                    let kr = format!("pin.{}.r", p.id);
                                    if c.kf.get(&kx).map(|v| !v.is_empty()).unwrap_or(false) {
                                        add_keyframe(c, &kx, lt, p.rx, None);
                                    }
                                    if c.kf.get(&ky).map(|v| !v.is_empty()).unwrap_or(false) {
                                        add_keyframe(c, &ky, lt, p.ry, None);
                                    }
                                    if c.kf.get(&kr).map(|v| !v.is_empty()).unwrap_or(false) {
                                        add_keyframe(c, &kr, lt, 0.0, None);
                                    }
                                }
                                if let Some(ref mut a) = c.anim {
                                    for p in &mut a.pins {
                                        p.x = p.rx;
                                        p.y = p.ry;
                                        p.rot = 0.0;
                                    }
                                }
                            }
                            app.dirty = true;
                            app.status_msg = "Reset pose to rest position.".into();
                        }
                    });
                });
        }
    }

    // ── Canvas Preview Viewport ───────────────────────────────
    let transport_reserve = 44.0;
    let avail = Vec2::new(
        ui.available_width().max(60.0),
        (ui.available_height() - transport_reserve).max(80.0),
    );
    let (stage_rect, stage_resp) = ui.allocate_exact_size(avail, Sense::hover());

    // Background checkerboard/stage box
    ui.painter().rect_filled(stage_rect, CornerRadius::same(8), theme::INK);

    if let Some(ref tex) = app.preview_tex {
        let tex_sz = tex.size_vec2();
        let aspect = app.prj.w as f32 / app.prj.h.max(1) as f32;
        let disp_sz = if app.preview_zoom == "fit" {
            let max_w = (stage_rect.width() - 16.0).max(20.0);
            let max_h = (stage_rect.height() - 16.0).max(20.0);
            if max_w / max_h > aspect {
                Vec2::new(max_h * aspect, max_h)
            } else {
                Vec2::new(max_w, max_w / aspect)
            }
        } else {
            let z: f32 = app.preview_zoom.parse().unwrap_or(1.0);
            tex_sz * z
        };
        let cv_rect = Rect::from_center_size(stage_rect.center(), disp_sz);
        ui.painter().image(
            tex.id(),
            cv_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            egui::Color32::WHITE,
        );
        ui.painter().rect_stroke(
            cv_rect,
            CornerRadius::ZERO,
            Stroke::new(1.0_f32, theme::BORDER_HI),
            egui::StrokeKind::Outside,
        );

        // Puppet Pin canvas interaction
        if is_puppet_sel {
            let cv_resp = ui.interact(cv_rect, ui.id().with("puppet_cv"), Sense::click_and_drag());
            handle_puppet_pointer(app, &cv_resp, cv_rect, tex_sz);
        }
    }

    // Handle drag-and-drop files onto stage
    if stage_resp.hovered() {
        let dropped: Vec<_> = ui.ctx().input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if !dropped.is_empty() {
            app.add_files(&dropped, Some(app.ph), Some(2));
        }
        let hovering_files = ui.ctx().input(|i| !i.raw.hovered_files.is_empty());
        if hovering_files {
            ui.painter().rect_stroke(
                stage_rect.shrink(4.0),
                CornerRadius::same(8),
                Stroke::new(2.0_f32, theme::LIME),
                egui::StrokeKind::Inside,
            );
        }
    }

    // ── Transport Controls ────────────────────────────────────
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let play_txt = if app.playing { "Pause" } else { "Play" };
        if ui.button(play_txt).clicked() {
            app.set_play(!app.playing, now);
        }
        if ui.button("⏮").on_hover_text("Go to start").clicked() {
            app.seek(0.0);
        }
        if ui.button("◀").on_hover_text("Step 1 frame back").clicked() {
            app.seek(app.ph - 1.0 / app.prj.fps as f64);
        }
        if ui.button("▶").on_hover_text("Step 1 frame forward").clicked() {
            app.seek(app.ph + 1.0 / app.prj.fps as f64);
        }
        ui.label(
            egui::RichText::new(format!("{:.2} / {:.2}", app.ph, app.prj.duration()))
                .monospace()
                .size(12.0)
                .color(theme::PAPER),
        );
        ui.add_space(8.0);
        ui.label(egui::RichText::new(&app.status_msg).size(11.5).color(theme::MUTED));
    });
}

fn handle_puppet_pointer(app: &mut EditorApp, resp: &egui::Response, cv_rect: Rect, tex_sz: Vec2) {
    let Some(sel_id) = app.prj.sel else { return };
    let Some(c_snap) = app.prj.by_id(sel_id).cloned() else { return };
    let Some(ref p_obj) = c_snap.anim else { return };
    if p_obj.tpl != "puppet" || app.ph < c_snap.start - 1e-6 || app.ph >= c_snap.start + c_snap.dur {
        return;
    }

    let lt = app.ph - c_snap.start;
    let img_opt = p_obj.asset_id.and_then(|id| app.assets.images.get(&id));
    let w = tex_sz.x;
    let h = tex_sz.y;
    let rect = puppet_img_rect(img_opt, w, h, p_obj.fit.unwrap_or(FitMode::Contain));

    let to_img_coords = |pos: Pos2| -> (f32, f32, f64, f64) {
        let cx = (pos.x - cv_rect.left()) * (w / cv_rect.width().max(1.0));
        let cy = (pos.y - cv_rect.top()) * (h / cv_rect.height().max(1.0));
        let tf_x = eval_prop(&c_snap, "x", lt) as f32;
        let tf_y = eval_prop(&c_snap, "y", lt) as f32;
        let tf_s = (eval_prop(&c_snap, "s", lt) as f32).max(0.01);
        let tf_r = eval_prop(&c_snap, "r", lt) as f32;
        let px = cx - (w * 0.5 + tf_x / 100.0 * w);
        let py = cy - (h * 0.5 + tf_y / 100.0 * h);
        let ang = (-tf_r).to_radians();
        let ux = (px * ang.cos() - py * ang.sin()) / tf_s + w * 0.5;
        let uy = (px * ang.sin() + py * ang.cos()) / tf_s + h * 0.5;
        let nx = ((ux - rect.dx) / rect.dw.max(1.0)) as f64;
        let ny = ((uy - rect.dy) / rect.dh.max(1.0)) as f64;
        (ux, uy, nx, ny)
    };

    if resp.drag_started() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let (ux, uy, nx, ny) = to_img_coords(pos);
            let evald = eval_pins(Some(&c_snap), p_obj, lt);
            let is_place = p_obj.puppet_mode == PuppetMode::Place;

            // Check rotation handle on selected pin
            if !is_place {
                if let Some(sp_id) = p_obj.sel_pin {
                    if let Some(sp) = evald.iter().find(|q| q.id == sp_id) {
                        let spx = rect.dx + sp.x as f32 * rect.dw;
                        let spy = rect.dy + sp.y as f32 * rect.dh;
                        let r_rad = (sp.rot as f32 - 90.0).to_radians();
                        let hx = spx + r_rad.cos() * 26.0;
                        let hy = spy + r_rad.sin() * 26.0;
                        if (ux - hx).hypot(uy - hy) <= 14.0 {
                            app.pin_drag = Some(PinDrag::Rot {
                                clip_id: sel_id,
                                pin_id: sp.id,
                            });
                            return;
                        }
                    }
                }
            }

            // Check existing pins
            for p in evald.iter().rev() {
                let ppx = rect.dx + (if is_place { p.rx } else { p.x }) as f32 * rect.dw;
                let ppy = rect.dy + (if is_place { p.ry } else { p.y }) as f32 * rect.dh;
                if (ux - ppx).hypot(uy - ppy) <= 16.0 {
                    if let Some(c) = app.prj.by_id_mut(sel_id) {
                        if let Some(ref mut a) = c.anim {
                            a.sel_pin = Some(p.id);
                        }
                    }
                    app.pin_drag = Some(if is_place {
                        PinDrag::Rest { clip_id: sel_id, pin_id: p.id }
                    } else {
                        PinDrag::Move { clip_id: sel_id, pin_id: p.id }
                    });
                    app.dirty = true;
                    return;
                }
            }

            // Place new pin
            if is_place {
                app.push_undo();
                let nxc = nx.clamp(-0.05, 1.05);
                let nyc = ny.clamp(-0.05, 1.05);
                if let Some(c) = app.prj.by_id_mut(sel_id) {
                    if let Some(ref mut a) = c.anim {
                        let new_id = a.pin_nid.max(1);
                        a.pin_nid = new_id + 1;
                        a.pins.push(PuppetPin {
                            id: new_id,
                            name: format!("Pin {new_id}"),
                            rx: nxc,
                            ry: nyc,
                            x: nxc,
                            y: nyc,
                            rot: 0.0,
                            pinned: false,
                        });
                        a.sel_pin = Some(new_id);
                        app.pin_drag = Some(PinDrag::Rest {
                            clip_id: sel_id,
                            pin_id: new_id,
                        });
                        app.status_msg = format!(
                            "Placed Pin {new_id}. Switch to 'Animate Pins' mode to bend & keyframe."
                        );
                    }
                }
                app.dirty = true;
            }
        }
    }

    if resp.dragged() {
        if let (Some(drag), Some(pos)) = (app.pin_drag.clone(), resp.interact_pointer_pos()) {
            let (ux, uy, nx, ny) = to_img_coords(pos);
            let lt_clamped = (app.ph - c_snap.start).clamp(0.0, c_snap.dur);
            if let Some(c) = app.prj.by_id_mut(sel_id) {
                match drag {
                    PinDrag::Rest { pin_id, .. } => {
                        let nxc = nx.clamp(-0.05, 1.05);
                        let nyc = ny.clamp(-0.05, 1.05);
                        let kx = format!("pin.{pin_id}.x");
                        let ky = format!("pin.{pin_id}.y");
                        let has_kx = c.kf.get(&kx).map(|v| !v.is_empty()).unwrap_or(false);
                        let has_ky = c.kf.get(&ky).map(|v| !v.is_empty()).unwrap_or(false);
                        if let Some(ref mut a) = c.anim {
                            if let Some(p) = a.pins.iter_mut().find(|q| q.id == pin_id) {
                                p.rx = nxc;
                                p.ry = nyc;
                                if !has_kx { p.x = nxc; }
                                if !has_ky { p.y = nyc; }
                            }
                        }
                    }
                    PinDrag::Move { pin_id, .. } => {
                        let mx = nx.clamp(-0.3, 1.3);
                        let my = ny.clamp(-0.3, 1.3);
                        let kx = format!("pin.{pin_id}.x");
                        let ky = format!("pin.{pin_id}.y");
                        let (auto_k, rx, ry) = c
                            .anim
                            .as_ref()
                            .and_then(|a| {
                                a.pins.iter().find(|q| q.id == pin_id).map(|p| (a.auto_key, p.rx, p.ry))
                            })
                            .unwrap_or((true, mx, my));
                        if let Some(ref mut a) = c.anim {
                            if let Some(p) = a.pins.iter_mut().find(|q| q.id == pin_id) {
                                p.x = mx;
                                p.y = my;
                            }
                        }
                        if auto_k || c.kf.contains_key(&kx) {
                            if !c.kf.contains_key(&kx) && lt_clamped > 0.03 {
                                add_keyframe(c, &kx, 0.0, rx, None);
                            }
                            if !c.kf.contains_key(&ky) && lt_clamped > 0.03 {
                                add_keyframe(c, &ky, 0.0, ry, None);
                            }
                            add_keyframe(c, &kx, lt_clamped, mx, None);
                            add_keyframe(c, &ky, lt_clamped, my, None);
                        }
                    }
                    PinDrag::Rot { pin_id, .. } => {
                        let kx = format!("pin.{pin_id}.x");
                        let ky = format!("pin.{pin_id}.y");
                        let kr = format!("pin.{pin_id}.r");
                        let cur_x = rect.dx + eval_prop(c, &kx, lt_clamped) as f32 * rect.dw;
                        let cur_y = rect.dy + eval_prop(c, &ky, lt_clamped) as f32 * rect.dh;
                        let mut deg = (uy - cur_y).atan2(ux - cur_x).to_degrees() as f64 + 90.0;
                        while deg > 180.0 { deg -= 360.0; }
                        while deg < -180.0 { deg += 360.0; }
                        let auto_k = c.anim.as_ref().map(|a| a.auto_key).unwrap_or(true);
                        if let Some(ref mut a) = c.anim {
                            if let Some(p) = a.pins.iter_mut().find(|q| q.id == pin_id) {
                                p.rot = deg;
                            }
                        }
                        if auto_k || c.kf.contains_key(&kr) {
                            if !c.kf.contains_key(&kr) && lt_clamped > 0.03 {
                                add_keyframe(c, &kr, 0.0, 0.0, None);
                            }
                            add_keyframe(c, &kr, lt_clamped, deg, None);
                        }
                    }
                }
            }
            app.dirty = true;
        }
    }

    if resp.drag_stopped() {
        app.pin_drag = None;
    }
}
