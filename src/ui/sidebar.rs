//! The left panel: which section you're on, and settings at the bottom.

use eframe::egui::{
    Align2, Checkbox, CursorIcon, Frame, Margin, Panel, Rect, RichText, Role, Sense, Ui, WidgetInfo,
    pos2, vec2,
};

use super::sections::SECTIONS;
use super::theme::{ACCENT, ERROR, LINK, MUTED, SIDEBAR, SOFT, TEXT, regular, semibold};
use super::widgets::{note, quiet_button, secondary_button};
use crate::data::live::Status;
use crate::update;

const WIDTH: f32 = 216.0;
const ROW: f32 = 38.0;

pub struct State<'a> {
    /// `None` while customizing the overlay instead.
    pub active: Option<usize>,
    pub live_data: bool,
    pub status: Status,
    pub error: Option<&'a str>,
    pub new_version: Option<&'a str>,
}

pub enum Action {
    Jump(usize),
    LiveData(bool),
    ChangeBirthday,
    /// Swap to the floating pill.
    Overlay,
    Customize,
}

pub fn show(ui: &mut Ui, state: &State) -> Option<Action> {
    let mut action = None;
    let frame = Frame::NONE.fill(SIDEBAR).inner_margin(Margin { left: 0, right: 16, top: 24, bottom: 20 });
    Panel::left("sidebar").exact_size(WIDTH).resizable(false).show_separator_line(false).frame(frame).show(ui, |ui| {
        let inset = Frame::NONE.inner_margin(Margin { left: 24, ..Margin::ZERO });
        Panel::bottom("settings").resizable(false).show_separator_line(false).frame(inset).show(ui, |ui| {
            action = settings(ui, state);
        });
        ui.horizontal(|ui| {
            ui.add_space(24.0);
            ui.label(RichText::new("Deadline").font(semibold(20.0)));
            let version = RichText::new(update::current()).font(regular(13.0)).color(MUTED);
            ui.hyperlink_to(version, update::RELEASES).on_hover_text("See all versions on GitHub");
        });
        if let Some(tag) = state.new_version {
            ui.horizontal(|ui| {
                ui.add_space(24.0);
                let link = RichText::new(format!("{tag} is out, get it here")).font(regular(14.0)).color(LINK).underline();
                ui.hyperlink_to(link, update::page(tag));
            });
        }
        ui.add_space(24.0);
        if let Some(section) = nav(ui, state.active) {
            action = Some(Action::Jump(section));
        }
    });
    action
}

fn nav(ui: &mut Ui, active: Option<usize>) -> Option<usize> {
    let mut clicked = None;
    ui.spacing_mut().item_spacing.y = 0.0;
    let top = ui.cursor().top();
    for (i, section) in SECTIONS.iter().enumerate() {
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
        response.widget_info(|| WidgetInfo::selected(Role::Button, true, Some(i) == active, section.name));
        let color = if Some(i) == active {
            TEXT
        } else if response.hovered() {
            SOFT
        } else {
            MUTED
        };
        let font = if Some(i) == active { semibold(15.0) } else { regular(15.0) };
        ui.painter().text(pos2(rect.left() + 24.0, rect.center().y), Align2::LEFT_CENTER, section.name, font, color);
        if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            clicked = Some(i);
        }
    }
    let Some(active) = active else { return clicked };
    // The marker slides between rows.
    let row = ui.ctx().animate_value_with_time(ui.scope_id().with("marker"), active as f32, 0.2);
    let left = ui.min_rect().left();
    let marker = Rect::from_min_size(pos2(left, top + row * ROW + 9.0), vec2(3.0, ROW - 18.0));
    ui.painter().rect_filled(marker, 0.0, ACCENT);
    clicked
}

fn settings(ui: &mut Ui, state: &State) -> Option<Action> {
    let mut action = None;
    ui.spacing_mut().item_spacing.y = 6.0;
    if let Some(error) = state.error {
        ui.colored_label(ERROR, error);
    }
    if secondary_button(ui, "Overlay", ui.available_width()).clicked() {
        action = Some(Action::Overlay);
    }
    let customize = quiet_button(ui, "Customize overlay");
    if customize.clicked() {
        action = Some(Action::Customize);
    }
    ui.add_space(10.0);
    let mut on = state.live_data;
    if ui.add(Checkbox::new(&mut on, RichText::new("Live data").font(regular(14.0)).color(SOFT))).changed() {
        action = Some(Action::LiveData(on));
    }
    note(
        ui,
        match state.status {
            Status::Off => "Using built-in figures",
            Status::Loading => "Updating…",
            Status::Live => "Up to date",
            Status::Partial => "Partly updated",
            Status::Failed => "Couldn't connect, using built-in figures",
        },
    );
    ui.add_space(6.0);
    if quiet_button(ui, "Change birthday").clicked() {
        action = Some(Action::ChangeBirthday);
    }
    action
}
