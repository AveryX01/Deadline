//! The "?" in the corner. Hovering shows where the numbers come from, for as
//! long as the mouse stays on it; clicking keeps it open until a click
//! elsewhere or Escape.

use eframe::egui::{
    Align2, Frame, Key, Popup, PopupCloseBehavior, Rect, RectAlign, RichText, Role, ScrollArea, Sense, Stroke, Ui, WidgetInfo,
    pos2, vec2,
};

use super::theme::{LINK, MUTED, PANEL, TEXT, regular, semibold};
use crate::data::WorldData;
use crate::sources;

const TITLE: &str = "Where the numbers come from";
const WIDTH: f32 = 380.0;

#[derive(Default)]
pub struct Help {
    pinned: bool,
    /// Where the open popup is, and the gap up to the "?".
    popup: Option<Rect>,
}

impl Help {
    /// Drawn in the top right corner of `area`.
    pub fn show(&mut self, ui: &mut Ui, area: Rect, data: &WorldData) {
        let rect = Rect::from_min_size(pos2(area.right() - 30.0, area.top()), vec2(30.0, 30.0));
        let icon = ui.interact(rect, ui.scope_id().with("help"), Sense::click());
        icon.widget_info(|| WidgetInfo::labeled(Role::Button, true, TITLE));
        if icon.clicked() {
            self.pinned = !self.pinned;
        }
        let color = if icon.hovered() || self.pinned { TEXT } else { MUTED };
        ui.painter().circle(rect.center(), 13.0, PANEL, Stroke::new(1.2, color));
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, "?", semibold(15.0), color);

        let on_popup = self.popup.is_some_and(|area| ui.input(|i| i.pointer.hover_pos().is_some_and(|p| area.contains(p))));
        let popup = Popup::from_response(&icon)
            .open(self.pinned || icon.hovered() || on_popup)
            .close_behavior(PopupCloseBehavior::IgnoreClicks)
            .align(RectAlign::BOTTOM_END)
            .width(WIDTH)
            .frame(Frame::popup(ui.style()).inner_margin(18))
            .show(|ui| {
                ui.set_width(WIDTH);
                ui.label(RichText::new(TITLE).font(semibold(17.0)));
                ScrollArea::vertical().max_height((area.height() - 120.0).max(200.0)).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    for (title, text) in sources::list(data) {
                        ui.add_space(9.0);
                        ui.label(RichText::new(title).font(semibold(14.0)));
                        linked(ui, &text);
                    }
                    ui.add_space(9.0);
                    ui.label(RichText::new("These are averages, not a prediction about you.").font(regular(14.0)));
                });
            });
        self.popup = popup.as_ref().map(|p| p.response.rect.with_min_y(rect.bottom()));
        let clicked_away = popup.is_some_and(|p| p.response.clicked_elsewhere()) && !icon.clicked();
        if clicked_away || ui.input(|i| i.key_pressed(Key::Escape)) {
            self.pinned = false;
            self.popup = None;
        }
    }
}

/// Small text where `[text](url)` is a link.
fn linked(ui: &mut Ui, text: &str) {
    let small = |text: &str, color| RichText::new(text).font(regular(14.0)).color(color);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.spacing_mut().interact_size.y = 0.0;
        let mut rest = text;
        while let Some((before, name, url, after)) = next_link(rest) {
            ui.label(small(before, MUTED));
            ui.hyperlink_to(small(name, LINK).underline(), url).on_hover_text(url);
            rest = after;
        }
        ui.label(small(rest, MUTED));
    });
}

/// Splits at the first link: the text before it, its name, its url, the text after.
fn next_link(text: &str) -> Option<(&str, &str, &str, &str)> {
    let (before, rest) = text.split_once('[')?;
    let (name, rest) = rest.split_once("](")?;
    let (url, after) = rest.split_once(')')?;
    Some((before, name, url, after))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_source_has_a_link() {
        for (title, text) in sources::list(&WorldData::built_in()) {
            let (mut rest, mut links) = (text.as_str(), 0);
            while let Some((_, name, url, after)) = next_link(rest) {
                assert!(!name.is_empty() && url.starts_with("https://") && !url.contains(' '), "{title}: {url}");
                (rest, links) = (after, links + 1);
            }
            assert!(links > 0 && !rest.contains("]("), "{title}: {rest}");
        }
    }
}
