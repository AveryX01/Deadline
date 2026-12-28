//! Small pieces shared by several screens.

use std::sync::Arc;

use eframe::egui::{Button, Color32, FontId, Galley, Painter, Pos2, Rect, Response, RichText, Sense, Tooltip, Ui, UiBuilder, Vec2, pos2, vec2};

use super::gradient;
use super::theme::{ACCENT, LINE, MUTED, SOFT, TEXT, light, regular, semibold};

/// Pieces of text in different sizes on one shared baseline.
pub struct Baseline {
    /// Each piece, how far in it starts, and how far down.
    pieces: Vec<(Arc<Galley>, Vec2)>,
    pub size: Vec2,
}

impl Baseline {
    pub fn new(ui: &Ui, parts: &[(&str, FontId, Color32)]) -> Self {
        let baseline = |galley: &Galley| galley.rows.first().and_then(|r| r.glyphs.first()).map_or(0.0, |g| g.pos.y);
        let galleys: Vec<_> = parts
            .iter()
            .map(|(text, font, color)| ui.painter().layout_no_wrap((*text).into(), font.clone(), *color))
            .collect();
        let line = galleys.iter().map(|g| baseline(g)).fold(0.0, f32::max);
        let below = galleys.iter().map(|g| g.size().y - baseline(g)).fold(0.0, f32::max);
        let mut x = 0.0;
        let place = |galley: Arc<Galley>| {
            let at = vec2(x, line - baseline(&galley));
            x += galley.size().x;
            (galley, at)
        };
        let pieces = galleys.into_iter().map(place).collect();
        Self { pieces, size: vec2(x, line + below) }
    }

    pub fn paint(&self, painter: &Painter, corner: Pos2) {
        for (galley, at) in &self.pieces {
            painter.galley(corner + *at, galley.clone(), TEXT);
        }
    }
}

pub fn mixed(ui: &mut Ui, parts: &[(&str, FontId, Color32)]) {
    let text = Baseline::new(ui, parts);
    let (rect, _) = ui.allocate_exact_size(text.size, Sense::hover());
    text.paint(ui.painter(), rect.min);
}

/// A section's opening line: one big number and the sentence it belongs to.
/// The number fades from white towards `tint`.
pub fn hero(ui: &mut Ui, value: &str, sentence: &str, tint: Color32) {
    gradient::text(ui, value, light(84.0), TEXT, TEXT.lerp_to_gamma(tint, 0.6));
    ui.label(RichText::new(sentence).font(regular(23.0)).color(SOFT));
}

pub fn note(ui: &mut Ui, text: impl Into<String>) {
    ui.label(RichText::new(text).font(regular(14.0)).color(MUTED));
}

/// A tooltip that follows the mouse with no delay. egui's own tooltips can lag
/// when moving straight from one to the next.
pub fn instant_tip(hovered: &Response, text: impl Into<String>) {
    if hovered.hovered() {
        Tooltip::for_widget(hovered).at_pointer().show(|ui| ui.label(text.into()));
    }
}

/// A big bar filling up as time runs out. Also returns the filled part.
pub fn progress_bar(ui: &mut Ui, used: f64, reveal: f32, tint: Color32) -> (Response, Rect) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
    let mut filled = rect;
    filled.set_width(rect.width() * used as f32 * reveal);
    gradient::vertical(ui.painter(), rect, Color32::from_white_alpha(20), Color32::from_white_alpha(44));
    gradient::horizontal(ui.painter(), filled, tint, ACCENT);
    (response, filled)
}

/// Side-by-side facts, each a value with a caption under it.
pub fn facts(ui: &mut Ui, facts: &[(String, String)]) {
    const GAP: f32 = 28.0;
    let width = (ui.available_width() - GAP * (facts.len() as f32 - 1.0)) / facts.len() as f32;
    let top = ui.cursor().left_top();
    let mut bottom = top.y;
    for (i, (value, caption)) in facts.iter().enumerate() {
        let left = top.x + i as f32 * (width + GAP);
        ui.painter().hline(left..=left + width, top.y, (1.0, LINE));
        let rect = Rect::from_min_size(pos2(left, top.y + 12.0), vec2(width, 200.0));
        let mut column = ui.new_child(UiBuilder::new().id_salt(i).max_rect(rect));
        column.spacing_mut().item_spacing.y = 2.0;
        column.label(RichText::new(value).font(semibold(21.0)));
        column.label(RichText::new(caption).font(regular(14.0)).color(MUTED));
        bottom = bottom.max(column.min_rect().bottom());
    }
    ui.allocate_exact_size(vec2(ui.available_width(), bottom - top.y), Sense::hover());
}

pub fn primary_button(ui: &mut Ui, text: &str) -> Response {
    ui.add(Button::new(RichText::new(text).font(semibold(16.0)).color(Color32::BLACK)).fill(ACCENT))
}

pub fn secondary_button(ui: &mut Ui, text: &str, width: f32) -> Response {
    let button = Button::new(RichText::new(text).font(semibold(14.0)))
        .fill(Color32::from_white_alpha(16))
        .stroke((1.0, Color32::from_white_alpha(40)));
    ui.add_sized([width, 36.0], button)
}

/// Text that acts like a button.
pub fn quiet_button(ui: &mut Ui, text: &str) -> Response {
    let button = Button::new(RichText::new(text).font(regular(14.0)).color(MUTED)).frame(false);
    let response = ui.add(button);
    if response.hovered() {
        let rect = response.rect;
        ui.painter().hline(rect.x_range(), rect.bottom(), (1.0, TEXT));
    }
    response
}
