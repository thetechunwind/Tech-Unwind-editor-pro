#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod export;
mod media;
mod model;
mod render;
mod srt_whisper;
mod story_builder;
mod templates;
mod text;
mod ui;

use eframe::egui;
use ui::EditorApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Tech Unwind – Editor")
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([1024.0, 680.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };

    eframe::run_native(
        "Tech Unwind Editor",
        options,
        Box::new(|cc| {
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert(
                "archivo_ui".into(),
                egui::FontData::from_static(include_bytes!(
                    "../assets/fonts/Archivo_SemiExpanded-Regular.ttf"
                ))
                .into(),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "archivo_ui".into());
            cc.egui_ctx.set_fonts(fonts);
            Ok(Box::new(EditorApp::new(cc)))
        }),
    )
}
