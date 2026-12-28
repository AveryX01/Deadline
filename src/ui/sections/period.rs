//! The whole page for a year or a quarter: what's left, how much is gone, and
//! where the hours go.

use eframe::egui::{RichText, Ui};

use super::View;
use crate::life::HOURS_PER_YEAR;
use crate::ui::format::{group_digits, percent_gone};
use crate::ui::theme::{SOFT, TEXT, light, regular};
use crate::ui::time_table::{self, Unit};
use crate::ui::widgets::{mixed, note, progress_bar};

pub fn show(ui: &mut Ui, view: &View) {
    let Some(left) = &view.stats.left else { return };
    let (h, m, s) = (left.secs / 3600, left.secs / 60 % 60, left.secs % 60);
    let unit = format!(" day{} left in {}", if left.days == 1 { "" } else { "s" }, view.period);
    mixed(ui, &[(&left.days.to_string(), light(108.0), TEXT), (&unit, light(38.0), SOFT)]);
    mixed(ui, &[("and ", light(32.0), SOFT), (&format!("{h:02}:{m:02}:{s:02}"), light(32.0), TEXT)]);
    ui.add_space(8.0);
    let free = group_digits((left.ahead.free * HOURS_PER_YEAR) as u64);
    ui.label(RichText::new(format!("Only about {free} hours of that is free time.")).font(regular(21.0)));
    ui.add_space(26.0);
    progress_bar(ui, view.stats.used, view.reveal, view.tint);
    note(ui, format!("{} of {} is gone", percent_gone(view.stats.used), view.period));
    ui.add_space(16.0);
    time_table::show(ui, view.stats, view.reveal, Unit::Hours);
}
