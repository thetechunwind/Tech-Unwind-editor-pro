use std::sync::atomic::Ordering;

use eframe::egui::{self, Color32, CornerRadius};

use crate::export::{start_export, ExportFormat};
use crate::model::{add_keyframe, eval_prop, remove_keyframe, Easing, FX_PROPS, TF_PROPS};
use crate::srt_whisper::{apply_chunks_to_timeline, parse_srt};
use crate::ui::{theme, EditorApp};

impl EditorApp {
    pub fn trigger_export_dialog(&mut self) {
        if self.prj.duration() <= 0.0 {
            self.status_msg = "Add something to the timeline first.".into();
            return;
        }
        let w = self.prj.w * self.export_scale;
        let h = self.prj.h * self.export_scale;
        let fps = self.prj.fps;
        let (default_name, filter_name, exts): (String, &str, &[&str]) = match self.export_format {
            ExportFormat::PngZipAndWav => (
                "tech-unwind-edit-png-sequence.zip".into(),
                "ZIP Archive",
                &["zip"],
            ),
            _ => (
                format!("tech-unwind-video-{w}x{h}-{fps}fps.mp4"),
                "MP4 Video",
                &["mp4"],
            ),
        };
        if let Some(out_path) = rfd::FileDialog::new()
            .set_file_name(&default_name)
            .add_filter(filter_name, exts)
            .save_file()
        {
            self.playing = false;
            self.audio.set_playing(false, self.ph);
            self.export_modal_open = true;
            start_export(
                &self.export_handle,
                self.prj.clone(),
                clone_assets_for_export(&self.assets),
                self.export_scale,
                self.export_format,
                out_path,
            );
        }
    }
}

fn clone_assets_for_export(a: &crate::media::AssetStore) -> crate::media::AssetStore {
    crate::media::AssetStore {
        next_id: a.next_id,
        images: a.images.clone(),
        audios: a.audios.clone(),
        videos: a.videos.clone(),
        path_to_id: a.path_to_id.clone(),
    }
}

pub fn ui(app: &mut EditorApp, ctx: &egui::Context) {
    // ── 1. SRT Paste Modal ────────────────────────────────────
    if app.srt_modal_open {
        let mut open = true;
        egui::Window::new("📋 Paste SRT Subtitles to Timeline")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(520.0)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new(
                        "Paste your .srt subtitle text below. Each cue will be created on Track 1 (Layer 2) with exact start and duration timing.",
                    )
                    .size(11.5)
                    .color(theme::MUTED),
                );
                ui.add_space(6.0);
                ui.add(
                    egui::TextEdit::multiline(&mut app.srt_modal_text)
                        .desired_rows(9)
                        .desired_width(ui.available_width())
                        .code_editor()
                        .hint_text("1\n00:00:00,000 --> 00:00:01,500\nNvidia's board announced"),
                );
                ui.checkbox(
                    &mut app.srt_opt_highlight,
                    "Auto-highlight key impact keywords with *stars* (lime accent)",
                );
                ui.checkbox(
                    &mut app.srt_opt_upper,
                    "Convert captions to UPPERCASE (Tech Unwind story style)",
                );
                ui.checkbox(
                    &mut app.srt_opt_replace,
                    "Replace existing caption clips on Track 1",
                );

                let cues = parse_srt(&app.srt_modal_text);
                if !cues.is_empty() {
                    let first = cues.first().unwrap().start;
                    let last = cues.last().unwrap().start + cues.last().unwrap().dur;
                    ui.label(
                        egui::RichText::new(format!(
                            "✓ Detected {} subtitle cue(s) spanning {:.2}s to {:.2}s.",
                            cues.len(),
                            first,
                            last
                        ))
                        .strong()
                        .color(theme::LIME)
                        .size(11.5),
                    );
                } else if !app.srt_modal_text.trim().is_empty() {
                    ui.label(
                        egui::RichText::new("Waiting for valid SRT timecodes (e.g. 00:00:01,000 --> 00:00:03,000)…")
                            .size(11.0)
                            .color(theme::MUTED),
                    );
                }

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let go = egui::Button::new(
                            egui::RichText::new("⚡ Build Captions on Track 1")
                                .strong()
                                .color(theme::INK),
                        )
                        .fill(theme::LIME)
                        .corner_radius(CornerRadius::same(8));
                        if ui.add_enabled(!cues.is_empty(), go).clicked() {
                            app.push_undo();
                            let (cnt, sc) = apply_chunks_to_timeline(
                                &mut app.prj,
                                &cues,
                                app.srt_opt_highlight,
                                app.srt_opt_upper,
                                app.srt_opt_replace,
                                11.0,
                            );
                            if !sc.is_empty() {
                                app.sb.script = sc;
                            }
                            if let Some(first_c) = cues.first() {
                                app.seek(first_c.start);
                            }
                            app.dirty = true;
                            app.srt_modal_open = false;
                            app.status_msg = format!(
                                "Imported {cnt} editable captions from SRT onto Track 1! Press Space to preview."
                            );
                        }
                        if ui.button("Cancel").clicked() {
                            app.srt_modal_open = false;
                        }
                    });
                });
            });
        if !open {
            app.srt_modal_open = false;
        }
    }

    // ── 2. Export Progress Modal ──────────────────────────────
    if app.export_modal_open {
        let prog = app.export_handle.progress.lock().unwrap().clone();
        egui::Window::new("🎬 Exporting Video")
            .collapsible(false)
            .resizable(false)
            .default_width(420.0)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.label(egui::RichText::new(&prog.status).size(12.5).color(theme::PAPER));
                ui.add_space(8.0);
                let frac = if prog.total > 0 {
                    prog.frame as f32 / prog.total as f32
                } else {
                    0.0
                };
                ui.add(egui::ProgressBar::new(frac).show_percentage());
                ui.add_space(8.0);
                if prog.running {
                    if ui.button("Cancel Export").clicked() {
                        app.export_handle.cancel.store(true, Ordering::Relaxed);
                    }
                } else {
                    if let Some(ref err) = prog.error {
                        ui.label(egui::RichText::new(err).color(theme::DANGER).size(11.5));
                    } else if let Some(ref ok) = prog.finished_ok {
                        ui.label(egui::RichText::new(ok).color(theme::LIME).size(11.5));
                    }
                    ui.add_space(6.0);
                    if ui.button("Close").clicked() {
                        app.export_modal_open = false;
                    }
                }
            });
    }

    // ── 3. Interactive Keyframe Popover ─────────────────────────
    if let Some(mut pop) = app.kf_popover.clone() {
        let mut keep_open = true;
        let title = if pop.is_new {
            format!("➕ Add Keyframe @ {:.2}s", pop.key_t)
        } else {
            format!("◆ Edit Keyframe: {}", pop.prop)
        };
        egui::Window::new(title)
            .id(egui::Id::new("kf_popover_win"))
            .collapsible(false)
            .resizable(false)
            .default_pos(pop.screen_pos - egui::vec2(100.0, 150.0))
            .default_width(250.0)
            .show(ctx, |ui| {
                if let Some(c) = app.prj.by_id_mut(pop.clip_id) {
                    if pop.is_new {
                        let all_meta: Vec<_> = TF_PROPS.iter().chain(FX_PROPS.iter()).collect();
                        let cur_lbl = all_meta
                            .iter()
                            .find(|m| m.key == pop.prop)
                            .map(|m| m.label)
                            .unwrap_or("Property");
                        ui.label("Property");
                        egui::ComboBox::from_id_salt("kfpop_prop")
                            .selected_text(cur_lbl)
                            .width(ui.available_width())
                            .show_ui(ui, |ui| {
                                for m in &all_meta {
                                    if ui.selectable_label(pop.prop == m.key, format!("{} ({})", m.label, m.unit)).clicked() {
                                        pop.prop = m.key.into();
                                        pop.new_val = eval_prop(c, m.key, pop.key_t) * m.scale;
                                    }
                                }
                            });
                        let sc = all_meta.iter().find(|m| m.key == pop.prop).map(|m| m.scale).unwrap_or(1.0);
                        ui.horizontal(|ui| {
                            ui.label("Value:");
                            ui.add(egui::DragValue::new(&mut pop.new_val).speed(1.0));
                        });
                        ui.columns(2, |cols| {
                            if cols[0].button("🌫 Blur→Clear").clicked() {
                                let span = (c.dur - pop.key_t).clamp(0.15, 0.85);
                                add_keyframe(c, "fx.blur", pop.key_t, 32.0, Some(Easing::Out));
                                add_keyframe(c, "fx.blur", (pop.key_t + span).min(c.dur), 0.0, Some(Easing::Out));
                                keep_open = false;
                                app.dirty = true;
                            }
                            if cols[1].button("Add ◆").clicked() {
                                add_keyframe(c, &pop.prop, pop.key_t, pop.new_val / sc, None);
                                keep_open = false;
                                app.dirty = true;
                            }
                        });
                    } else {
                        let meta = TF_PROPS.iter().chain(FX_PROPS.iter()).find(|m| m.key == pop.prop);
                        let sc = meta.map(|m| m.scale).unwrap_or(if pop.prop.starts_with("pin.") && !pop.prop.ends_with(".r") { 100.0 } else { 1.0 });
                        let c_dur = c.dur;
                        if let Some(arr) = c.kf.get_mut(&pop.prop) {
                            if let Some(kobj) = arr.iter_mut().find(|k| (k.t - pop.key_t).abs() < 0.03) {
                                let mut disp_v = kobj.v * sc;
                                ui.horizontal(|ui| {
                                    ui.label("Value:");
                                    if ui.add(egui::DragValue::new(&mut disp_v).speed(1.0)).changed() {
                                        kobj.v = disp_v / sc;
                                        app.dirty = true;
                                    }
                                });
                                let mut kt = kobj.t;
                                ui.horizontal(|ui| {
                                    ui.label("Time (s):");
                                    if ui.add(egui::DragValue::new(&mut kt).range(0.0..=c_dur).speed(0.05)).changed() {
                                        kobj.t = kt;
                                        pop.key_t = kt;
                                        app.dirty = true;
                                    }
                                });
                                let cur_ease_lbl = kobj.ease.map(|e| e.label()).unwrap_or("Clip default");
                                ui.label("Interpolation");
                                egui::ComboBox::from_id_salt("kfpop_ease")
                                    .selected_text(cur_ease_lbl)
                                    .width(ui.available_width())
                                    .show_ui(ui, |ui| {
                                        if ui.selectable_label(kobj.ease.is_none(), "Clip default").clicked() { kobj.ease = None; app.dirty = true; }
                                        for e in [Easing::Smooth, Easing::Out, Easing::In, Easing::Lin] {
                                            if ui.selectable_label(kobj.ease == Some(e), e.label()).clicked() {
                                                kobj.ease = Some(e);
                                                app.dirty = true;
                                            }
                                        }
                                    });
                            }
                        }
                        ui.columns(2, |cols| {
                            let del_btn = egui::Button::new(egui::RichText::new("Delete").color(Color32::WHITE))
                                .fill(theme::DANGER);
                            if cols[0].add(del_btn).clicked() {
                                remove_keyframe(c, &pop.prop, pop.key_t);
                                keep_open = false;
                                app.dirty = true;
                            }
                            if cols[1].button("Done").clicked() {
                                keep_open = false;
                            }
                        });
                    }
                } else {
                    keep_open = false;
                }
                if keep_open && ui.small_button("Close").clicked() {
                    keep_open = false;
                }
            });
        app.kf_popover = if keep_open { Some(pop) } else { None };
    }
}
