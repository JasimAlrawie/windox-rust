#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod apps;
mod assets;
mod audio;
mod state;
mod theme;

use app::WindoxApp;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Windox")
        .with_inner_size([1280.0, 720.0])
        .with_min_inner_size([800.0, 500.0]);

    if let Some(icon) = assets::load_window_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Windox",
        options,
        Box::new(|cc| Ok(Box::new(WindoxApp::new(cc)))),
    )
}
