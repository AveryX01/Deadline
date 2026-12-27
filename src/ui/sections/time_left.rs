//! The countdown, and all of life as two bars.

use eframe::egui::{Color32, RichText, Sense, Ui, vec2};

use super::View;
use crate::life::LIFESPAN_YEARS;
use crate::ui::format::{percent_fine, plural};
use crate::ui::theme::{ACCENT, SOFT, TEXT, light, regular};
use crate::ui::widgets::{instant_tip, mixed, note};
use crate::ui::{gradient, time_bar};

pub fn show(ui: &mut Ui, view: &View) {
    match &view.stats.left {
        Some(left) => {
            let (h, m, s) = (left.secs / 3600, left.secs / 60 % 60, left.secs % 60);
            let unit = if left.years == 1 { " year" } else { " years" };
            mixed(ui, &[(&left.years.to_string(), light(132.0), TEXT), (unit, light(44.0), SOFT)]);
            let days = format!("{}  ", plural(left.days, "day"));
            mixed(ui, &[(&days, light(32.0), SOFT), (&format!("{h:02}:{m:02}:{s:02}"), light(32.0), TEXT)]);
            ui.add_space(10.0);
            let awake = format!("You'll be awake for only {:.1} years of it.", left.ahead.awake());
            ui.label(RichText::new(awake).font(regular(21.0)));
        }
        None => {
            ui.label(RichText::new("Bonus time").font(light(92.0)));
            let line = format!("You've outlived the {LIFESPAN_YEARS}-year average. Every day from here is extra.");
            ui.label(RichText::new(line).font(regular(21.0)));
        }
    }
    ui.add_space(38.0);
    life_bar(ui, view);
    ui.add_space(26.0);
    time_bar::show(ui, view.stats, view.reveal);
    ui.add_space(14.0);
    time_bar::legend(ui);
}

fn life_bar(ui: &mut Ui, view: &View) {
    let used = view.stats.used;
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
    let mut filled = rect;
    filled.set_width(rect.width() * used as f32 * view.reveal);
    gradient::vertical(ui.painter(), rect, Color32::from_white_alpha(20), Color32::from_white_alpha(44));
    gradient::horizontal(ui.painter(), filled, view.tint, ACCENT);
    if let Some(at) = response.hover_pos() {
        let years = f64::from(LIFESPAN_YEARS);
        let text = if at.x < filled.right() {
            format!("{:.1} years used", used * years)
        } else {
            format!("{:.1} years remaining", (1.0 - used) * years)
        };
        instant_tip(&response, text);
    }
    note(ui, format!("{} of {LIFESPAN_YEARS} years used", percent_fine(used)));
}
