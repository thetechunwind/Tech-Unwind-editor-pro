use eframe::egui::{self, Color32, CornerRadius};

use crate::media::load_image_file;
use crate::model::{
    add_keyframe, eval_prop, remove_keyframe, set_prop_static, BlurToClearConfig, Clip,
    ClipKind, Easing, FitMode, PuppetMode, TextAlign, TextInAnim, TextOutAnim, TextStyle,
    TrackKind, CITIES, FX_PROPS, PALETTE, SKIN_TONES, TF_PROPS,
};
use crate::render::puppet::{add_body_rig, apply_wave_preset};
use crate::templates::{find_spec, new_template_params};
use crate::ui::{color_chip_picker, theme, EditorApp};

fn section_heading(ui: &mut egui::Ui, title: &str) {
    ui.add_space(6.0);
    ui.label(egui::RichText::new(title.to_uppercase()).size(10.0).strong().color(theme::SUBTLE));
    ui.separator();
}

pub fn ui(app: &mut EditorApp, ui: &mut egui::Ui) {
    egui::ScrollArea::vertical().show(ui, |ui| {
        if app.prj.sels.len() > 1 {
            render_multi_props(app, ui);
            return;
        }
        let Some(sel_id) = app.prj.sel.or_else(|| app.prj.sels.first().copied()) else {
            ui.label(egui::RichText::new("PROPERTIES").size(10.0).strong().color(theme::SUBTLE));
            ui.separator();
            ui.label(
                egui::RichText::new(
                    "Select a clip on the timeline or click a layer label to edit text, fonts, colours and timing. Add an animation, text, photo, video or music from the left.",
                )
                .size(11.5)
                .color(theme::MUTED),
            );
            return;
        };

        let Some(mut clip) = app.prj.by_id(sel_id).cloned() else { return };
        let mut changed = false;
        let mut convert_to: Option<&'static str> = None;
        let mut seek_target: Option<f64> = None;

        // ── 1. Clip Metadata ────────────────────────────────────
        section_heading(ui, "Clip");
        ui.label("Name");
        if ui.text_edit_singleline(&mut clip.name).changed() {
            changed = true;
        }

        let valid_tracks: Vec<(i32, String)> = app
            .prj
            .tracks
            .iter()
            .filter(|t| (clip.kind == ClipKind::Audio) == (t.kind == TrackKind::Audio))
            .map(|t| (t.id, t.name.clone()))
            .collect();
        let cur_trk_name = valid_tracks
            .iter()
            .find(|(id, _)| *id == clip.track)
            .map(|(_, n)| n.as_str())
            .unwrap_or("Track");
        ui.label("Track / Layer");
        egui::ComboBox::from_id_salt("clip_track")
            .selected_text(cur_trk_name)
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for (tid, tname) in &valid_tracks {
                    if ui.selectable_label(clip.track == *tid, tname).clicked() {
                        clip.track = *tid;
                        changed = true;
                    }
                }
            });

        ui.columns(2, |cols| {
            cols[0].label("Start (s)");
            if cols[0]
                .add(egui::DragValue::new(&mut clip.start).range(0.0..=3600.0).speed(0.05))
                .changed()
            {
                changed = true;
            }
            cols[1].label("Length (s)");
            let max_d = if clip.kind == ClipKind::Video || clip.kind == ClipKind::Audio {
                (clip.src_dur - clip.trim).max(0.2)
            } else {
                3600.0
            };
            if cols[1]
                .add(egui::DragValue::new(&mut clip.dur).range(0.2..=max_d).speed(0.05))
                .changed()
            {
                changed = true;
            }
        });

        // ── 2. Template Animation Controls ──────────────────────
        if clip.kind == ClipKind::Anim {
            if let Some(ref mut p) = clip.anim {
                let spec = find_spec(&p.tpl);
                section_heading(ui, spec.name);

                if spec.has("tag") {
                    ui.label("Tag");
                    if ui.text_edit_singleline(&mut p.tag).changed() {
                        changed = true;
                    }
                }
                if spec.has("num") {
                    ui.label("Number");
                    if ui.text_edit_singleline(&mut p.num).changed() {
                        changed = true;
                    }
                }
                if spec.has("head") {
                    ui.label("Headline");
                    if ui.add(egui::TextEdit::multiline(&mut p.head).desired_rows(3).desired_width(ui.available_width())).changed() {
                        changed = true;
                    }
                    ui.label(egui::RichText::new("Put *stars* around words to highlight them.").size(10.0).color(theme::MUTED));
                }
                if spec.has("sub") {
                    ui.label(spec.sub_label.unwrap_or("Second line or source"));
                    if ui.text_edit_singleline(&mut p.sub).changed() {
                        changed = true;
                    }
                }
                if spec.has("photo") {
                    if ui.button("🖼 Choose Subject Photo…").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Images", &["png", "jpg", "jpeg", "webp", "avif"])
                            .pick_file()
                        {
                            if let Ok(img) = load_image_file(&path) {
                                let aid = app.assets.insert_image(Some(&path), img);
                                p.asset_id = Some(aid);
                                changed = true;
                            }
                        }
                    }
                }

                // Unfold options
                if p.tpl == "unfold" {
                    ui.label("Folding style");
                    egui::ComboBox::from_id_salt("unf_style")
                        .selected_text(&p.style)
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            for (v, l) in [
                                ("trifold", "Tri-fold (3-panel letter / map)"),
                                ("quad", "Quad cross-fold (4-panel map)"),
                                ("gate", "Gate fold (French double doors)"),
                                ("accordion", "Accordion (4-panel zig-zag)"),
                            ] {
                                if ui.selectable_label(p.style == v, l).clicked() {
                                    p.style = v.into();
                                    changed = true;
                                }
                            }
                        });
                    ui.label("Unfold direction");
                    egui::ComboBox::from_id_salt("unf_dir")
                        .selected_text(&p.dir)
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            for (v, l) in [("horizontal", "Horizontal"), ("vertical", "Vertical")] {
                                if ui.selectable_label(p.dir == v, l).clicked() {
                                    p.dir = v.into();
                                    changed = true;
                                }
                            }
                        });
                    ui.label("Animation pace");
                    egui::ComboBox::from_id_salt("unf_spd")
                        .selected_text(&p.speed)
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            for (v, l, nd) in [
                                ("normal", "Normal (4.8s)", 4.8),
                                ("cinematic", "Cinematic (6.0s)", 6.0),
                                ("snappy", "Snappy (3.2s)", 3.2),
                            ] {
                                if ui.selectable_label(p.speed == v, l).clicked() {
                                    p.speed = v.into();
                                    clip.dur = nd;
                                    changed = true;
                                }
                            }
                        });
                    ui.label("Paper back material");
                    egui::ComboBox::from_id_salt("unf_pap")
                        .selected_text(&p.paper)
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            for v in ["cream", "kraft", "white", "dark"] {
                                if ui.selectable_label(p.paper == v, v).clicked() {
                                    p.paper = v.into();
                                    changed = true;
                                }
                            }
                        });
                    ui.label("Desk / background");
                    egui::ComboBox::from_id_salt("unf_dsk")
                        .selected_text(&p.desk)
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            for (v, l) in [("brand", "Tech Unwind Brand Desk"), ("clean", "Studio Dark"), ("clear", "Transparent")] {
                                if ui.selectable_label(p.desk == v, l).clicked() {
                                    p.desk = v.into();
                                    changed = true;
                                }
                            }
                        });
                    if ui.add(egui::Slider::new(&mut p.crease, 0.0..=100.0).text("Crease %")).changed() { changed = true; }
                    if ui.add(egui::Slider::new(&mut p.depth, 10.0..=80.0).text("3D depth %")).changed() { changed = true; }
                    if ui.add(egui::Slider::new(&mut p.shadow, 0.0..=100.0).text("Shadow %")).changed() { changed = true; }
                }

                // Crumple options
                if p.tpl == "crumple" {
                    ui.label("Animation pace");
                    egui::ComboBox::from_id_salt("cr_spd")
                        .selected_text(&p.speed)
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            for (v, l, nd) in [
                                ("normal", "Normal (5.0s)", 5.0),
                                ("cinematic", "Cinematic (7.0s)", 7.0),
                                ("snappy", "Snappy (3.5s)", 3.5),
                            ] {
                                if ui.selectable_label(p.speed == v, l).clicked() {
                                    p.speed = v.into();
                                    clip.dur = nd;
                                    changed = true;
                                }
                            }
                        });
                    if ui.add(egui::Slider::new(&mut p.wrinkle, 0.0..=100.0).text("Wrinkle %")).changed() { changed = true; }
                    if ui.add(egui::Slider::new(&mut p.shadow, 0.0..=100.0).text("Shadow %")).changed() { changed = true; }
                    ui.label("Background");
                    egui::ComboBox::from_id_salt("cr_bg")
                        .selected_text(&p.paper_bg)
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            for (v, l) in [("brand", "Tech Unwind Brand"), ("clean", "Studio Dark"), ("clear", "Transparent")] {
                                if ui.selectable_label(p.paper_bg == v, l).clicked() {
                                    p.paper_bg = v.into();
                                    changed = true;
                                }
                            }
                        });
                }

                // Page turn options
                if p.tpl == "pageturn" {
                    ui.label("Turn direction");
                    egui::ComboBox::from_id_salt("pt_dir")
                        .selected_text(&p.direction)
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            if ui.selectable_label(p.direction == "right", "Right to left").clicked() { p.direction = "right".into(); changed = true; }
                            if ui.selectable_label(p.direction == "left", "Left to right").clicked() { p.direction = "left".into(); changed = true; }
                        });
                    ui.label("Paper colour");
                    egui::ComboBox::from_id_salt("pt_col")
                        .selected_text(&p.paper_color)
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            for v in ["cream", "white", "kraft", "dark"] {
                                if ui.selectable_label(p.paper_color == v, v).clicked() { p.paper_color = v.into(); changed = true; }
                            }
                        });
                    if ui.add(egui::Slider::new(&mut p.shadow, 0.0..=100.0).text("Shadow %")).changed() { changed = true; }
                }

                // Scene transition options
                if p.tpl == "trans" {
                    ui.label("Transition style");
                    egui::ComboBox::from_id_salt("tr_style")
                        .selected_text(&p.style)
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            for (v, l) in [
                                ("blur", "Blur to Clear (TikTok/Reels)"),
                                ("fade", "Fade (to colour)"),
                                ("wipe", "Wipe"),
                                ("dissolve", "Dissolve (pixel)"),
                                ("slide", "Slide"),
                                ("flash", "Flash"),
                                ("circle", "Circle iris"),
                                ("zoom", "Zoom"),
                            ] {
                                if ui.selectable_label(p.style == v, l).clicked() {
                                    p.style = v.into();
                                    changed = true;
                                }
                            }
                        });
                    if p.style == "blur" {
                        ui.label("Blur direction");
                        egui::ComboBox::from_id_salt("tr_bdir")
                            .selected_text(&p.dir)
                            .width(ui.available_width())
                            .show_ui(ui, |ui| {
                                for (v, l) in [("in", "Blur → Clear (Reveal)"), ("out", "Clear → Blur (Exit)"), ("pulse", "Clear → Blur → Clear")] {
                                    if ui.selectable_label(p.dir == v, l).clicked() { p.dir = v.into(); changed = true; }
                                }
                            });
                        if ui.add(egui::Slider::new(&mut p.blur_max, 4.0..=60.0).text("Max blur px")).changed() { changed = true; }
                    } else {
                        ui.label("Direction");
                        egui::ComboBox::from_id_salt("tr_dir")
                            .selected_text(&p.dir)
                            .width(ui.available_width())
                            .show_ui(ui, |ui| {
                                for v in ["center", "left", "right", "up", "down"] {
                                    if ui.selectable_label(p.dir == v, v).clicked() { p.dir = v.into(); changed = true; }
                                }
                            });
                        if let Some(nc) = color_chip_picker(ui, "Transition colour", &p.color, PALETTE) {
                            p.color = nc;
                            changed = true;
                        }
                    }
                }

                // Puppet Pin Inspector Controls
                if p.tpl == "puppet" {
                    ui.columns(2, |cols| {
                        if cols[0].selectable_label(p.puppet_mode == PuppetMode::Place, "📌 Place Pins").clicked() {
                            p.puppet_mode = PuppetMode::Place;
                            changed = true;
                        }
                        if cols[1].selectable_label(p.puppet_mode == PuppetMode::Animate, "🎭 Animate Pins").clicked() {
                            p.puppet_mode = PuppetMode::Animate;
                            changed = true;
                        }
                    });
                    let mut wave_clicked = false;
                    ui.columns(2, |cols| {
                        if cols[0].button("👤 Body Rig").clicked() {
                            add_body_rig(p);
                            changed = true;
                        }
                        if cols[1].button("👋 Wave Pin").clicked() {
                            wave_clicked = true;
                        }
                    });
                    if ui.checkbox(&mut p.auto_key, "Auto-keyframe pins when dragged").changed() { changed = true; }
                    ui.columns(2, |cols| {
                        if cols[0].checkbox(&mut p.show_mesh, "Show mesh").changed() { changed = true; }
                        if cols[1].checkbox(&mut p.show_pins, "Show pins").changed() { changed = true; }
                    });
                    ui.columns(2, |cols| {
                        let fit = p.fit.unwrap_or(FitMode::Contain);
                        egui::ComboBox::from_id_salt("pp_fit")
                            .selected_text(if fit == FitMode::Cover { "Cover" } else { "Contain" })
                            .width(cols[0].available_width())
                            .show_ui(&mut cols[0], |ui| {
                                if ui.selectable_label(fit == FitMode::Contain, "Contain").clicked() { p.fit = Some(FitMode::Contain); changed = true; }
                                if ui.selectable_label(fit == FitMode::Cover, "Cover").clicked() { p.fit = Some(FitMode::Cover); changed = true; }
                            });
                        egui::ComboBox::from_id_salt("pp_grid")
                            .selected_text(format!("{}×{}", p.grid_size, p.grid_size))
                            .width(cols[1].available_width())
                            .show_ui(&mut cols[1], |ui| {
                                for gs in [12usize, 16, 22] {
                                    if ui.selectable_label(p.grid_size == gs, format!("{gs}×{gs}")).clicked() { p.grid_size = gs; changed = true; }
                                }
                            });
                    });
                    if ui.add(egui::Slider::new(&mut p.stiffness, 1.2..=4.0).text("Rigidity")).changed() { changed = true; }
                    if ui.add(egui::Slider::new(&mut p.pin_speed, 0.25..=3.0).text("Pin speed")).changed() { changed = true; }
                    if ui.checkbox(&mut p.pin_loop, "Loop pin keyframe cycle").changed() { changed = true; }

                    ui.label(egui::RichText::new(format!("PINS ({})", p.pins.len())).size(10.5).strong());
                    let mut del_pin_id = None;
                    for pin in &p.pins {
                        let is_s = p.sel_pin == Some(pin.id);
                        ui.horizontal(|ui| {
                            if ui.selectable_label(is_s, &pin.name).clicked() {
                                p.sel_pin = Some(pin.id);
                                changed = true;
                            }
                            if ui.small_button("✕").clicked() {
                                del_pin_id = Some(pin.id);
                            }
                        });
                    }
                    if let Some(did) = del_pin_id {
                        p.pins.retain(|q| q.id != did);
                        if p.sel_pin == Some(did) {
                            p.sel_pin = p.pins.first().map(|q| q.id);
                        }
                        changed = true;
                    }
                    if let Some(sp_id) = p.sel_pin {
                        if let Some(sp) = p.pins.iter_mut().find(|q| q.id == sp_id) {
                            ui.label("Pin name");
                            if ui.text_edit_singleline(&mut sp.name).changed() {
                                changed = true;
                            }
                        }
                    }

                    if wave_clicked {
                        // Drop borrow of p temporarily after block or handle after
                    }
                    let _ = wave_clicked;
                }

                // City preset for map
                if spec.has("preset") {
                    ui.label("Quick pick a city");
                    egui::ComboBox::from_id_salt("map_city")
                        .selected_text("Choose a city…")
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            for &(cname, lat, lon) in CITIES {
                                if ui.selectable_label(false, cname).clicked() {
                                    let mut ls: Vec<String> = p.data.lines().map(|s| s.to_string()).collect();
                                    let first = format!("{cname}, {lat}, {lon}");
                                    if ls.is_empty() {
                                        ls.push(first);
                                    } else {
                                        ls[0] = first;
                                    }
                                    p.data = ls.join("\n");
                                    changed = true;
                                }
                            }
                        });
                }

                if spec.has("data") {
                    ui.label(spec.data_label.unwrap_or("Graph data"));
                    if ui.add(egui::TextEdit::multiline(&mut p.data).desired_rows(4).desired_width(ui.available_width())).changed() {
                        changed = true;
                    }
                    if let Some(dh) = spec.data_hint {
                        ui.label(egui::RichText::new(dh).size(10.0).color(theme::MUTED));
                    }
                }

                ui.label("Background");
                egui::ComboBox::from_id_salt("anim_bgm")
                    .selected_text(match p.bgm.as_str() {
                        "clear" => "Transparent (overlay)",
                        "chroma" => "Green screen",
                        _ => "Brand background",
                    })
                    .width(ui.available_width())
                    .show_ui(ui, |ui| {
                        for (v, l) in [("brand", "Brand background"), ("clear", "Transparent (overlay)"), ("chroma", "Green screen")] {
                            if ui.selectable_label(p.bgm == v, l).clicked() {
                                p.bgm = v.into();
                                changed = true;
                            }
                        }
                    });

                section_heading(ui, "Colours");
                let keys = ["bg", "head", "hl", "sm"];
                for (i, k) in keys.iter().enumerate() {
                    let cur = p
                        .col
                        .get(*k)
                        .map(|s| s.as_str())
                        .unwrap_or(spec.default_colors[i]);
                    let pal = if i == 3 && spec.skin { SKIN_TONES } else { PALETTE };
                    if let Some(new_col) = color_chip_picker(ui, spec.color_labels[i], cur, pal) {
                        p.col.insert((*k).into(), new_col);
                        changed = true;
                    }
                }
                if ui.button("Reset colours").clicked() {
                    p.col.clear();
                    changed = true;
                }
            }

            // Extra Puppet Pin Wave & Pin X/Y/Rot Keyframes
            if clip.anim.as_ref().map(|a| a.tpl == "puppet").unwrap_or(false) {
                if ui.button("👋 Add Looping Wave to Selected Pin").clicked() {
                    if let Some(name) = apply_wave_preset(&mut clip) {
                        app.status_msg = format!("Added looping wave animation to {name}!");
                        changed = true;
                    }
                }
                if let Some(sp_id) = clip.anim.as_ref().and_then(|a| a.sel_pin) {
                    let lt_pin = (app.ph - clip.start).clamp(0.0, clip.dur);
                    for (ax, lbl, sc, minv, maxv) in [
                        ("x", "Pin X (%)", 100.0, -50.0, 150.0),
                        ("y", "Pin Y (%)", 100.0, -50.0, 150.0),
                        ("r", "Pin Rot (°)", 1.0, -180.0, 180.0),
                    ] {
                        let k = format!("pin.{sp_id}.{ax}");
                        if render_keyframe_row(ui, &mut clip, &k, lbl, sc, minv, maxv, lt_pin, &mut seek_target) {
                            changed = true;
                        }
                    }
                }
            }
        }

        // ── 3. Text Clip Controls ───────────────────────────────
        if clip.kind == ClipKind::Text {
            if let Some(ref mut o) = clip.txt {
                section_heading(ui, "Text");
                ui.label("Text");
                if ui.add(egui::TextEdit::multiline(&mut o.text).desired_rows(3).desired_width(ui.available_width())).changed() {
                    changed = true;
                }
                ui.label(egui::RichText::new("Put *stars* for accent colour and _underscores_ for serif italic.").size(10.0).color(theme::MUTED));

                ui.label("Style");
                egui::ComboBox::from_id_salt("txt_style")
                    .selected_text(match o.style {
                        TextStyle::Headline => "Headline (bold, uppercase)",
                        TextStyle::Serif => "Serif (editorial)",
                        TextStyle::Label => "Label (small, bold)",
                        TextStyle::Caption => "Caption (story style)",
                    })
                    .width(ui.available_width())
                    .show_ui(ui, |ui| {
                        for (st, lb) in [
                            (TextStyle::Headline, "Headline (bold, uppercase)"),
                            (TextStyle::Serif, "Serif (editorial)"),
                            (TextStyle::Label, "Label (small, bold)"),
                            (TextStyle::Caption, "Caption (story style)"),
                        ] {
                            if ui.selectable_label(o.style == st, lb).clicked() { o.style = st; changed = true; }
                        }
                    });

                ui.columns(2, |cols| {
                    cols[0].label("Size (% height)");
                    if cols[0].add(egui::DragValue::new(&mut o.size).range(2.0..=30.0).speed(0.3)).changed() { changed = true; }
                    cols[1].label("Align");
                    egui::ComboBox::from_id_salt("txt_al")
                        .selected_text(if o.align == TextAlign::Left { "Left" } else { "Centre" })
                        .width(cols[1].available_width())
                        .show_ui(&mut cols[1], |ui| {
                            if ui.selectable_label(o.align == TextAlign::Center, "Centre").clicked() { o.align = TextAlign::Center; changed = true; }
                            if ui.selectable_label(o.align == TextAlign::Left, "Left").clicked() { o.align = TextAlign::Left; changed = true; }
                        });
                });

                if let Some(nc) = color_chip_picker(ui, "Text colour", &o.color, PALETTE) { o.color = nc; changed = true; }
                if let Some(nhl) = color_chip_picker(ui, "Highlight colour", &o.hl, PALETTE) { o.hl = nhl; changed = true; }

                ui.columns(2, |cols| {
                    cols[0].label("Animate in");
                    egui::ComboBox::from_id_salt("txt_ina")
                        .selected_text(format!("{:?}", o.in_anim))
                        .width(cols[0].available_width())
                        .show_ui(&mut cols[0], |ui| {
                            for (a, l) in [
                                (TextInAnim::Rise, "Rise"),
                                (TextInAnim::Fade, "Fade"),
                                (TextInAnim::Words, "Word by word"),
                                (TextInAnim::Build, "Build (captions)"),
                                (TextInAnim::None, "None"),
                            ] {
                                if ui.selectable_label(o.in_anim == a, l).clicked() { o.in_anim = a; changed = true; }
                            }
                        });
                    cols[1].label("Animate out");
                    egui::ComboBox::from_id_salt("txt_outa")
                        .selected_text(if o.out_anim == TextOutAnim::Fade { "Fade" } else { "None" })
                        .width(cols[1].available_width())
                        .show_ui(&mut cols[1], |ui| {
                            if ui.selectable_label(o.out_anim == TextOutAnim::Fade, "Fade").clicked() { o.out_anim = TextOutAnim::Fade; changed = true; }
                            if ui.selectable_label(o.out_anim == TextOutAnim::None, "None").clicked() { o.out_anim = TextOutAnim::None; changed = true; }
                        });
                });
                ui.horizontal(|ui| {
                    ui.label("Sec/word (captions):");
                    if ui.add(egui::DragValue::new(&mut o.step).range(0.05..=1.0).speed(0.02)).changed() { changed = true; }
                });
                if ui.checkbox(&mut o.upper, "UPPERCASE").changed() { changed = true; }
            }
        }

        // ── 4. Image / Video Controls ───────────────────────────
        if clip.kind == ClipKind::Image || clip.kind == ClipKind::Video {
            section_heading(ui, if clip.kind == ClipKind::Video { "Video" } else { "Photo" });
            let mut dim_pct = clip.dim * 100.0;
            if ui.add(egui::Slider::new(&mut dim_pct, 0.0..=80.0).text("Darken %")).changed() {
                clip.dim = dim_pct / 100.0;
                changed = true;
            }
            ui.label("Fit");
            egui::ComboBox::from_id_salt("med_fit")
                .selected_text(if clip.fit == FitMode::Cover { "Fill the frame (Cover)" } else { "Fit inside (Contain)" })
                .width(ui.available_width())
                .show_ui(ui, |ui| {
                    if ui.selectable_label(clip.fit == FitMode::Cover, "Fill the frame").clicked() { clip.fit = FitMode::Cover; changed = true; }
                    if ui.selectable_label(clip.fit == FitMode::Contain, "Fit inside (no cropping)").clicked() { clip.fit = FitMode::Contain; changed = true; }
                });
            if clip.kind == ClipKind::Video {
                ui.columns(2, |cols| {
                    cols[0].label("Trim start (s)");
                    if cols[0].add(egui::DragValue::new(&mut clip.trim).range(0.0..=clip.src_dur).speed(0.05)).changed() { changed = true; }
                    cols[1].label("Volume");
                    if cols[1].add(egui::DragValue::new(&mut clip.vol).range(0.0..=3.0).speed(0.05)).changed() { changed = true; }
                });
                if ui.checkbox(&mut clip.mute, "Mute clip sound").changed() { changed = true; }
            }
            if clip.kind == ClipKind::Image {
                ui.add_space(6.0);
                if ui.button("📜 Convert to Folded Paper Unfold").clicked() { convert_to = Some("unfold"); }
                if ui.button("📄 Convert to Crumpled Paper Reveal").clicked() { convert_to = Some("crumple"); }
                if ui.button("📖 Convert to Page Turn Reveal").clicked() { convert_to = Some("pageturn"); }
                if ui.button("🎭 Convert to Puppet Pin Warp").clicked() { convert_to = Some("puppet"); }
            }
        }

        // ── 5. Audio Controls ───────────────────────────────────
        if clip.kind == ClipKind::Audio {
            section_heading(ui, "Audio");
            ui.columns(2, |cols| {
                cols[0].label("Trim start (s)");
                if cols[0].add(egui::DragValue::new(&mut clip.trim).range(0.0..=clip.src_dur).speed(0.05)).changed() { changed = true; }
                cols[1].label("Volume");
                if cols[1].add(egui::DragValue::new(&mut clip.vol).range(0.0..=3.0).speed(0.05)).changed() { changed = true; }
            });
            ui.columns(2, |cols| {
                cols[0].label("Fade in (s)");
                if cols[0].add(egui::DragValue::new(&mut clip.fade_in).range(0.0..=10.0).speed(0.05)).changed() { changed = true; }
                cols[1].label("Fade out (s)");
                if cols[1].add(egui::DragValue::new(&mut clip.fade_out).range(0.0..=10.0).speed(0.05)).changed() { changed = true; }
            });
            if ui.checkbox(&mut clip.mute, "Mute").changed() { changed = true; }
        }

        // ── 6. Transform, Quick Effects, Blur-to-Clear, FX Layers ─
        if clip.is_visual() {
            let lt = (app.ph - clip.start).clamp(0.0, clip.dur);
            section_heading(ui, "Position, scale and keyframes");
            for m in TF_PROPS {
                if render_keyframe_row(ui, &mut clip, m.key, m.label, m.scale, m.min, m.max, lt, &mut seek_target) {
                    changed = true;
                }
            }
            ui.label("Easing between keyframes");
            egui::ComboBox::from_id_salt("clip_ease")
                .selected_text(clip.ease.label())
                .width(ui.available_width())
                .show_ui(ui, |ui| {
                    for e in [Easing::Smooth, Easing::Out, Easing::In, Easing::Lin] {
                        if ui.selectable_label(clip.ease == e, e.label()).clicked() {
                            clip.ease = e;
                            changed = true;
                        }
                    }
                });

            section_heading(ui, "Quick effects");
            ui.horizontal_wrapped(|ui| {
                if ui.button("🌫 Blur to Clear").clicked() {
                    clip.kf.remove("fx.blur");
                    let span = (clip.dur * 0.4).clamp(0.2, 0.85);
                    add_keyframe(&mut clip, "fx.blur", 0.0, 32.0, Some(Easing::Out));
                    add_keyframe(&mut clip, "fx.blur", span, 0.0, Some(Easing::Out));
                    changed = true;
                }
                let cd = clip.dur;
                if ui.button("Fade in").clicked() {
                    add_keyframe(&mut clip, "o", 0.0, 0.0, None);
                    add_keyframe(&mut clip, "o", 0.6_f64.min(cd), 1.0, None);
                    changed = true;
                }
                if ui.button("Fade out").clicked() {
                    if !clip.kf.contains_key("o") {
                        add_keyframe(&mut clip, "o", (cd - 0.6).max(0.0), 1.0, None);
                    }
                    add_keyframe(&mut clip, "o", (cd - 0.6).max(0.1), 1.0, None);
                    add_keyframe(&mut clip, "o", cd, 0.0, None);
                    changed = true;
                }
                if ui.button("Slow zoom in").clicked() {
                    add_keyframe(&mut clip, "s", 0.0, 1.0, None);
                    add_keyframe(&mut clip, "s", cd, 1.14, None);
                    changed = true;
                }
                if ui.button("Slow zoom out").clicked() {
                    add_keyframe(&mut clip, "s", 0.0, 1.14, None);
                    add_keyframe(&mut clip, "s", cd, 1.0, None);
                    changed = true;
                }
                if ui.button("Slide in").clicked() {
                    add_keyframe(&mut clip, "x", 0.0, -30.0, None);
                    add_keyframe(&mut clip, "x", 0.6_f64.min(cd), 0.0, None);
                    add_keyframe(&mut clip, "o", 0.0, 0.0, None);
                    add_keyframe(&mut clip, "o", 0.4_f64.min(cd), 1.0, None);
                    changed = true;
                }
                if ui.button("Pop in").clicked() {
                    add_keyframe(&mut clip, "s", 0.0, 0.6, None);
                    add_keyframe(&mut clip, "s", 0.35_f64.min(cd), 1.06, None);
                    add_keyframe(&mut clip, "s", 0.55_f64.min(cd), 1.0, None);
                    add_keyframe(&mut clip, "o", 0.0, 0.0, None);
                    add_keyframe(&mut clip, "o", 0.2_f64.min(cd), 1.0, None);
                    changed = true;
                }
                if ui.button("Clear keyframes").clicked() {
                    clip.kf.clear();
                    changed = true;
                }
            });

            // Blur-to-Clear Transition Builder
            section_heading(ui, "Blur-to-Clear Transition");
            let mut btc = clip.btc.clone().unwrap_or_else(|| BlurToClearConfig {
                dur: clip.dur.min(0.8),
                ..Default::default()
            });
            ui.add(egui::Slider::new(&mut btc.intensity, 4.0..=60.0).text("Blur px"));
            ui.columns(2, |cols| {
                cols[0].label("Duration (s)");
                cols[0].add(egui::DragValue::new(&mut btc.dur).range(0.1..=clip.dur.max(0.1)).speed(0.05));
                cols[1].label("Start offset (s)");
                cols[1].add(egui::DragValue::new(&mut btc.start_offset).range(0.0..=(clip.dur - 0.1).max(0.0)).speed(0.05));
            });
            ui.columns(2, |cols| {
                cols[0].label("Timing");
                egui::ComboBox::from_id_salt("btc_timing")
                    .selected_text(&btc.timing)
                    .width(cols[0].available_width())
                    .show_ui(&mut cols[0], |ui| {
                        for (v, l) in [("in", "Blur → Clear (In)"), ("out", "Clear → Blur (Out)"), ("both", "Blur In + Out"), ("playhead", "At Playhead → Clear")] {
                            ui.selectable_value(&mut btc.timing, v.into(), l);
                        }
                    });
                cols[1].label("Curve");
                egui::ComboBox::from_id_salt("btc_ease")
                    .selected_text(btc.ease.as_str())
                    .width(cols[1].available_width())
                    .show_ui(&mut cols[1], |ui| {
                        for e in [Easing::Out, Easing::Smooth, Easing::In, Easing::Lin] {
                            ui.selectable_value(&mut btc.ease, e, e.label());
                        }
                    });
            });
            ui.checkbox(&mut btc.fade, "Also fade opacity in/out");
            clip.btc = Some(btc.clone());
            ui.columns(2, |cols| {
                if cols[0].button("✨ Apply Blur-to-Clear").clicked() {
                    clip.kf.remove("fx.blur");
                    let cd = clip.dur;
                    let d_span = btc.dur.clamp(0.1, cd);
                    let t0 = if btc.timing == "playhead" {
                        (app.ph - clip.start).clamp(0.0, (cd - 0.05).max(0.0))
                    } else {
                        btc.start_offset.clamp(0.0, (cd - 0.05).max(0.0))
                    };
                    match btc.timing.as_str() {
                        "out" => {
                            let ts = (cd - d_span).max(0.0);
                            add_keyframe(&mut clip, "fx.blur", ts, 0.0, Some(btc.ease));
                            add_keyframe(&mut clip, "fx.blur", cd, btc.intensity, Some(btc.ease));
                            if btc.fade {
                                add_keyframe(&mut clip, "o", ts, 1.0, Some(btc.ease));
                                add_keyframe(&mut clip, "o", cd, 0.0, Some(btc.ease));
                            }
                        }
                        "both" => {
                            let h_span = d_span.min(cd * 0.45);
                            add_keyframe(&mut clip, "fx.blur", 0.0, btc.intensity, Some(btc.ease));
                            add_keyframe(&mut clip, "fx.blur", h_span, 0.0, Some(btc.ease));
                            add_keyframe(&mut clip, "fx.blur", (cd - h_span).max(h_span + 0.05), 0.0, Some(btc.ease));
                            add_keyframe(&mut clip, "fx.blur", cd, btc.intensity, Some(btc.ease));
                            if btc.fade {
                                add_keyframe(&mut clip, "o", 0.0, 0.0, Some(btc.ease));
                                add_keyframe(&mut clip, "o", h_span.min(0.4), 1.0, Some(btc.ease));
                                add_keyframe(&mut clip, "o", (cd - h_span.min(0.4)).max(h_span), 1.0, Some(btc.ease));
                                add_keyframe(&mut clip, "o", cd, 0.0, Some(btc.ease));
                            }
                        }
                        _ => {
                            let te = (t0 + d_span).min(cd);
                            add_keyframe(&mut clip, "fx.blur", t0, btc.intensity, Some(btc.ease));
                            add_keyframe(&mut clip, "fx.blur", te, 0.0, Some(btc.ease));
                            if btc.fade {
                                add_keyframe(&mut clip, "o", t0, 0.0, Some(btc.ease));
                                add_keyframe(&mut clip, "o", (t0 + d_span * 0.65).min(cd), 1.0, Some(btc.ease));
                            }
                        }
                    }
                    changed = true;
                }
                if cols[1].button("Clear Blur KF").clicked() {
                    clip.kf.remove("fx.blur");
                    set_prop_static(&mut clip, "fx.blur", 0.0);
                    changed = true;
                }
            });

            // Effect Layers & Keyframes
            section_heading(ui, "Effect Layers & Keyframes");
            for m in FX_PROPS {
                let kcnt = clip.kf.get(m.key).map(|a| a.len()).unwrap_or(0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format!("{} ({})", m.label, m.unit)).size(11.0).strong());
                    if kcnt > 0 {
                        ui.label(egui::RichText::new(format!("{kcnt} kf")).size(10.0).color(theme::LIME));
                    }
                });
                if render_keyframe_row(ui, &mut clip, m.key, "", m.scale, m.min, m.max, lt, &mut seek_target) {
                    changed = true;
                }
            }
            if ui.button("Reset all effects").clicked() {
                clip.fx = Default::default();
                if let Some(ref mut a) = clip.anim {
                    a.fx = Default::default();
                }
                for m in FX_PROPS {
                    clip.kf.remove(m.key);
                }
                changed = true;
            }
        }

        // Apply Image -> Animation Conversion if requested
        if let Some(tpl_id) = convert_to {
            app.push_undo();
            let old_aid = clip.asset_id;
            let old_fit = clip.fit;
            let mut p = new_template_params(tpl_id);
            p.asset_id = old_aid;
            let prefix = match tpl_id {
                "unfold" => { clip.dur = clip.dur.max(4.8); "Folded" }
                "crumple" => { clip.dur = clip.dur.max(5.0); "Crumpled" }
                "pageturn" => { clip.dur = clip.dur.max(5.0); "PageTurn" }
                _ => { clip.dur = clip.dur.max(4.0); p.fit = Some(old_fit); "Puppet" }
            };
            clip.kind = ClipKind::Anim;
            clip.name = format!("{prefix}: {}", clip.name);
            clip.anim = Some(p);
            changed = true;
            app.status_msg = format!("Converted photo to {}!", find_spec(tpl_id).name);
        }

        if changed {
            if let Some(slot) = app.prj.by_id_mut(sel_id) {
                *slot = clip;
            }
            app.audio.sync_project(&app.prj, &app.assets);
            app.dirty = true;
        }
        if let Some(st) = seek_target {
            app.seek(st);
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn render_keyframe_row(
    ui: &mut egui::Ui,
    clip: &mut Clip,
    key: &str,
    label: &str,
    scale: f64,
    min: f64,
    max: f64,
    lt: f64,
    seek_target: &mut Option<f64>,
) -> bool {
    let mut changed = false;
    let cur_disp = eval_prop(clip, key, lt) * scale;
    let mut val = cur_disp;
    let has_kf_here = clip
        .kf
        .get(key)
        .map(|arr| arr.iter().any(|k| (k.t - lt).abs() < 0.02))
        .unwrap_or(false);

    ui.horizontal(|ui| {
        if !label.is_empty() {
            let kcnt = clip.kf.get(key).map(|a| a.len()).unwrap_or(0);
            let txt = if kcnt > 0 {
                format!("{label} ({kcnt})")
            } else {
                label.to_string()
            };
            ui.add_sized([110.0, 20.0], egui::Label::new(egui::RichText::new(txt).size(11.0)));
        }
        if ui
            .add(egui::DragValue::new(&mut val).range(min..=max).speed(1.0))
            .changed()
        {
            let norm = val / scale;
            if clip.kf.get(key).map(|a| !a.is_empty()).unwrap_or(false) {
                add_keyframe(clip, key, lt, norm, None);
            } else {
                set_prop_static(clip, key, norm);
            }
            changed = true;
        }
        if ui.small_button("◀").on_hover_text("Previous keyframe").clicked() {
            if let Some(arr) = clip.kf.get(key) {
                if let Some(prev) = arr.iter().rev().find(|k| k.t < lt - 0.02) {
                    *seek_target = Some(clip.start + prev.t);
                }
            }
        }
        let kf_btn = egui::Button::new(
            egui::RichText::new("◆").color(if has_kf_here { theme::INK } else { theme::PAPER }),
        )
        .fill(if has_kf_here { theme::LIME } else { theme::SURFACE });
        if ui.add(kf_btn).on_hover_text("Add or remove keyframe at playhead").clicked() {
            if has_kf_here {
                remove_keyframe(clip, key, lt);
            } else {
                add_keyframe(clip, key, lt, val / scale, None);
            }
            changed = true;
        }
        if ui.small_button("▶").on_hover_text("Next keyframe").clicked() {
            if let Some(arr) = clip.kf.get(key) {
                if let Some(next) = arr.iter().find(|k| k.t > lt + 0.02) {
                    *seek_target = Some(clip.start + next.t);
                }
            }
        }
    });
    changed
}

fn render_multi_props(app: &mut EditorApp, ui: &mut egui::Ui) {
    let ids = app.prj.sels.clone();
    let count = ids.len();
    let text_ids: Vec<u64> = ids
        .iter()
        .copied()
        .filter(|&id| app.prj.by_id(id).map(|c| c.kind == ClipKind::Text).unwrap_or(false))
        .collect();
    let media_ids: Vec<u64> = ids
        .iter()
        .copied()
        .filter(|&id| {
            app.prj
                .by_id(id)
                .map(|c| c.kind == ClipKind::Image || c.kind == ClipKind::Video)
                .unwrap_or(false)
        })
        .collect();

    section_heading(ui, "Multi-Selection");
    ui.horizontal(|ui| {
        egui::Frame::new()
            .fill(theme::LIME)
            .corner_radius(CornerRadius::same(12))
            .inner_margin(egui::Margin::symmetric(10, 3))
            .show(ui, |ui| {
                ui.label(egui::RichText::new(format!("{count} clips highlighted")).strong().color(theme::INK).size(11.5));
            });
        if ui.small_button("Deselect all").clicked() {
            app.prj.select(None);
        }
    });
    ui.horizontal(|ui| {
        if !text_ids.is_empty() && ui.small_button(format!("Text only ({})", text_ids.len())).clicked() {
            app.prj.select_by_kind(false, true);
        }
        if !media_ids.is_empty() && ui.small_button(format!("Media only ({})", media_ids.len())).clicked() {
            app.prj.select_by_kind(true, false);
        }
    });
    ui.label("Nudge all highlighted clips");
    ui.columns(2, |cols| {
        if cols[0].button("◀ -0.5s").clicked() {
            app.push_undo();
            for &id in &ids {
                if let Some(c) = app.prj.by_id_mut(id) {
                    c.start = (c.start - 0.5).max(0.0);
                }
            }
            app.dirty = true;
        }
        if cols[1].button("▶ +0.5s").clicked() {
            app.push_undo();
            for &id in &ids {
                if let Some(c) = app.prj.by_id_mut(id) {
                    c.start += 0.5;
                }
            }
            app.dirty = true;
        }
    });

    if !text_ids.is_empty() {
        section_heading(ui, &format!("Typography ({} text clips)", text_ids.len()));
        let mut ref_txt = app.prj.by_id(text_ids[0]).and_then(|c| c.txt.clone()).unwrap_or_default();
        let mut ref_y = app.prj.by_id(text_ids[0]).map(|c| c.tf.y).unwrap_or(8.0);
        ui.columns(2, |cols| {
            if cols[0].button("A− Smaller (−10%)").clicked() {
                app.push_undo();
                for &id in &text_ids {
                    if let Some(c) = app.prj.by_id_mut(id) {
                        if let Some(ref mut t) = c.txt {
                            t.size = (t.size * 0.9 * 10.0).round() / 10.0;
                        }
                    }
                }
                app.dirty = true;
            }
            if cols[1].button("A+ Larger (+10%)").clicked() {
                app.push_undo();
                for &id in &text_ids {
                    if let Some(c) = app.prj.by_id_mut(id) {
                        if let Some(ref mut t) = c.txt {
                            t.size = (t.size * 1.1 * 10.0).round() / 10.0;
                        }
                    }
                }
                app.dirty = true;
            }
        });
        if ui.add(egui::Slider::new(&mut ref_txt.size, 4.0..=25.0).text("Font size %")).changed() {
            for &id in &text_ids {
                if let Some(c) = app.prj.by_id_mut(id) {
                    if let Some(ref mut t) = c.txt { t.size = ref_txt.size; }
                }
            }
            app.dirty = true;
        }
        if let Some(nc) = color_chip_picker(ui, "Text colour", &ref_txt.color, crate::model::PALETTE) {
            app.push_undo();
            for &id in &text_ids {
                if let Some(c) = app.prj.by_id_mut(id) {
                    if let Some(ref mut t) = c.txt { t.color = nc.clone(); }
                }
            }
            app.dirty = true;
        }
        if let Some(nhl) = color_chip_picker(ui, "Highlight colour", &ref_txt.hl, crate::model::PALETTE) {
            app.push_undo();
            for &id in &text_ids {
                if let Some(c) = app.prj.by_id_mut(id) {
                    if let Some(ref mut t) = c.txt { t.hl = nhl.clone(); }
                }
            }
            app.dirty = true;
        }
        ui.columns(2, |cols| {
            if cols[0].button("ALL UPPERCASE").clicked() {
                for &id in &text_ids {
                    if let Some(c) = app.prj.by_id_mut(id) {
                        if let Some(ref mut t) = c.txt { t.upper = true; }
                    }
                }
                app.dirty = true;
            }
            if cols[1].button("As Typed").clicked() {
                for &id in &text_ids {
                    if let Some(c) = app.prj.by_id_mut(id) {
                        if let Some(ref mut t) = c.txt { t.upper = false; }
                    }
                }
                app.dirty = true;
            }
        });
        if ui.add(egui::Slider::new(&mut ref_txt.step, 0.08..=0.36).text("Sec/word")).changed() {
            for &id in &text_ids {
                if let Some(c) = app.prj.by_id_mut(id) {
                    if let Some(ref mut t) = c.txt { t.step = ref_txt.step; }
                }
            }
            app.dirty = true;
        }
        if ui.add(egui::Slider::new(&mut ref_y, -30.0..=30.0).text("Vertical Y %")).changed() {
            for &id in &text_ids {
                if let Some(c) = app.prj.by_id_mut(id) { c.tf.y = ref_y; }
            }
            app.dirty = true;
        }
    }

    if !media_ids.is_empty() {
        section_heading(ui, &format!("Visual Media ({} clips)", media_ids.len()));
        ui.columns(2, |cols| {
            if cols[0].button("Cover (Fill)").clicked() {
                for &id in &media_ids {
                    if let Some(c) = app.prj.by_id_mut(id) { c.fit = FitMode::Cover; }
                }
                app.dirty = true;
            }
            if cols[1].button("Contain (Fit)").clicked() {
                for &id in &media_ids {
                    if let Some(c) = app.prj.by_id_mut(id) { c.fit = FitMode::Contain; }
                }
                app.dirty = true;
            }
        });
        let mut dim_pct = app.prj.by_id(media_ids[0]).map(|c| c.dim * 100.0).unwrap_or(15.0);
        if ui.add(egui::Slider::new(&mut dim_pct, 0.0..=50.0).text("Darken %")).changed() {
            for &id in &media_ids {
                if let Some(c) = app.prj.by_id_mut(id) { c.dim = dim_pct / 100.0; }
            }
            app.dirty = true;
        }
        ui.columns(2, |cols| {
            if cols[0].button("Slow Zoom In").clicked() {
                app.push_undo();
                for &id in &media_ids {
                    if let Some(c) = app.prj.by_id_mut(id) {
                        c.kf.remove("s");
                        let d = c.dur;
                        add_keyframe(c, "s", 0.0, 1.0, None);
                        add_keyframe(c, "s", d, 1.08, None);
                    }
                }
                app.dirty = true;
            }
            if cols[1].button("Slow Zoom Out").clicked() {
                app.push_undo();
                for &id in &media_ids {
                    if let Some(c) = app.prj.by_id_mut(id) {
                        c.kf.remove("s");
                        let d = c.dur;
                        add_keyframe(c, "s", 0.0, 1.08, None);
                        add_keyframe(c, "s", d, 1.0, None);
                    }
                }
                app.dirty = true;
            }
        });
        if ui.button("Remove zoom keyframes").clicked() {
            app.push_undo();
            for &id in &media_ids {
                if let Some(c) = app.prj.by_id_mut(id) {
                    c.kf.remove("s");
                    c.tf.s = 1.0;
                }
            }
            app.dirty = true;
        }
    }

    section_heading(ui, "Batch Actions");
    if ui.button(format!("Duplicate {count} clips")).clicked() {
        app.dup_selected();
    }
    let del_btn = egui::Button::new(egui::RichText::new(format!("Delete {count} clips")).strong().color(Color32::WHITE))
        .fill(Color32::from_rgb(220, 38, 38));
    if ui.add(del_btn).clicked() {
        app.del_selected();
    }
}
