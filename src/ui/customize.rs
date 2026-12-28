//! Choosing what the overlay shows: a live preview on the left, everything
//! else on the right, and dragging between them.

use std::time::Duration;

use chrono::{Local, Timelike};
use eframe::egui::{
    Align, Align2, Color32, ComboBox, CursorIcon, Id, Key, LayerId, Layout, Margin, Order, Pos2, Rect, RichText, Role,
    ScrollArea, Sense, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};

use super::format::plural;
use super::theme::{MUTED, SOFT, TEXT, light, regular};
use super::widgets::{note, primary_button};
use crate::life::{Left, Stats};
use crate::overlay::face::{self, NOTE_WIDTH, Note, PADDING, ROW};
use crate::overlay::notes::MOST;
use crate::overlay::readout::{self, Readout};
use crate::overlay::{self, Spring, icons};
use crate::period::Mode;
use crate::settings::{self, Settings};

const COLUMN: f32 = 760.0;
const LIST: f32 = 200.0;
const GAP: f32 = 24.0;
/// The notes with their captions, above the preview.
const NOTES: f32 = 186.0;
const EDITOR: f32 = 116.0;
const TILE: f32 = 32.0;
const TILE_STEP: f32 = 38.0;
/// Title and note, captions, and the button.
const REST: f32 = 88.0 + 26.0 + 62.0;

/// Seconds each note can stay for.
const TURNS: [u64; 6] = [30, 60, 300, 600, 1800, 3600];

pub enum Action {
    Save(Vec<Readout>),
    SaveNotes(Vec<String>),
    SaveNoteSecs(u64),
    Done,
}

pub struct Customize {
    mode: Mode,
    /// The notes as they're being typed, one per line.
    typed: String,
    notes: Vec<String>,
    note_secs: u64,
    shown: Vec<Readout>,
    saved: Vec<Readout>,
    moving: Option<Moving>,
}

/// The one being dragged, or springing into place after.
struct Moving {
    readout: Readout,
    /// From its corner to where the mouse has hold of it. `None` once let go.
    grip: Option<Vec2>,
    spring: Spring,
}

impl Customize {
    pub fn new(settings: &Settings) -> Self {
        let shown = settings.readouts().to_vec();
        Self {
            mode: settings.mode,
            typed: settings.notes.join("\n"),
            notes: settings.notes.clone(),
            note_secs: settings.note_secs,
            saved: shown.clone(),
            shown,
            moving: None,
        }
    }

    pub fn show(&mut self, ui: &mut Ui, stats: &Stats) -> Option<Action> {
        let window = ui.available_rect_before_wrap();
        let width = COLUMN.min(window.width() - 96.0);
        let has_notes = self.mode != Mode::Life;
        let notes_height = if has_notes { NOTES } else { 0.0 };
        // Room for everything at once.
        let rows = readout::choices(self.mode).len() + usize::from(has_notes);
        let stage_height = rows as f32 * ROW + PADDING * 2.0 + if has_notes { 16.0 } else { 56.0 };
        let height = notes_height + stage_height + REST;
        let top = window.top() + ((window.height() - height) / 2.0).max(24.0);
        let column = Rect::from_min_size(pos2(window.center().x - width / 2.0, top).round(), vec2(width, height));
        let mut done = false;
        let mut content = ui.new_child(UiBuilder::new().max_rect(column));
        let ui = &mut content;

        ui.label(RichText::new("Customize overlay").font(light(40.0)));
        let Some(left) = &stats.left else {
            note(ui, "You're in bonus time, so there's nothing left to count down. The overlay says so too.");
            ui.add_space(20.0);
            done |= primary_button(ui, "Done").clicked();
            return (done || ui.input(|i| i.key_pressed(Key::Escape))).then_some(Action::Done);
        };
        let mut save = None;
        if has_notes {
            note(ui, "Your notes take turns on the overlay, one at a time. Click a note's circle there to tick it off.");
            let area = Rect::from_min_size(column.left_top() + vec2(0.0, 92.0), vec2(width, NOTES));
            save = ui.scope_builder(UiBuilder::new().max_rect(area), |ui| self.notes(ui)).inner;
        } else {
            note(ui, "Drag things in, out, or into a different order. You can also click to add or remove them.");
        }

        let stage = Rect::from_min_size(column.left_top() + vec2(0.0, 114.0 + notes_height), vec2(width - LIST - GAP, stage_height));
        let list = Rect::from_min_max(pos2(stage.right() + GAP, stage.top()), pos2(column.right(), stage.bottom()));
        for (area, caption) in [(stage, if has_notes { "Preview, drag to rearrange" } else { "Preview" }), (list, "Not shown")] {
            let corner = area.left_top() - vec2(0.0, 8.0);
            ui.painter().text(corner, Align2::LEFT_BOTTOM, caption, regular(14.0), MUTED);
        }
        let edge = Stroke::new(1.0, Color32::from_white_alpha(26));
        ui.painter().rect(stage, 10.0, Color32::from_white_alpha(9), edge, StrokeKind::Inside);

        self.drag(ui, stage, left);
        let body = Rect::from_center_size(stage.center(), face::size(ui, self.note_row(), note_width(stage), &self.shown, left));
        self.preview(ui, body, note_width(stage), left);
        self.list(ui, list, left);
        self.paint_moving(ui, body, list, left);

        let button = Rect::from_min_size(stage.left_bottom() + vec2(0.0, 20.0), vec2(120.0, 42.0));
        done |= ui.scope_builder(UiBuilder::new().max_rect(button), |ui| primary_button(ui, "Done").clicked()).inner;
        done |= ui.input(|i| i.key_pressed(Key::Escape));

        ui.ctx().request_repaint_after(self.next_change(left));
        let held = self.moving.as_ref().is_some_and(|m| m.grip.is_some());
        if !held && self.shown != self.saved {
            self.saved.clone_from(&self.shown);
            return Some(Action::Save(self.shown.clone()));
        }
        save.or(done.then_some(Action::Done))
    }

    /// The editor, and how long each note stays.
    fn notes(&mut self, ui: &mut Ui) -> Option<Action> {
        let mut save = None;
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.horizontal(|ui| {
            note(ui, "Notes, one per line");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().button_padding = vec2(10.0, 3.0);
                let picker = ComboBox::from_id_salt("note seconds").width(110.0).height(300.0).selected_text(duration(self.note_secs));
                let picker = picker.show_ui(ui, |ui| {
                    for secs in TURNS {
                        if ui.selectable_value(&mut self.note_secs, secs, duration(secs)).changed() {
                            save = Some(Action::SaveNoteSecs(secs));
                        }
                    }
                });
                picker.response.widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, "Switch notes every"));
                note(ui, "Switch every");
            });
        });
        ScrollArea::vertical().id_salt("notes").max_height(EDITOR).min_scrolled_height(EDITOR).show(ui, |ui| {
            let hint = RichText::new("Book the licence test\nGym after work on Monday\nSend one page of the draft").font(regular(15.0));
            let editor = TextEdit::multiline(&mut self.typed)
                .hint_text(hint)
                .font(regular(15.0))
                .desired_rows(5)
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(12, 7));
            let editor = ui.add_sized([ui.available_width(), EDITOR], editor);
            editor.widget_info(|| WidgetInfo::labeled(Role::MultilineTextInput, true, "Notes"));
        });
        note(ui, if self.notes.len() > MOST {
            "The first 5 take turns. The rest wait until you tick one off."
        } else {
            "Write the next step, not the goal: “Book the licence test”, not “Get my licence”."
        });
        let notes = settings::notes_from(&self.typed);
        if save.is_none() && notes != self.notes {
            self.notes.clone_from(&notes);
            save = Some(Action::SaveNotes(notes));
        }
        save
    }

    /// The notes sharing the overlay's first row, if this mode has them.
    fn note_row(&self) -> &[String] {
        if self.mode == Mode::Life { &[] } else { &self.notes }
    }

    /// Where a readout goes, below the note if there is one.
    fn corner(&self, body: Rect, i: usize) -> Pos2 {
        face::row_corner(body, i + usize::from(!self.note_row().is_empty()))
    }

    fn next_change(&self, left: &Left) -> Duration {
        let into_second = f64::from(Local::now().nanosecond() % 1_000_000_000) / 1e9;
        let readouts = face::next_change(&self.shown, left, into_second);
        overlay::notes::current(self.note_row(), self.note_secs).map_or(readouts, |turn| readouts.min(turn.next_change))
    }

    fn hidden(&self) -> impl Iterator<Item = Readout> {
        readout::choices(self.mode).iter().copied().filter(|readout| !self.shown.contains(readout))
    }

    fn is_moving(&self, readout: Readout) -> bool {
        self.moving.as_ref().is_some_and(|m| m.readout == readout)
    }

    /// Follows the mouse, making room in the preview as it goes.
    fn drag(&mut self, ui: &Ui, stage: Rect, left: &Left) {
        let Some(moving) = &mut self.moving else { return };
        let Some(grip) = moving.grip else { return };
        let (mouse, down) = ui.input(|i| (i.pointer.latest_pos(), i.pointer.primary_down()));
        let (Some(mouse), true) = (mouse, down) else {
            moving.grip = None;
            return;
        };
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        moving.spring.target = (mouse - grip).to_vec2();
        let readout = moving.readout;
        let over = stage.expand(12.0).contains(mouse);
        // The last one stays: an empty overlay would be no use.
        if !over && self.shown.len() == 1 {
            return;
        }
        self.shown.retain(|&r| r != readout);
        if over {
            let mut size = face::size(ui, self.note_row(), note_width(stage), &self.shown, left);
            size.y += ROW;
            let first = self.corner(Rect::from_center_size(stage.center(), size), 0);
            let row = (mouse.y - first.y) / ROW;
            self.shown.insert((row.max(0.0) as usize).min(self.shown.len()), readout);
        }
    }

    fn preview(&mut self, ui: &Ui, body: Rect, note_width: f32, left: &Left) {
        let ease = |name: &str, value: f32| ui.ctx().animate_value_with_time(Id::unique(("overlay", name)), value, 0.15);
        let eased = vec2(ease("width", body.width()), ease("height", body.height()));
        face::paint_body(ui.painter(), Rect::from_center_size(body.center(), eased));

        if let Some(turn) = overlay::notes::current(self.note_row(), self.note_secs) {
            let note = Note { text: turn.note, width: note_width, opacity: turn.opacity, done: false, hovered: false };
            face::paint_note(ui, ui.painter(), face::row_corner(body, 0), &note);
        }
        for (i, readout) in self.shown.clone().into_iter().enumerate() {
            let corner = self.corner(body, i);
            let row = Rect::from_min_size(corner, vec2(body.width(), ROW));
            let y = ui.ctx().animate_value_with_time(Id::unique((readout, "row")), corner.y, 0.15);
            if self.is_moving(readout) {
                ui.painter().rect_filled(row.shrink2(vec2(8.0, 2.0)), 8.0, Color32::from_white_alpha(12));
                continue;
            }
            let removable = self.shown.len() > 1;
            let action = if removable { "Remove" } else { "Only one shown:" };
            let clicked = self.handle(ui, row, readout, action);
            face::paint_row(ui, ui.painter(), pos2(corner.x, y), readout, left);
            if removable && self.moving.is_none() && ui.rect_contains_pointer(row) {
                let center = pos2(row.right() - 16.0, row.center().y);
                for slope in [vec2(3.5, 3.5), vec2(3.5, -3.5)] {
                    ui.painter().line_segment([center - slope, center + slope], Stroke::new(1.5, SOFT));
                }
            }
            if clicked && removable {
                self.shown.retain(|&r| r != readout);
                self.moving = Some(Moving::settling(readout, corner));
            }
        }
    }

    fn list(&mut self, ui: &Ui, list: Rect, left: &Left) {
        for (i, readout) in self.hidden().collect::<Vec<_>>().into_iter().enumerate() {
            let corner = tile_corner(list, i);
            let y = ui.ctx().animate_value_with_time(Id::unique((readout, "tile")), corner.y, 0.15);
            if self.is_moving(readout) {
                continue;
            }
            let tile = Rect::from_min_size(pos2(corner.x, y), vec2(list.width(), TILE));
            let clicked = self.handle(ui, tile, readout, "Add");
            let hovered = self.moving.is_none() && ui.rect_contains_pointer(tile);
            ui.painter().rect_filled(tile, 8.0, Color32::from_white_alpha(if hovered { 28 } else { 14 }));
            let middle = tile.center().y;
            icons::paint(ui.painter(), readout, pos2(tile.left() + 20.0, middle), left);
            let name = pos2(tile.left() + 38.0, middle);
            let color = if hovered { TEXT } else { SOFT };
            ui.painter().text(name, Align2::LEFT_CENTER, title(readout), regular(15.0), color);
            if clicked {
                self.shown.push(readout);
                self.moving = Some(Moving::settling(readout, corner));
            }
        }
    }

    /// Makes something draggable. True if it was clicked instead.
    fn handle(&mut self, ui: &Ui, rect: Rect, readout: Readout, action: &str) -> bool {
        let response = ui.interact(rect, Id::unique((readout, "handle")), Sense::click_and_drag());
        response.widget_info(|| {
            WidgetInfo::labeled(Role::Button, true, format!("{action} {}", readout.unit()))
        });
        if response.drag_started()
            && let Some(press) = ui.input(|i| i.pointer.press_origin())
        {
            let moving = Moving::settling(readout, rect.min);
            self.moving = Some(Moving { grip: Some(press - rect.min), ..moving });
            ui.ctx().request_repaint();
        }
        response.on_hover_cursor(CursorIcon::Grab).clicked()
    }

    fn paint_moving(&mut self, ui: &Ui, body: Rect, list: Rect, left: &Left) {
        let home = |readout| match self.shown.iter().position(|&r| r == readout) {
            Some(row) => self.corner(body, row),
            None => tile_corner(list, self.hidden().position(|r| r == readout).unwrap_or(0)),
        };
        let Some(moving) = &self.moving else { return };
        let (readout, home) = (moving.readout, home(moving.readout));
        let Some(moving) = &mut self.moving else { return };
        if moving.grip.is_none() {
            moving.spring.target = home.to_vec2();
        }
        moving.spring.step(ui.input(|i| i.stable_dt).min(0.05));
        let corner = moving.spring.position.to_pos2();
        let painter = ui.ctx().layer_painter(LayerId::new(Order::Foreground, Id::unique("moving readout")));
        let card = Rect::from_min_size(corner, vec2(face::row_width(ui, readout, left), ROW));
        face::paint_body(&painter, card);
        face::paint_row(ui, &painter, corner, readout, left);
        if moving.grip.is_none() && moving.spring.at_rest() {
            self.moving = None;
        }
        ui.ctx().request_repaint();
    }
}

impl Moving {
    /// Already let go, on its way from `corner` to where it belongs.
    fn settling(readout: Readout, corner: Pos2) -> Self {
        Self { readout, grip: None, spring: Spring::new(corner.to_vec2(), corner.to_vec2()) }
    }
}

/// As on the overlay, or less if the preview would stick out of a small window.
fn note_width(stage: Rect) -> f32 {
    NOTE_WIDTH.min(stage.width() - face::AROUND - 24.0)
}

fn tile_corner(list: Rect, i: usize) -> Pos2 {
    pos2(list.left(), list.top() + i as f32 * TILE_STEP)
}

/// 600 -> "10 minutes"
fn duration(secs: u64) -> String {
    match secs {
        3600 => "1 hour".into(),
        60.. if secs % 60 == 0 => plural(secs as i64 / 60, "minute"),
        _ => plural(secs as i64, "second"),
    }
}

/// "waking hours" -> "Waking hours"
fn title(readout: Readout) -> String {
    let unit = readout.unit();
    unit[..1].to_uppercase() + &unit[1..]
}
