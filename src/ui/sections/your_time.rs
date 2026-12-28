//! Heartbeats, and where the hours went and will go.

use eframe::egui::{Color32, Sense, Ui, vec2};

use super::View;
use crate::ui::format::group_digits;
use crate::ui::gradient;
use crate::ui::theme::{HEART, SOFT, light, regular};
use crate::ui::time_table::{self, Unit};
use crate::ui::widgets::mixed;

pub fn show(ui: &mut Ui, view: &View) {
    let stats = view.stats;
    let beats = group_digits(stats.heartbeats as u64);
    gradient::text(ui, &beats, light(84.0), HEART.lerp_to_gamma(Color32::WHITE, 0.3), HEART);
    ui.horizontal(|ui| {
        pulse(ui, (stats.heartbeats.fract() / stats.beat_rate) as f32);
        mixed(ui, &[("heartbeats so far", regular(23.0), SOFT)]);
    });
    ui.add_space(40.0);

    time_table::show(ui, stats, view.reveal, Unit::Years);
}

/// A dot that jumps with each beat and settles before the next.
fn pulse(ui: &mut Ui, since_beat: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(24.0, 28.0), Sense::hover());
    let strength = (-since_beat * 5.0).exp();
    let center = rect.center() + vec2(-2.0, 2.0);
    ui.painter().circle_filled(center, 7.0 + 6.0 * strength, gradient::alpha(HEART, 0.3 * strength));
    ui.painter().circle_filled(center, 5.0 + 4.0 * strength, gradient::alpha(HEART, 0.55 + 0.45 * strength));
}
