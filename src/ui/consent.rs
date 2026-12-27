//! Asks, once, whether the app may go online.

use eframe::egui::{RichText, Ui, vec2};

use super::theme::{SOFT, light, regular};
use super::widgets::{note, primary_button, quiet_button};

/// The user's answer, on the frame they give it.
pub fn show(ui: &mut Ui) -> Option<bool> {
    let mut answer = None;
    ui.add_space(ui.available_height() * 0.24);
    ui.vertical_centered(|ui| {
        ui.label(RichText::new("Use live WHO data?").font(light(46.0)));
        ui.add_space(8.0);
        ui.allocate_ui(vec2(520.0, 0.0), |ui| {
            ui.label(
                RichText::new(
                    "Deadline can fetch the newest world and Canadian figures from the WHO and World Bank each time \
                     it opens, and ask GitHub if there's a newer version. Without it, you'll see the figures it came with.",
                )
                .font(regular(17.0))
                .color(SOFT),
            );
            ui.add_space(8.0);
            note(ui, "Your birthday is never sent. Like any website, they can see your IP address.");
        });
        ui.add_space(26.0);
        if primary_button(ui, "Use live data").clicked() {
            answer = Some(true);
        }
        ui.add_space(8.0);
        if quiet_button(ui, "Stay offline").clicked() {
            answer = Some(false);
        }
        ui.add_space(18.0);
        note(ui, "You can switch this any time from the side panel.");
    });
    answer
}
