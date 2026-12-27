//! The coloured bar of what life goes to, with "Spent" and "Remaining"
//! brackets underneath.

use eframe::egui::{Align2, Rect, Sense, Stroke, Ui, pos2, vec2};

use super::gradient;
use super::theme::{KINDS, MUTED, TEXT, faded, regular};
use super::widgets::instant_tip;
use crate::life::{Stats, TimeUse};

const HEIGHT: f32 = 26.0;
const GAP: f32 = 2.0;
/// Space between the two brackets.
const BRACKET_GAP: f32 = 8.0;

/// `reveal` runs from 0 to 1 as the bar grows into place.
pub fn show(ui: &mut Ui, stats: &Stats, reveal: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::hover());
    let ahead = stats.left.as_ref().map(|left| left.ahead).unwrap_or_default();
    let total = |time: &TimeUse| time.asleep + time.awake();
    let scale = rect.width() * reveal / (total(&stats.spent) + total(&ahead)) as f32;

    let mut x = rect.left();
    let mut ends = [rect.left(); 2];
    for (half, (time, when)) in [(stats.spent, "spent"), (ahead, "remaining")].iter().enumerate() {
        for kind in &KINDS {
            let years = (kind.years)(time);
            let width = years as f32 * scale;
            if width <= 0.0 {
                continue;
            }
            let segment = Rect::from_min_size(pos2(x, rect.top()), vec2(width, HEIGHT));
            x += width;
            let hover = ui.interact(segment, ui.scope_id().with((kind.name, when)), Sense::hover());
            let mut fill = segment;
            fill.max.x -= GAP.min(width / 2.0);
            let color = if half == 0 && !hover.hovered() { faded(kind.color) } else { kind.color };
            gradient::lit(ui.painter(), fill, color);
            instant_tip(&hover, format!("{}: {years:.1} years {when}", kind.name));
        }
        ends[half] = x;
    }
    brackets(ui, rect.left(), ends);
}

/// A `|____|` under each half, with its name below.
fn brackets(ui: &mut Ui, left: f32, [now, end]: [f32; 2]) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::hover());
    let (top, bottom) = (rect.top() + 2.0, rect.top() + 11.0);
    let mut label_from = f32::NEG_INFINITY;
    for (from, to, name, color) in [(left, now, "Spent", MUTED), (now + BRACKET_GAP / 2.0, end, "Remaining", TEXT)] {
        let to = to - if to < end { BRACKET_GAP / 2.0 } else { GAP };
        if to - from < 4.0 {
            continue;
        }
        let stroke = Stroke::new(1.5, color);
        ui.painter().line(vec![pos2(from, top), pos2(from, bottom), pos2(to, bottom), pos2(to, top)], stroke);
        // Centred under its bracket, but never cut off or on top of the other label.
        let galley = ui.painter().layout_no_wrap(name.into(), regular(14.0), color);
        let half = galley.size().x / 2.0;
        let center = ((from + to) / 2.0).max(rect.left() + half).max(label_from + half);
        let center = center.min(rect.right() - half);
        label_from = center + half + 12.0;
        ui.painter().text(pos2(center, bottom + 5.0), Align2::CENTER_TOP, name, regular(14.0), color);
    }
}

/// Colour names, on one line.
pub fn legend(ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 7.0;
        for kind in &KINDS {
            let (swatch, _) = ui.allocate_exact_size(vec2(11.0, 11.0), Sense::hover());
            ui.painter().rect_filled(swatch, 1.0, kind.color);
            super::widgets::note(ui, kind.name);
            ui.add_space(6.0);
        }
    });
}
