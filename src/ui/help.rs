//! The "?" in the corner. Hovering previews where the numbers come from;
//! clicking keeps it open until a click elsewhere or Escape.

use eframe::egui::{
    Align2, Frame, Key, Popup, PopupCloseBehavior, Rect, RectAlign, RichText, Role, ScrollArea, Sense, Stroke, Ui, WidgetInfo,
    pos2, vec2,
};

use super::theme::{MUTED, PANEL, TEXT, regular, semibold};
use super::widgets::note;
use crate::data::WorldData;
use crate::sources;

const TITLE: &str = "Where the numbers come from";
const WIDTH: f32 = 380.0;

#[derive(Default)]
pub struct Help {
    pinned: bool,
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

        let popup = Popup::from_response(&icon)
            .open(self.pinned || icon.hovered())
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
                        note(ui, text);
                    }
                    ui.add_space(9.0);
                    ui.label(RichText::new("These are averages, not a prediction about you.").font(regular(14.0)));
                });
            });
        let clicked_away = popup.is_some_and(|p| p.response.clicked_elsewhere()) && !icon.clicked();
        if clicked_away || ui.input(|i| i.key_pressed(Key::Escape)) {
            self.pinned = false;
        }
    }
}
