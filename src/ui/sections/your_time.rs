//! Heartbeats, and where the hours went and will go.

use eframe::egui::{Align2, Color32, Rect, Sense, Ui, pos2, vec2};

use super::View;
use crate::ui::format::group_digits;
use crate::ui::gradient;
use crate::ui::theme::{HEART, KINDS, MUTED, SOFT, TEXT, faded, light, regular, semibold};
use crate::ui::widgets::mixed;

const ROW: f32 = 40.0;
const NAME_WIDTH: f32 = 180.0;
const NUMBER_WIDTH: f32 = 76.0;

pub fn show(ui: &mut Ui, view: &View) {
    let stats = view.stats;
    let beats = group_digits(stats.heartbeats as u64);
    gradient::text(ui, &beats, light(84.0), HEART.lerp_to_gamma(Color32::WHITE, 0.3), HEART);
    ui.horizontal(|ui| {
        pulse(ui, (stats.heartbeats.fract() / stats.beat_rate) as f32);
        mixed(ui, &[("heartbeats so far", regular(23.0), SOFT)]);
    });
    ui.add_space(40.0);

    let ahead = stats.left.as_ref().map(|left| left.ahead).unwrap_or_default();
    header(ui);
    let longest = KINDS.iter().map(|k| (k.years)(&stats.spent) + (k.years)(&ahead)).fold(0.0, f64::max);
    for kind in &KINDS {
        let (spent, ahead) = ((kind.years)(&stats.spent), (kind.years)(&ahead));
        let bar = row(ui, kind.name, spent, ahead, SOFT);
        let scale = bar.width() / longest as f32 * view.reveal;
        let middle = bar.left() + spent as f32 * scale;
        let end = middle + ahead as f32 * scale;
        let part = |from, to| Rect::from_min_max(pos2(from, bar.top()), pos2(to, bar.bottom()));
        gradient::lit(ui.painter(), part(bar.left(), middle), faded(kind.color));
        if ahead > 0.0 {
            gradient::lit(ui.painter(), part(middle + 2.0, end.max(middle + 2.0)), kind.color);
        }
    }
    row(ui, "All waking time", stats.spent.awake(), ahead.awake(), TEXT);
}

/// A dot that jumps with each beat and settles before the next.
fn pulse(ui: &mut Ui, since_beat: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(24.0, 28.0), Sense::hover());
    let strength = (-since_beat * 5.0).exp();
    let center = rect.center() + vec2(-2.0, 2.0);
    ui.painter().circle_filled(center, 7.0 + 6.0 * strength, gradient::alpha(HEART, 0.3 * strength));
    ui.painter().circle_filled(center, 5.0 + 4.0 * strength, gradient::alpha(HEART, 0.55 + 0.45 * strength));
}

fn header(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
    let y = rect.center().y;
    for (x, text) in [(rect.right() - NUMBER_WIDTH, "Years spent"), (rect.right(), "Ahead")] {
        ui.painter().text(pos2(x, y), Align2::RIGHT_CENTER, text, regular(14.0), MUTED);
    }
}

/// Name on the left and numbers on the right; returns the space between for a bar.
fn row(ui: &mut Ui, name: &str, spent: f64, ahead: f64, color: Color32) -> Rect {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW - 6.0), Sense::hover());
    let y = rect.center().y;
    let painter = ui.painter();
    painter.text(pos2(rect.left(), y), Align2::LEFT_CENTER, name, regular(16.0), color);
    let spent_right = rect.right() - NUMBER_WIDTH;
    painter.text(pos2(spent_right, y), Align2::RIGHT_CENTER, format!("{spent:.1}"), regular(17.0), MUTED);
    painter.text(pos2(rect.right(), y), Align2::RIGHT_CENTER, format!("{ahead:.1}"), semibold(17.0), TEXT);
    Rect::from_min_max(pos2(rect.left() + NAME_WIDTH, y - 9.0), pos2(spent_right - NUMBER_WIDTH, y + 9.0))
}
