//! Where the hours went and will go, one row for each kind of time.

use eframe::egui::{Align2, Color32, Rect, Sense, Ui, pos2, vec2};

use super::format::group_digits;
use super::gradient;
use super::theme::{KINDS, MUTED, SOFT, TEXT, faded, regular, semibold};
use crate::life::{HOURS_PER_YEAR, Stats};

const ROW: f32 = 40.0;
const NAME_WIDTH: f32 = 180.0;
const NUMBER_WIDTH: f32 = 76.0;

#[derive(Clone, Copy)]
pub enum Unit {
    Years,
    Hours,
}

impl Unit {
    fn header(self) -> &'static str {
        match self {
            Self::Years => "Years spent",
            Self::Hours => "Hours spent",
        }
    }

    fn text(self, years: f64) -> String {
        match self {
            Self::Years => format!("{years:.1}"),
            Self::Hours => group_digits((years * HOURS_PER_YEAR) as u64),
        }
    }
}

pub fn show(ui: &mut Ui, stats: &Stats, reveal: f32, unit: Unit) {
    let ahead = stats.left.as_ref().map(|left| left.ahead).unwrap_or_default();
    header(ui, unit);
    let longest = KINDS.iter().map(|k| (k.years)(&stats.spent) + (k.years)(&ahead)).fold(0.0, f64::max);
    for kind in &KINDS {
        let (spent, ahead) = ((kind.years)(&stats.spent), (kind.years)(&ahead));
        // Childhood, in a year or quarter that has none of it.
        if spent + ahead <= 0.0 {
            continue;
        }
        let bar = row(ui, kind.name, [spent, ahead].map(|years| unit.text(years)), SOFT);
        let scale = bar.width() / longest as f32 * reveal;
        let middle = bar.left() + spent as f32 * scale;
        let end = middle + ahead as f32 * scale;
        let part = |from, to| Rect::from_min_max(pos2(from, bar.top()), pos2(to, bar.bottom()));
        gradient::lit(ui.painter(), part(bar.left(), middle), faded(kind.color));
        if ahead > 0.0 {
            gradient::lit(ui.painter(), part(middle + 2.0, end.max(middle + 2.0)), kind.color);
        }
    }
    row(ui, "All waking time", [stats.spent.awake(), ahead.awake()].map(|years| unit.text(years)), TEXT);
}

fn header(ui: &mut Ui, unit: Unit) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
    let y = rect.center().y;
    for (x, text) in [(rect.right() - NUMBER_WIDTH, unit.header()), (rect.right(), "Ahead")] {
        ui.painter().text(pos2(x, y), Align2::RIGHT_CENTER, text, regular(14.0), MUTED);
    }
}

/// Name on the left and numbers on the right; returns the space between for a bar.
fn row(ui: &mut Ui, name: &str, [spent, ahead]: [String; 2], color: Color32) -> Rect {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW - 6.0), Sense::hover());
    let y = rect.center().y;
    let painter = ui.painter();
    painter.text(pos2(rect.left(), y), Align2::LEFT_CENTER, name, regular(16.0), color);
    let spent_right = rect.right() - NUMBER_WIDTH;
    painter.text(pos2(spent_right, y), Align2::RIGHT_CENTER, spent, regular(17.0), MUTED);
    painter.text(pos2(rect.right(), y), Align2::RIGHT_CENTER, ahead, semibold(17.0), TEXT);
    Rect::from_min_max(pos2(rect.left() + NAME_WIDTH, y - 9.0), pos2(spent_right - NUMBER_WIDTH, y + 9.0))
}
