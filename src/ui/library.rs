use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{self, CornerRadius};

use crate::export::ExportFormat;
use crate::media::{load_audio_file, resolve_resource_path};
use crate::model::{CanvasBg, ClipKind};
use crate::srt_whisper::{
    apply_chunks_to_timeline, check_local_whisper_status, ensure_local_whisper_running,
    is_srt_format, parse_srt, transcribe_local_whisper, transcribe_openai_whisper, CaptionChunk,
};
use crate::story_builder::{add_discover_sequence, build_story_on_timeline, load_nvidia_project_40, split_script_into_chunks};
use crate::templates::TEMPLATE_SPECS;
use crate::ui::{theme, EditorApp};

fn section_heading(ui: &mut egui::Ui, title: &str) {
    ui.add_space(6.0);
    ui.label(egui::RichText::new(title.to_uppercase()).size(10.0).strong().color(theme::SUBTLE));
    ui.separator();
}

pub fn ui(app: &mut EditorApp, ui: &mut egui::Ui) {
    egui::ScrollArea::vertical().show(ui, |ui| {
        // ── 1. Project ──────────────────────────────────────────
        section_heading(ui, "Project");
        ui.label("Canvas size");
        let cur_sz = format!("{}x{}", app.prj.w, app.prj.h);
        let sz_label = match cur_sz.as_str() {
            "1920x1080" => "YouTube, 1920 × 1080",
            "1080x1920" => "TikTok, Reels, Shorts, 1080 × 1920",
            "1080x1350" => "Instagram portrait, 1080 × 1350",
            "1080x1080" => "Square, 1080 × 1080",
            _ => "Custom",
        };
        egui::ComboBox::from_id_salt("psz")
            .selected_text(sz_label)
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for (val, lbl, nw, nh) in [
                    ("1920x1080", "YouTube, 1920 × 1080", 1920u32, 1080u32),
                    ("1080x1920", "TikTok, Reels, Shorts, 1080 × 1920", 1080, 1920),
                    ("1080x1350", "Instagram portrait, 1080 × 1350", 1080, 1350),
                    ("1080x1080", "Square, 1080 × 1080", 1080, 1080),
                ] {
                    if ui.selectable_label(cur_sz == val, lbl).clicked() {
                        app.prj.w = nw;
                        app.prj.h = nh;
                        if nw < nh {
                            app.portrait_workspace = true;
                        }
                        app.dirty = true;
                    }
                }
            });

        ui.label("Frame rate");
        egui::ComboBox::from_id_salt("pfps")
            .selected_text(format!("{} fps", app.prj.fps))
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for fps in [24u32, 30, 60] {
                    if ui.selectable_label(app.prj.fps == fps, format!("{fps} fps")).clicked() {
                        app.prj.fps = fps;
                    }
                }
            });

        ui.label("Canvas background");
        let bg_lbl = match app.prj.bg {
            CanvasBg::Deep => "Deep dark",
            CanvasBg::Ink => "Ink",
            CanvasBg::Black => "Black",
            CanvasBg::Clear => "Transparent",
            CanvasBg::Chroma => "Green screen",
        };
        egui::ComboBox::from_id_salt("pbg")
            .selected_text(bg_lbl)
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for (bg, lbl) in [
                    (CanvasBg::Deep, "Deep dark"),
                    (CanvasBg::Ink, "Ink"),
                    (CanvasBg::Black, "Black"),
                    (CanvasBg::Clear, "Transparent"),
                ] {
                    if ui.selectable_label(app.prj.bg == bg, lbl).clicked() {
                        app.prj.bg = bg;
                        app.dirty = true;
                    }
                }
            });

        // ── 2. Add to the timeline ──────────────────────────────
        section_heading(ui, "Add to the timeline");
        ui.label("Animation");
        let sel_spec = &TEMPLATE_SPECS[app.selected_tpl_idx.min(TEMPLATE_SPECS.len() - 1)];
        egui::ComboBox::from_id_salt("anim_tpl")
            .selected_text(sel_spec.name)
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for (i, sp) in TEMPLATE_SPECS.iter().enumerate() {
                    if ui.selectable_label(app.selected_tpl_idx == i, sp.name).clicked() {
                        app.selected_tpl_idx = i;
                    }
                }
            });

        let add_anim_btn = egui::Button::new(egui::RichText::new("Add animation").strong().color(theme::INK))
            .fill(theme::LIME)
            .corner_radius(CornerRadius::same(16))
            .min_size(egui::vec2(ui.available_width(), 28.0));
        if ui.add(add_anim_btn).clicked() {
            let id = TEMPLATE_SPECS[app.selected_tpl_idx].id;
            app.add_anim(id);
        }

        if ui.add_sized([ui.available_width(), 26.0], egui::Button::new("Add text")).clicked() {
            app.add_text();
        }
        if ui.add_sized([ui.available_width(), 26.0], egui::Button::new("Add “Discover, Create, Share” sequence")).clicked() {
            app.push_undo();
            add_discover_sequence(&mut app.prj, app.ph);
            app.dirty = true;
            app.status_msg = "Added Discover, Create, Share sequence.".into();
        }
        if ui.add_sized([ui.available_width(), 26.0], egui::Button::new("➕ Add video or photos…")).clicked() {
            if let Some(files) = rfd::FileDialog::new()
                .add_filter("Media", &["png", "jpg", "jpeg", "webp", "avif", "gif", "mp4", "mov", "mkv", "webm"])
                .pick_files()
            {
                app.add_files(&files, None, None);
            }
        }
        if ui.add_sized([ui.available_width(), 26.0], egui::Button::new("🎵 Add music or audio…")).clicked() {
            if let Some(files) = rfd::FileDialog::new()
                .add_filter("Audio", &["wav", "mp3", "aac", "m4a", "flac", "ogg"])
                .pick_files()
            {
                app.add_files(&files, None, None);
            }
        }
        ui.columns(2, |cols| {
            if cols[0].add_sized([cols[0].available_width(), 24.0], egui::Button::new("➕ Visual Layer")).clicked() {
                app.push_undo();
                app.prj.add_visual_track(None);
                app.status_msg = "Added Visual Layer to timeline.".into();
            }
            if cols[1].add_sized([cols[1].available_width(), 24.0], egui::Button::new("➕ Audio Track")).clicked() {
                app.push_undo();
                app.prj.add_audio_track(None);
                app.status_msg = "Added Audio Track to timeline.".into();
            }
        });

        // ── 3. Whisper Auto-Captions ────────────────────────────
        ui.add_space(8.0);
        egui::Frame::new()
            .fill(egui::Color32::from_rgba_unmultiplied(200, 242, 58, 14))
            .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(200, 242, 58, 64)))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("🎙 Whisper Auto-Captions").strong().color(theme::LIME).size(12.5));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let ready = *app.whisper.server_ready.lock().unwrap();
                        if !ready && app.whisper.engine == "local" && ui.small_button("▶ Start").clicked() {
                            let flag = Arc::clone(&app.whisper.server_ready);
                            let prog = Arc::clone(&app.whisper.progress_msg);
                            *prog.lock().unwrap() = "Starting Local Whisper (:8765)…".into();
                            std::thread::spawn(move || {
                                match ensure_local_whisper_running() {
                                    Ok(()) => {
                                        if let Ok(mut g) = flag.lock() {
                                            *g = true;
                                        }
                                        if let Ok(mut p) = prog.lock() {
                                            *p = String::new();
                                        }
                                    }
                                    Err(e) => {
                                        if let Ok(mut p) = prog.lock() {
                                            *p = e;
                                        }
                                    }
                                }
                            });
                        }
                        let pill_txt = if ready { "🟢 :8765 Ready" } else { "⚪ Offline" };
                        let pill_col = if ready { theme::LIME } else { theme::MUTED };
                        ui.label(egui::RichText::new(pill_txt).size(10.0).color(pill_col));
                    });
                });
                ui.label(egui::RichText::new("Transcribe voiceover audio into synchronized 1–3 word kinetic captions on Track 1.").size(10.5).color(theme::MUTED));

                if ui.button("📂 Choose Voiceover File…").clicked() {
                    if let Some(p) = rfd::FileDialog::new()
                        .add_filter("Audio/Video", &["wav", "mp3", "m4a", "aac", "flac", "mp4", "mov"])
                        .pick_file()
                    {
                        app.whisper.audio_path = Some(p.clone());
                        app.status_msg = format!("Selected voiceover: {}", p.file_name().unwrap_or_default().to_string_lossy());
                    }
                }
                if let Some(ref ap) = app.whisper.audio_path {
                    ui.label(egui::RichText::new(format!("File: {}", ap.file_name().unwrap_or_default().to_string_lossy())).size(10.5).color(theme::LIME));
                }

                ui.horizontal(|ui| {
                    if ui.small_button("🎵 Track 3 Audio").clicked() {
                        if let Some(c) = app.prj.clips.iter().find(|c| c.kind == ClipKind::Audio) {
                            app.whisper.audio_path = c.media_path.as_ref().map(PathBuf::from);
                            app.status_msg = format!("Using timeline audio '{}'", c.name);
                        } else {
                            app.status_msg = "No audio clip currently on Track 3.".into();
                        }
                    }
                    if ui.small_button("📂 Import SRT/JSON").clicked() {
                        if let Some(p) = rfd::FileDialog::new().add_filter("Captions", &["srt", "json", "txt"]).pick_file() {
                            if let Ok(content) = std::fs::read_to_string(&p) {
                                let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
                                if ext == "srt" || is_srt_format(&content) {
                                    let cues = parse_srt(&content);
                                    app.push_undo();
                                    let (cnt, sc) = apply_chunks_to_timeline(&mut app.prj, &cues, true, true, true, 11.0);
                                    if !sc.is_empty() {
                                        app.sb.script = sc;
                                    }
                                    app.dirty = true;
                                    app.status_msg = format!("Imported {cnt} captions from SRT!");
                                } else if ext == "json" {
                                    if let Ok(chunks) = serde_json::from_str::<Vec<CaptionChunk>>(&content) {
                                        app.push_undo();
                                        let (cnt, sc) = apply_chunks_to_timeline(&mut app.prj, &chunks, true, true, true, 11.0);
                                        if !sc.is_empty() {
                                            app.sb.script = sc;
                                        }
                                        app.dirty = true;
                                        app.status_msg = format!("Imported {cnt} captions from JSON!");
                                    }
                                } else {
                                    app.sb.script = content;
                                    app.status_msg = "Loaded script into Story Builder!".into();
                                }
                            }
                        }
                    }
                    if ui.small_button("📋 Paste SRT").clicked() {
                        app.srt_modal_open = true;
                    }
                });

                ui.columns(2, |cols| {
                    cols[0].label(egui::RichText::new("Engine").size(10.5));
                    egui::ComboBox::from_id_salt("wh_eng")
                        .selected_text(if app.whisper.engine == "api" { "OpenAI API" } else { "Local (:8765)" })
                        .width(cols[0].available_width())
                        .show_ui(&mut cols[0], |ui| {
                            ui.selectable_value(&mut app.whisper.engine, "local".into(), "Local Whisper (:8765)");
                            ui.selectable_value(&mut app.whisper.engine, "api".into(), "OpenAI API (whisper-1)");
                        });
                    cols[1].label(egui::RichText::new("Model").size(10.5));
                    egui::ComboBox::from_id_salt("wh_mod")
                        .selected_text(&app.whisper.model)
                        .width(cols[1].available_width())
                        .show_ui(&mut cols[1], |ui| {
                            ui.selectable_value(&mut app.whisper.model, "base.en".into(), "base.en (Accurate)");
                            ui.selectable_value(&mut app.whisper.model, "tiny.en".into(), "tiny.en (Fast)");
                        });
                });

                if app.whisper.engine == "api" {
                    ui.label(egui::RichText::new("OpenAI API Key").size(10.5));
                    ui.add(egui::TextEdit::singleline(&mut app.whisper.api_key).password(true).hint_text("sk-..."));
                }
                ui.label(egui::RichText::new("Context / Glossary Prompt").size(10.5));
                ui.text_edit_singleline(&mut app.whisper.prompt);

                let is_running = *app.whisper.running.lock().unwrap();
                ui.add_space(4.0);
                let go_btn = egui::Button::new(egui::RichText::new("⚡ Transcribe & Build Captions").strong().color(theme::INK))
                    .fill(theme::LIME)
                    .corner_radius(CornerRadius::same(16))
                    .min_size(egui::vec2(ui.available_width(), 28.0));
                if ui.add_enabled(!is_running, go_btn).clicked() {
                    start_whisper_job(app, false);
                }
                if ui.add_enabled(!is_running, egui::Button::new("📝 Send Script to Story Builder")).clicked() {
                    start_whisper_job(app, true);
                }
                if is_running {
                    let msg = app.whisper.progress_msg.lock().unwrap().clone();
                    ui.label(egui::RichText::new(msg).size(10.5).color(theme::LIME));
                } else if let Some(ref err) = app.whisper.last_error {
                    ui.label(egui::RichText::new(err).size(10.5).color(egui::Color32::from_rgb(248, 113, 113)));
                } else {
                    let msg = app.whisper.progress_msg.lock().unwrap().clone();
                    if !msg.is_empty() {
                        ui.label(egui::RichText::new(msg).size(10.5).color(egui::Color32::from_rgb(248, 113, 113)));
                    }
                }
            });

        // ── 4. Story Builder ────────────────────────────────────
        section_heading(ui, "Story builder");
        let sb_nv = egui::Button::new(egui::RichText::new("⚡ Load Nvidia CEO Video (40s Short)").strong().color(theme::INK))
            .fill(theme::LIME)
            .corner_radius(CornerRadius::same(8))
            .min_size(egui::vec2(ui.available_width(), 28.0));
        if ui.add(sb_nv).clicked() {
            app.push_undo();
            let msg = load_nvidia_project_40(&mut app.prj, &mut app.assets);
            app.ph = 0.0;
            app.audio.sync_project(&app.prj, &app.assets);
            app.dirty = true;
            app.status_msg = msg;
        }
        ui.horizontal(|ui| {
            ui.label("Script text");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("✂ Split 1–3 words").clicked() {
                    let chunks = split_script_into_chunks(&app.sb.script, "1-3");
                    if !chunks.is_empty() {
                        app.sb.script = chunks.join("\n");
                        app.status_msg = format!("Formatted script into {} chunks.", chunks.len());
                    }
                }
            });
        });
        ui.add(
            egui::TextEdit::multiline(&mut app.sb.script)
                .desired_rows(6)
                .desired_width(ui.available_width()),
        );
        ui.label(egui::RichText::new("Start a line with # for a dark card. *stars* highlight in lime.").size(10.0).color(theme::MUTED));

        if ui.button(format!(
            "🖼 Pick photos or clips ({} selected)…",
            app.sb.media_paths.len()
        )).clicked() {
            if let Some(files) = rfd::FileDialog::new()
                .add_filter("Media", &["png", "jpg", "jpeg", "webp", "avif", "mp4", "mov"])
                .pick_files()
            {
                app.sb.media_paths = files;
            }
        }

        ui.columns(2, |cols| {
            cols[0].label(egui::RichText::new("Chunking").size(10.5));
            egui::ComboBox::from_id_salt("sb_chunk")
                .selected_text(match app.sb.chunk_mode.as_str() {
                    "3-5" => "3–5 words",
                    "line" => "As typed",
                    _ => "1–3 words",
                })
                .width(cols[0].available_width())
                .show_ui(&mut cols[0], |ui| {
                    ui.selectable_value(&mut app.sb.chunk_mode, "1-3".into(), "1 to 3 words (Shorts)");
                    ui.selectable_value(&mut app.sb.chunk_mode, "3-5".into(), "3 to 5 words");
                    ui.selectable_value(&mut app.sb.chunk_mode, "line".into(), "As typed (line by line)");
                });
            cols[1].label(egui::RichText::new("Duration").size(10.5));
            egui::ComboBox::from_id_salt("sb_dur")
                .selected_text(format!("Target: {}", app.sb.dur_mode))
                .width(cols[1].available_width())
                .show_ui(&mut cols[1], |ui| {
                    for (v, l) in [
                        ("40", "Target 40s (Nvidia Short)"),
                        ("60", "Target 60s (1 min)"),
                        ("30", "Target 30s"),
                        ("45", "Target 45s"),
                        ("auto", "Auto (~3s/photo)"),
                        ("2", "2.0s per photo"),
                        ("3", "3.0s per photo"),
                        ("4", "4.0s per photo"),
                        ("5", "5.0s per photo"),
                        ("custom", "Custom seconds..."),
                    ] {
                        ui.selectable_value(&mut app.sb.dur_mode, v.into(), l);
                    }
                });
        });
        if app.sb.dur_mode == "custom" {
            ui.horizontal(|ui| {
                ui.label("Custom duration (s):");
                ui.add(egui::DragValue::new(&mut app.sb.custom_dur).range(5.0..=300.0).speed(1.0));
            });
        }
        ui.columns(2, |cols| {
            cols[0].checkbox(&mut app.sb.upper, "UPPERCASE");
            cols[1].horizontal(|ui| {
                ui.label("Size:");
                ui.add(egui::DragValue::new(&mut app.sb.size).range(2.0..=20.0).speed(0.2));
            });
        });
        ui.columns(2, |cols| {
            cols[0].checkbox(&mut app.sb.ken_burns, "Ken Burns zoom");
            cols[1].horizontal(|ui| {
                ui.label("Darken %:");
                ui.add(egui::DragValue::new(&mut app.sb.dim_pct).range(0.0..=80.0).speed(2.0));
            });
        });
        ui.checkbox(&mut app.sb.add_bug, "Add Tech Unwind corner logo tag");

        let build_btn = egui::Button::new(egui::RichText::new("Build story on the timeline").strong().color(theme::INK))
            .fill(theme::LIME)
            .corner_radius(CornerRadius::same(16))
            .min_size(egui::vec2(ui.available_width(), 30.0));
        if ui.add(build_btn).clicked() {
            app.push_undo();
            match build_story_on_timeline(&mut app.prj, &mut app.assets, app.ph, &app.sb) {
                Ok((msg, _)) => {
                    app.audio.sync_project(&app.prj, &app.assets);
                    app.dirty = true;
                    app.status_msg = msg;
                }
                Err(e) => app.status_msg = e,
            }
        }

        // ── 5. Export Settings ──────────────────────────────────
        section_heading(ui, "Export");
        ui.label("Resolution");
        egui::ComboBox::from_id_salt("xres")
            .selected_text(if app.export_scale == 2 {
                "4K (2× project size)"
            } else {
                "Standard (1× project size)"
            })
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut app.export_scale, 1, "Standard (project size)");
                ui.selectable_value(&mut app.export_scale, 2, "4K (2× project size)");
            });
        ui.label("File type");
        egui::ComboBox::from_id_salt("xtype")
            .selected_text(app.export_format.label())
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut app.export_format, ExportFormat::Mp4WithAudio, ExportFormat::Mp4WithAudio.label());
                ui.selectable_value(&mut app.export_format, ExportFormat::Mp4SeparateWav, ExportFormat::Mp4SeparateWav.label());
                ui.selectable_value(&mut app.export_format, ExportFormat::PngZipAndWav, ExportFormat::PngZipAndWav.label());
            });
        if !app.has_ffmpeg && app.export_format != ExportFormat::PngZipAndWav {
            ui.label(egui::RichText::new("⚠ FFmpeg not found locally; PNG ZIP works natively, or download bundled release.").size(10.0).color(egui::Color32::from_rgb(255, 179, 71)));
        }
        ui.add_space(6.0);
        ui.label(egui::RichText::new("Keys: Space plays, S splits, Del removes, Cmd+Z undoes, Arrows step frame.").size(10.5).color(theme::MUTED));
    });
}

fn start_whisper_job(app: &mut EditorApp, script_only: bool) {
    // Resolve audio from selected file, timeline Track 3 audio, or default voiceover asset
    let audio_data = if let Some(ref ap) = app.whisper.audio_path {
        load_audio_file(ap).map(|a| (a, Some(ap.clone())))
    } else if let Some(c) = app.prj.clips.iter().find(|c| c.kind == ClipKind::Audio) {
        if let Some(aid) = c.asset_id {
            if let Some(a) = app.assets.audios.get(&aid) {
                Ok((a.clone(), c.media_path.as_ref().map(PathBuf::from)))
            } else {
                Err("Audio asset missing.".into())
            }
        } else {
            Err("Audio clip has no decoded buffer.".into())
        }
    } else if let Some(def_p) = resolve_resource_path("Audio/Generated Audio November 13, 2026 - 10_22PM.wav")
        .or_else(|| resolve_resource_path("Audio/Nvidia_CEO_Stepdown_40s.wav"))
    {
        load_audio_file(&def_p).map(|a| (a, Some(def_p)))
    } else {
        Err("Please choose an audio file or place audio on Track 3.".into())
    };

    let (audio, used_path) = match audio_data {
        Ok(ok) => ok,
        Err(e) => {
            app.whisper.last_error = Some(e.clone());
            app.status_msg = e;
            return;
        }
    };

    app.whisper.last_error = None;
    app.whisper.send_to_script_only = script_only;
    *app.whisper.running.lock().unwrap() = true;
    *app.whisper.progress_msg.lock().unwrap() = "Transcribing audio…".into();

    let engine = app.whisper.engine.clone();
    let model = app.whisper.model.clone();
    let api_key = app.whisper.api_key.clone();
    let prompt = app.whisper.prompt.clone();
    let running = Arc::clone(&app.whisper.running);
    let progress = Arc::clone(&app.whisper.progress_msg);
    let server_ready = Arc::clone(&app.whisper.server_ready);
    let pending = Arc::clone(&app.whisper.pending_result);

    std::thread::spawn(move || {
        let res = if engine == "api" {
            transcribe_openai_whisper(&audio, &api_key, &prompt)
        } else {
            if !check_local_whisper_status() {
                if let Ok(mut p) = progress.lock() {
                    *p = "Starting Local Whisper (:8765)…".into();
                }
                if let Err(e) = ensure_local_whisper_running() {
                    if let Ok(mut p) = pending.lock() {
                        *p = Some(Err(e));
                    }
                    if let Ok(mut r) = running.lock() {
                        *r = false;
                    }
                    return;
                }
            }
            if let Ok(mut g) = server_ready.lock() {
                *g = true;
            }
            if let Ok(mut p) = progress.lock() {
                *p = "Transcribing audio with Local Whisper…".into();
            }
            transcribe_local_whisper(&audio, &model, &prompt)
        };
        let mapped = res.map(|(chunks, script)| (chunks, script, used_path));
        if let Ok(mut p) = pending.lock() {
            *p = Some(mapped);
        }
        if let Ok(mut r) = running.lock() {
            *r = false;
        }
    });
}
