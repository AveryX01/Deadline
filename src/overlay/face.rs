//! How the overlay looks: a pill for one readout, a rounded square for more.
//! The settings preview draws with this too, so the two always match.

use std::time::Duration;

use eframe::egui::{Color32, CornerRadius, Painter, Pos2, Rect, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};

use super::icons;
use super::readout::Readout;
use crate::life::Left;
use crate::ui::theme::{SOFT, TEXT, regular, semibold};
use crate::ui::widgets::Baseline;

pub const ROW: f32 = 30.0;
/// Above the first row and below the last. One row makes a 44 point pill.
pub const PADDING: f32 = 7.0;
const RADIUS: u8 = 22;
const LEFT: f32 = 20.0;
const ICON: f32 = 26.0;
/// The close button fits in here.
const RIGHT: f32 = 30.0;
const FILL: Color32 = Color32::from_rgb(17, 17, 23);
const BORDER: Color32 = Color32::from_rgb(58, 60, 78);

fn text(ui: &Ui, readout: Readout, left: &Left) -> Baseline {
    let unit = format!(" {} left", readout.unit());
    Baseline::new(ui, &[(&readout.value(left), semibold(19.0), TEXT), (&unit, regular(15.0), SOFT)])
}

pub fn row_width(ui: &Ui, readout: Readout, left: &Left) -> f32 {
    (LEFT + ICON + text(ui, readout, left).size.x + RIGHT).ceil()
}

pub fn size(ui: &Ui, readouts: &[Readout], left: &Left) -> Vec2 {
    let width = readouts.iter().map(|&r| row_width(ui, r, left)).fold(0.0, f32::max);
    vec2(width, readouts.len() as f32 * ROW + PADDING * 2.0)
}

/// The top left of a row.
pub fn row_corner(body: Rect, row: usize) -> Pos2 {
    pos2(body.left(), body.top() + PADDING + row as f32 * ROW)
}

pub fn paint_body(painter: &Painter, body: Rect) {
    let radius = CornerRadius::same(RADIUS.min((body.height() / 2.0) as u8));
    painter.rect(body.shrink(0.5), radius, FILL, Stroke::new(1.0, BORDER), StrokeKind::Inside);
}

pub fn paint_row(ui: &Ui, painter: &Painter, corner: Pos2, readout: Readout, left: &Left) {
    let middle = corner.y + ROW / 2.0;
    icons::paint(painter, readout, pos2(corner.x + LEFT + 8.0, middle), left);
    let text = text(ui, readout, left);
    // Digits sit low in their line, so lift them level with the icon.
    text.paint(painter, pos2(corner.x + LEFT + ICON, middle - text.size.y / 2.0 - 1.5));
}

/// How long until any of it looks different. `into_second` is how far the
/// clock is into the current second.
pub fn next_change(readouts: &[Readout], left: &Left, into_second: f64) -> Duration {
    let wait = |readout: &Readout| match readout {
        // Smooth during a beat, then asleep until the next.
        Readout::Heartbeats if icons::since_beat(left) < 0.6 => 0.033,
        Readout::Heartbeats => left.heartbeats.fract() / left.beat_rate,
        Readout::Seconds => 1.0 - into_second,
        _ => 5.0,
    };
    let soonest = readouts.iter().map(wait).fold(5.0, f64::min);
    Duration::from_secs_f64(soonest.max(0.0) + 0.004)
}
