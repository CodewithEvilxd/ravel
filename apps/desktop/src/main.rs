#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agent;
mod app;
mod assets;
mod fonts;
mod graph;
mod icons;
mod markdown;
mod models;
mod storage;
mod theme;
mod workspace;

use app::RavelApp;
use eframe::egui::ViewportBuilder;

fn main() -> eframe::Result<()> {
    let mut viewport = ViewportBuilder::default()
        .with_title("Ravel")
        .with_inner_size([1380.0, 860.0])
        .with_min_inner_size([920.0, 580.0]);
    if let Some(icon) = assets::load_window_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let res = eframe::run_native(
        "Ravel",
        options,
        Box::new(|cc| Ok(Box::new(RavelApp::new(cc)))),
    );
    if let Err(ref e) = res {
        let _ = std::fs::write(
            std::env::temp_dir().join("ravel-desktop-error.log"),
            format!("Ravel Desktop error: {e:?}\n"),
        );
    }
    res
}
