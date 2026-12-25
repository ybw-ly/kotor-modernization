use crate::app::PatcherApp;
use eframe::{egui, NativeOptions};

mod app;
mod modules;

pub fn create_window_options() -> NativeOptions {
    let mut options = NativeOptions::default();
    options.viewport.inner_size = Some(egui::Vec2::new(500.0, 650.0));
    options.viewport.min_inner_size = Some(egui::Vec2::new(450.0, 600.0));
    options.viewport.max_inner_size = Some(egui::Vec2::new(600.0, 800.0));

    options.viewport.resizable = Some(true);
    options
}

fn main() -> eframe::Result<()> {
    // Configure logging
    env_logger::init();

    eframe::run_native(
        "KOTOR Resolution Patcher v0.2.0",
        create_window_options(),
        Box::new(|cc| {
            // Set dark theme
            cc.egui_ctx.set_visuals(egui::Visuals::dark());

            Ok(Box::new(PatcherApp::new()))
        }),
    )
}
