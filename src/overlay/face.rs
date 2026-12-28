//! How the overlay looks: a pill for one readout, a rounded square for more.
//! The settings preview draws with this too, so the two always match.

use std::sync::Arc;
use std::time::Duration;

use eframe::egui::text::{LayoutJob, TextFormat, TextWrapping};
use eframe::egui::{Color32, CornerRadius, Galley, Painter, Pos2, Rect, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};

use super::icons;
use super::notes::MOST;
use super::readout::Readout;
use crate::life::Left;
use crate::ui::theme::{MUTED, SOFT, TEXT, regular, semibold};
use crate::ui::widgets::Baseline;

pub const ROW: f32 = 30.0;
/// Above the first row and below the last. One row makes a 44 point pill.
pub const PADDING: f32 = 7.0;
const RADIUS: u8 = 22;
const LEFT: f32 = 20.0;
const ICON: f32 = 26.0;
/// The close button fits in here.
const RIGHT: f32 = 30.0;
/// The part of a row that isn't text.
pub const AROUND: f32 = LEFT + ICON + RIGHT;
/// Longer notes end in "…".
pub const NOTE_WIDTH: f32 = 420.0;
const DONE: Color32 = Color32::from_rgb(64, 196, 146);
const FILL: Color32 = Color32::from_rgb(17, 17, 23);
const BORDER: Color32 = Color32::from_rgb(58, 60, 78);

fn text(ui: &Ui, readout: Readout, left: &Left) -> Baseline {
    let unit = format!(" {}{}", readout.unit(), left.of.left());
    Baseline::new(ui, &[(&readout.value(left), semibold(19.0), TEXT), (&unit, regular(15.0), SOFT)])
}

pub fn row_width(ui: &Ui, readout: Readout, left: &Left) -> f32 {
    (LEFT + ICON + text(ui, readout, left).size.x + RIGHT).ceil()
}

/// `notes` share one row, wide enough for the longest so the size stays put
/// when they take turns. None gets wider than `note_width`.
pub fn size(ui: &Ui, notes: &[String], note_width: f32, readouts: &[Readout], left: &Left) -> Vec2 {
    let notes = &notes[..notes.len().min(MOST)];
    let width_of = |note: &String| (AROUND + note_text(ui, note, note_width).size().x).ceil();
    let widths = readouts.iter().map(|&r| row_width(ui, r, left)).chain(notes.iter().map(width_of));
    let rows = readouts.len() + usize::from(!notes.is_empty());
    vec2(widths.fold(0.0, f32::max), rows as f32 * ROW + PADDING * 2.0)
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

fn note_text(ui: &Ui, note: &str, width: f32) -> Arc<Galley> {
    let mut job = LayoutJob::single_section(note.into(), TextFormat::simple(semibold(17.0), TEXT));
    job.wrap = TextWrapping::truncate_at_width(width);
    ui.painter().layout_job(job)
}

/// Where to click to tick off the note in a row.
pub fn tick_area(corner: Pos2) -> Rect {
    Rect::from_center_size(pos2(corner.x + LEFT + 8.0, corner.y + ROW / 2.0), vec2(26.0, 26.0))
}

/// A note, with a circle to tick it off.
pub struct Note<'a> {
    pub text: &'a str,
    pub width: f32,
    pub opacity: f32,
    pub done: bool,
    /// The mouse is on the circle.
    pub hovered: bool,
}

pub fn paint_note(ui: &Ui, painter: &Painter, corner: Pos2, note: &Note) {
    let circle = tick_area(corner).center();
    let ring = if note.done {
        DONE
    } else if note.hovered {
        TEXT
    } else {
        MUTED
    };
    if note.done {
        painter.circle_filled(circle, 7.5, DONE);
    } else {
        painter.circle_stroke(circle, 7.0, Stroke::new(1.6, ring));
    }
    if note.done || note.hovered {
        let check = [vec2(-3.2, 0.2), vec2(-1.0, 2.6), vec2(3.4, -2.4)].map(|p| circle + p);
        painter.line(check.to_vec(), Stroke::new(1.6, if note.done { FILL } else { TEXT }));
    }
    let text = note_text(ui, note.text, note.width);
    let place = pos2(corner.x + LEFT + ICON, circle.y - text.size().y / 2.0 - 1.0);
    let color = if note.done { MUTED } else { TEXT };
    let width = text.size().x;
    painter.galley_with_override_text_color(place, text, color.gamma_multiply(note.opacity));
    if note.done {
        painter.hline(place.x..=place.x + width, circle.y + 1.0, Stroke::new(1.3, MUTED));
    }
}

/// How long until any of it looks different. `into_second` is how far the
/// clock is into the current second.
pub fn next_change(readouts: &[Readout], left: &Left, into_second: f64) -> Duration {
    let wait = |readout: &Readout| match readout {
        // Smooth during a beat, then asleep until the next.
        Readout::Heartbeats if icons::since_beat(left) < 0.6 => 0.033,
        Readout::Heartbeats => left.heartbeats.fract() / left.beat_rate,
        Readout::Seconds => 1.0 - into_second,
        Readout::Minutes => (left.total_secs % 60) as f64 + 1.0 - into_second,
        _ => 5.0,
    };
    let soonest = readouts.iter().map(wait).fold(5.0, f64::min);
    Duration::from_secs_f64(soonest.max(0.0) + 0.004)
}
