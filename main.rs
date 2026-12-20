mod app;
mod audio;
mod effects;
mod story;
mod windows;
use eframe::{egui, NativeOptions};
use app::TypeWriterApp;

fn main() -> eframe::Result<()> {
    let options = NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 600.0])
            .with_min_inner_size([640.0, 420.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Horror Story",
        options,
        Box::new(|cc| {
            TypeWriterApp::setup_custom_fonts(&cc.egui_ctx);
            Ok(Box::new(TypeWriterApp::default()))
        }),
    )
}