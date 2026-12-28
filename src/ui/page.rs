//! The column of sections. Each fills the window, and scrolling always glides
//! to the next one instead of stopping part way.

use eframe::egui::{Color32, Pos2, Rect, Shape, Stroke, Ui, UiBuilder, pos2, vec2};

use super::sections::{SECTIONS, Section, View, sections};
use super::theme::MUTED;
use super::wheel::{self, Wheel};
use crate::period::Mode;

const COLUMN: f32 = 760.0;
const MIN_PADDING: f32 = 24.0;
const REVEAL_SECS: f32 = 0.9;
const GLIDE_SECS: f64 = 0.6;
/// The most any mode has.
const MOST: usize = SECTIONS.len();

#[derive(Default)]
pub struct Page {
    /// Never empty: always made with `at`.
    sections: &'static [Section],
    /// The section being shown, or on its way in.
    target: usize,
    /// Where the page is, in sections: 1.5 is halfway from the second to the third.
    position: f32,
    glide: Option<Glide>,
    wheel: Wheel,
    /// Content heights from the last frame, for centring.
    heights: [f32; MOST],
    /// When each section came into view. Cleared once it's gone, so it animates in again.
    entered: [Option<f64>; MOST],
}

struct Glide {
    from: f32,
    started: f64,
}

impl Page {
    /// Starts on a section, without gliding there.
    pub fn at(mode: Mode, section: usize) -> Self {
        let sections = sections(mode);
        let target = section.min(sections.len() - 1);
        Self { sections, target, position: target as f32, ..Self::default() }
    }

    pub fn active(&self) -> usize {
        self.target
    }

    /// How often the active section needs redrawing, if more than once a second.
    pub fn repaint_secs(&self) -> Option<f64> {
        self.sections[self.target].repaint_secs
    }

    fn last(&self) -> usize {
        self.sections.len() - 1
    }

    /// The current section's colour, blending while moving between two.
    pub fn tint(&self) -> Color32 {
        let from = (self.position.floor() as usize).min(self.last());
        self.sections[from].tint.lerp_to_gamma(self.sections[(from + 1).min(self.last())].tint, self.position.fract())
    }

    /// Glides to a section. `now` is egui's input time.
    pub fn go_to(&mut self, section: usize, now: f64) {
        if section != self.target {
            self.target = section;
            self.glide = Some(Glide { from: self.position, started: now });
        }
    }

    pub fn show(&mut self, ui: &mut Ui, view: &View) {
        let window = ui.available_rect_before_wrap();
        self.read_input(ui, window);
        self.advance(ui);
        ui.set_clip_rect(window);
        for i in 0..self.sections.len() {
            let top = window.top() + (i as f32 - self.position) * window.height();
            let place = Rect::from_min_size(pos2(window.left(), top), window.size());
            let visible = place.intersect(window).height();
            if visible <= 0.0 {
                self.entered[i] = None;
                continue;
            }
            if visible > window.height() * 0.35 {
                self.entered[i].get_or_insert(ui.input(|i| i.time));
            }
            self.section(ui, i, place, view);
        }
        if self.target < self.last() && self.glide.is_none() {
            more_below(ui, pos2(window.center().x, window.bottom() - 16.0));
        }
    }

    fn read_input(&mut self, ui: &Ui, window: Rect) {
        let now = ui.input(|i| i.time);
        // False while the pointer is over the side panel or the help popup.
        if ui.rect_contains_pointer(window) {
            let step = ui.input(|i| self.wheel.read(i, self.glide.is_some()));
            self.go_to(self.target.saturating_add_signed(step).min(self.last()), now);
        }
        if ui.memory(|m| m.focused().is_none())
            && let Some(section) = ui.input(|i| wheel::keys(i, self.target, self.last()))
        {
            self.go_to(section, now);
        }
    }

    fn advance(&mut self, ui: &Ui) {
        let target = self.target as f32;
        let Some(glide) = &self.glide else {
            self.position = target;
            return;
        };
        let t = ((ui.input(|i| i.time) - glide.started) / GLIDE_SECS).clamp(0.0, 1.0) as f32;
        let eased = if t < 0.5 { 4.0 * t.powi(3) } else { 1.0 - (2.0 - 2.0 * t).powi(3) / 2.0 };
        self.position = glide.from + (target - glide.from) * eased;
        if t >= 1.0 {
            self.position = target;
            self.glide = None;
        }
        ui.ctx().request_repaint();
    }

    fn section(&mut self, ui: &mut Ui, i: usize, place: Rect, view: &View) {
        let width = COLUMN.min(place.width() - 96.0);
        let padding = ((place.height() - self.heights[i]) / 2.0).max(MIN_PADDING);
        let corner = pos2(place.center().x - width / 2.0, place.top() + padding).round();
        let column = Rect::from_min_size(corner, vec2(width, f32::INFINITY));

        let since = self.entered[i].map_or(0.0, |entered| ui.input(|i| i.time) - entered);
        let linear = (since as f32 / REVEAL_SECS).min(1.0);
        if linear < 1.0 {
            ui.ctx().request_repaint();
        }
        let view = View { reveal: 1.0 - (1.0 - linear).powi(3), tint: self.sections[i].tint, ..*view };
        let mut content = ui.new_child(UiBuilder::new().id_salt(i).max_rect(column));
        content.set_width(width);
        content.multiply_opacity(view.reveal);
        content.spacing_mut().item_spacing.y = 6.0;
        (self.sections[i].show)(&mut content, &view);

        let height = content.min_rect().height();
        if (height - self.heights[i]).abs() > 0.5 {
            self.heights[i] = height;
            ui.ctx().request_repaint();
        }
    }
}

/// A small "v" hinting that there's another section.
fn more_below(ui: &Ui, center: Pos2) {
    let points = vec![center + vec2(-8.0, -4.0), center + vec2(0.0, 3.0), center + vec2(8.0, -4.0)];
    ui.painter().add(Shape::line(points, Stroke::new(1.5, MUTED)));
}
