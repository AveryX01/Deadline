//! Births and deaths since the app was opened, one dot each.

use eframe::egui::{Color32, Pos2, RichText, Sense, Stroke, Ui, vec2};

use super::View;
use crate::ui::format::group_digits;
use crate::ui::theme::{ACCENT, SOFT, light, regular};
use crate::ui::widgets::{hero, note};

const COLUMNS: usize = 60;
const ROWS: usize = 6;

pub fn show(ui: &mut Ui, view: &View) {
    let deaths = (view.open_secs * view.data.deaths_per_sec()) as u64;
    let births = (view.open_secs * view.data.births_per_sec()) as u64;
    hero(ui, &group_digits(deaths), "people have died since you opened this", view.tint);
    ui.add_space(20.0);
    dots(ui, deaths, view.tint, |ui, center, size, color| {
        ui.painter().circle_stroke(center, size, Stroke::new(1.2, color));
    });
    ui.add_space(34.0);
    ui.label(RichText::new(group_digits(births)).font(light(44.0)));
    ui.label(RichText::new("were born").font(regular(20.0)).color(SOFT));
    ui.add_space(14.0);
    dots(ui, births, view.tint, |ui, center, size, color| {
        ui.painter().circle_filled(center, size, color);
    });
    ui.add_space(24.0);
    note(ui, "One dot each, at the world's average pace.");
}

/// The newest dots, up to a full grid.
fn dots(ui: &mut Ui, count: u64, tint: Color32, draw: fn(&Ui, Pos2, f32, Color32)) {
    let step = ui.available_width() / COLUMNS as f32;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), step * ROWS as f32), Sense::hover());
    let capacity = COLUMNS * ROWS;
    let shown = (count as usize).min(capacity);
    for i in 0..capacity {
        let center = rect.min + vec2((i % COLUMNS) as f32 + 0.5, (i / COLUMNS) as f32 + 0.5) * step;
        if i < shown {
            let across = (i % COLUMNS) as f32 / COLUMNS as f32;
            draw(ui, center, step * 0.3, tint.lerp_to_gamma(ACCENT, across));
        } else {
            ui.painter().circle_filled(center, 1.0, Color32::from_white_alpha(40));
        }
    }
}
