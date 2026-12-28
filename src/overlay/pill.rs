//! What the pill shows, and dragging it around.

use std::process::Child;
use std::time::{Duration, Instant};

use chrono::{Local, Timelike};
use eframe::egui::{
    self, CursorIcon, Rect, Sense, Stroke, Ui, Vec2, ViewportCommand, pos2, vec2,
};

use winit::platform::windows::WindowExtWindows;

use super::face::{self, NOTE_WIDTH, Note, PADDING, ROW};
use super::notes;
use super::spring::Spring;
use super::window::{self, Window};
use crate::handoff::{self, Place};
use crate::life::Stats;
use crate::period::Mode;
use crate::settings::Settings;
use crate::single::Instance;
use crate::tray::{Request, Tray};
use crate::ui::theme::{self, MUTED, TEXT, semibold};
use crate::ui::widgets::Baseline;

/// Beside a plain message, shown when there's nothing to count.
const SIDE: f32 = 32.0;
/// Space above it when it first drops in.
const FROM_TOP: f32 = 28.0;
/// How often it checks the settings file and the clock.
const REFRESH: Duration = Duration::from_secs(5);
/// The longest it can stay covered by other windows.
const STAY_ON_TOP: Duration = Duration::from_secs(1);
/// A ticked note stays this long, in case it was a slip. Clicking again undoes it.
const UNDO: Duration = Duration::from_secs(3);

pub struct Pill {
    settings: Settings,
    checked: Instant,
    window: Option<Window>,
    size: Vec2,
    /// `None` until the first frame, when its size is known.
    spring: Option<Spring>,
    /// While dragging: from the window's corner to where the mouse took hold.
    grip: Option<Vec2>,
    last_step: Instant,
    /// The main window, once asked for. It closes the pill when it's up.
    main: Option<Child>,
    tray: Tray,
    /// A note just ticked off, and when.
    ticked: Option<(String, Instant)>,
}

impl Pill {
    pub fn new(cc: &eframe::CreationContext, instance: Instance) -> Self {
        theme::apply(&cc.egui_ctx);
        // egui gives borderless windows a square shadow, which also costs a row of pixels.
        if let Some(window) = cc.winit_window() {
            window.set_undecorated_shadow(false);
        }
        Self {
            settings: Settings::load(),
            checked: Instant::now(),
            window: Window::find(),
            size: Vec2::ZERO,
            spring: None,
            grip: None,
            last_step: Instant::now(),
            main: None,
            tray: Tray::new(&cc.egui_ctx, instance, true),
            ticked: None,
        }
    }

    /// Keeps the window as big as what's in it, and drops it in the first time.
    fn fit(&mut self, ui: &Ui, size: Vec2) {
        if size != self.size {
            self.size = size;
            ui.ctx().send_viewport_cmd(ViewportCommand::InnerSize(size));
        }
        if self.spring.is_none() {
            let scale = ui.ctx().pixels_per_point();
            let screen = window::screen();
            let left = screen.center().x - size.x * scale / 2.0;
            let above = vec2(left, screen.top() - size.y * scale);
            self.spring = Some(Spring::new(above, vec2(left, screen.top() + FROM_TOP * scale)));
            self.last_step = Instant::now();
        }
    }

    fn open_main(&mut self, ctx: &egui::Context) {
        if self.main.as_mut().is_some_and(|main| !handoff::has_quit(main)) {
            return;
        }
        // The main window reads the notes as it opens.
        self.remove_ticked();
        match handoff::start(false, Place::from_args()) {
            Ok(child) => {
                window::let_in_front(child.id());
                self.main = Some(child);
            }
            // Never leave a pill that can't be closed.
            Err(_) => ctx.send_viewport_cmd(ViewportCommand::Close),
        }
    }

    fn remove_ticked(&mut self) {
        let Some((note, _)) = self.ticked.take() else { return };
        self.settings.reload();
        let mut notes = self.settings.notes.clone();
        if let Some(at) = notes.iter().position(|n| *n == note) {
            notes.remove(at);
            // If it can't be saved, the note is simply back next time.
            let _ = self.settings.set_notes(notes);
        }
    }

    /// The note whose turn it is, or the one just ticked off.
    fn show_note(&mut self, ui: &Ui, pill: Rect) {
        let turn = notes::current(&self.settings.notes, self.settings.note_secs);
        let (text, opacity) = match (&self.ticked, turn) {
            (Some((note, _)), _) => (note.clone(), 1.0),
            (None, Some(turn)) => {
                ui.ctx().request_repaint_after(turn.next_change);
                (turn.note.to_owned(), turn.opacity)
            }
            (None, None) => return,
        };
        let corner = face::row_corner(pill, 0);
        // Senses drags too, like the close button.
        let circle = ui.interact(face::tick_area(corner), ui.scope_id().with("tick"), Sense::click_and_drag());
        let circle = circle.on_hover_cursor(CursorIcon::PointingHand);
        let (done, hovered) = (self.ticked.is_some(), circle.hovered());
        let note = Note { text: &text, width: NOTE_WIDTH, opacity, done, hovered };
        face::paint_note(ui, ui.painter(), corner, &note);
        if circle.clicked() {
            self.ticked = if done { None } else { Some((text, Instant::now())) };
            ui.ctx().request_repaint();
        }
    }

    fn drag(&mut self, ui: &Ui, held: bool) {
        let Some(spring) = &mut self.spring else { return };
        if held && let Some(mouse) = window::cursor() {
            let grip = *self.grip.get_or_insert(mouse - spring.position);
            spring.target = mouse - grip;
        } else {
            self.grip = None;
        }
        let now = Instant::now();
        // After a rest the last step is long ago, so start from a normal frame.
        let dt = (now - self.last_step).as_secs_f32().min(0.05);
        self.last_step = now;
        if !spring.at_rest() {
            spring.step(dt);
            if let Some(window) = self.window {
                window.move_to(spring.position);
            }
        }
        if held || !spring.at_rest() {
            ui.ctx().request_repaint();
        }
    }
}

impl eframe::App for Pill {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Some(request) = self.tray.next() {
            match request {
                Request::Open => self.open_main(ctx),
                Request::Overlay => {}
                Request::Quit => ctx.send_viewport_cmd(ViewportCommand::Close),
            }
        }
    }

    fn on_exit(&mut self) {
        self.remove_ticked();
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        if self.checked.elapsed() >= REFRESH {
            self.checked = Instant::now();
            self.settings.reload();
        }
        if self.ticked.as_ref().is_some_and(|(_, at)| at.elapsed() >= UNDO) {
            self.remove_ticked();
        }
        if let Some(window) = self.window {
            window.never_take_focus();
            window.stay_on_top();
            window.clear_backing();
        }
        let now = Local::now().naive_local();
        let mode = self.settings.mode;
        let left = self.settings.dob.map(|dob| Stats::within(mode, dob, now).left);
        let readouts = self.settings.readouts().to_vec();
        let notes = if mode == Mode::Life { &[] } else { self.settings.notes.as_slice() };
        let above = usize::from(!notes.is_empty());
        let message = if left.is_some() { "Bonus time" } else { "No birthday set" };
        let message = Baseline::new(ui, &[(message, semibold(19.0), TEXT)]);
        let size = match &left {
            Some(Some(left)) => face::size(ui, notes, NOTE_WIDTH, &readouts, left),
            _ => vec2((message.size.x + SIDE * 2.0).ceil(), ROW + PADDING * 2.0),
        };
        self.fit(ui, size);

        let rect = Rect::from_min_size(pos2(0.0, 0.0), self.size);
        let body = ui.interact(rect, ui.scope_id().with("pill"), Sense::drag());
        let held = body.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down());
        face::paint_body(ui.painter(), rect);
        if let Some(Some(left)) = &left {
            for (i, &readout) in readouts.iter().enumerate() {
                face::paint_row(ui, ui.painter(), face::row_corner(rect, above + i), readout, left);
            }
            if above > 0 {
                self.show_note(ui, rect);
            }
            let into_second = f64::from(now.nanosecond() % 1_000_000_000) / 1e9;
            ui.ctx().request_repaint_after(face::next_change(&readouts, left, into_second));
        } else {
            message.paint(ui.painter(), rect.center() - message.size / 2.0);
        }
        if ui.rect_contains_pointer(rect) && !held && close_button(ui, rect) {
            self.open_main(ui.ctx());
        }
        if held {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        }
        self.drag(ui, held);
        ui.ctx().request_repaint_after(STAY_ON_TOP);
    }
}

/// A small x at the end of the first row, only there while the mouse is over the pill.
fn close_button(ui: &Ui, pill: Rect) -> bool {
    let center = pos2(pill.right() - 16.0, pill.top() + PADDING + ROW / 2.0);
    let area = Rect::from_center_size(center, vec2(24.0, 24.0));
    // Senses drags too, or pressing it would also take hold of the pill behind it.
    let button = ui.interact(area, ui.scope_id().with("close"), Sense::click_and_drag());
    let button = button.on_hover_cursor(CursorIcon::PointingHand);
    let stroke = Stroke::new(1.5, if button.hovered() { TEXT } else { MUTED });
    for slope in [vec2(4.0, 4.0), vec2(4.0, -4.0)] {
        ui.painter().line_segment([center - slope, center + slope], stroke);
    }
    button.clicked()
}
