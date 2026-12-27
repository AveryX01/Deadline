//! Every month of the lifespan as a square.

use eframe::egui::{Rect, Sense, Stroke, StrokeKind, Ui, vec2};

use super::View;
use crate::life::LIFESPAN_YEARS;
use crate::ui::format::group_digits;
use crate::ui::theme::{ACCENT, DIM, SOFT};
use crate::ui::widgets::{hero, instant_tip, note};

/// Four years to a row.
const COLUMNS: usize = 48;

pub fn show(ui: &mut Ui, view: &View) {
    let total = LIFESPAN_YEARS as usize * 12;
    let lived = ((view.stats.used * total as f64) as usize).min(total);
    hero(ui, &group_digits((total - lived) as u64), "months left, if you get the full 80 years", view.tint);
    ui.add_space(28.0);

    let step = ui.available_width() / COLUMNS as f32;
    let rows = total.div_ceil(COLUMNS);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), rows as f32 * step), Sense::hover());
    // Lived months fill in one after another as the section appears.
    let shown = (lived as f32 * view.reveal) as usize;
    for month in 0..total {
        let corner = rect.min + vec2((month % COLUMNS) as f32, (month / COLUMNS) as f32) * step;
        let square = Rect::from_min_size(corner, vec2(step, step)).shrink(step * 0.16);
        if month < shown {
            let color = view.tint.lerp_to_gamma(SOFT, month as f32 / lived.max(1) as f32);
            ui.painter().rect_filled(square, 1.0, color);
        } else if month == lived && view.reveal > 0.98 {
            ui.painter().rect_filled(square.expand(1.0), 1.0, ACCENT);
        } else {
            ui.painter().rect_stroke(square, 1.0, Stroke::new(1.0, DIM), StrokeKind::Inside);
        }
    }
    if let Some(at) = response.hover_pos() {
        let cell = ((at - rect.min) / step).floor();
        let month = (cell.y as usize * COLUMNS + (cell.x as usize).min(COLUMNS - 1)).min(total - 1);
        let square = Rect::from_min_size(rect.min + cell * step, vec2(step, step));
        ui.painter().rect_stroke(square, 1.0, Stroke::new(1.5, ACCENT), StrokeKind::Inside);
        let when = match month.cmp(&lived) {
            std::cmp::Ordering::Less => "spent",
            std::cmp::Ordering::Equal => "you are here",
            std::cmp::Ordering::Greater => "still yours",
        };
        instant_tip(&response, format!("Age {}, month {}: {when}", month / 12, month % 12 + 1));
    }
    ui.add_space(12.0);
    note(ui, "Each square is a month and each row is four years. The bright one is now.");
}
