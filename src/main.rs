// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod curl;
mod data;
mod handoff;
mod icon;
mod life;
mod overlay;
mod period;
mod settings;
mod single;
mod sources;
mod tray;
mod ui;
mod update;

use std::sync::Arc;

use eframe::egui;

fn main() -> eframe::Result {
    let has = |flag| std::env::args().any(|arg| arg == flag);
    let Some(instance) = single::claim(has(handoff::SWAP)) else { return Ok(()) };
    if has(handoff::OVERLAY) {
        return overlay::run(instance);
    }
    let place = handoff::Place::from_args();
    let window = egui::ViewportBuilder::default()
        .with_title("Deadline")
        .with_icon(Arc::new(egui::IconData { rgba: icon::rgba(64), width: 64, height: 64 }))
        .with_inner_size([1120.0, 760.0])
        .with_min_inner_size([860.0, 660.0]);
    let viewport = match place {
        Some(place) => place.apply(window),
        None => window,
    };
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    let section = place.map_or(0, |place| place.section);
    eframe::run_native("Deadline", options, Box::new(|cc| Ok(Box::new(app::App::new(&cc.egui_ctx, section, instance)))))
}
