//! The floating pill, which takes the main window's place (see `handoff`).

pub mod face;
pub mod icons;
pub mod notes;
mod pill;
pub mod readout;
mod spring;
mod window;

use std::sync::Arc;

use eframe::egui::{IconData, ViewportBuilder};

pub use spring::Spring;
pub use window::Window;

use crate::icon;
use crate::single::Instance;

/// Also how the main window finds it.
const TITLE: &str = "Deadline overlay";

pub fn run(instance: Instance) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title(TITLE)
            .with_icon(Arc::new(IconData { rgba: icon::rgba(64), width: 64, height: 64 }))
            .with_inner_size([240.0, 44.0])
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_active(false)
            .with_taskbar(false)
            .with_resizable(false),
        ..Default::default()
    };
    eframe::run_native(TITLE, options, Box::new(|cc| Ok(Box::new(pill::Pill::new(cc, instance)))))
}
