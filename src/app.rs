//! App state, and which screen is showing. How things look lives in `ui`.

use std::io;
use std::process::Child;
use std::time::{Duration, Instant};

use chrono::{Datelike, Local, NaiveDate, Timelike};
use eframe::egui;

use crate::data::WorldData;
use crate::data::live::Feed;
use crate::handoff::{self, Place};
use crate::life::Stats;
use crate::overlay::Window;
use crate::settings::Settings;
use crate::ui::birthday::{self, Form};
use crate::ui::customize::{self, Customize};
use crate::ui::help::Help;
use crate::ui::page::Page;
use crate::ui::sections::{SECTIONS, View};
use crate::ui::{consent, sidebar, theme};

pub struct App {
    settings: Settings,
    error: Option<String>,
    data: WorldData,
    feed: Feed,
    /// Open on first launch and when changing the date.
    form: Option<Form>,
    page: Page,
    /// Open while choosing what the overlay shows, in place of the page.
    customize: Option<Customize>,
    help: Help,
    /// The pill, once started. This window closes when it's up.
    pill: Option<Child>,
    /// A pill that was open when this window started, to be closed.
    old_pill: Option<Window>,
    opened: Instant,
}

impl App {
    pub fn new(ctx: &egui::Context, section: usize) -> Self {
        let page = Page::at(section);
        Self { page, old_pill: Window::find(), ..Self::with_settings(ctx, Settings::load()) }
    }

    pub fn with_settings(ctx: &egui::Context, settings: Settings) -> Self {
        theme::apply(ctx);
        let mut app = Self {
            form: settings.dob.is_none().then(Form::default),
            settings,
            error: None,
            data: WorldData::built_in(),
            feed: Feed::off(),
            page: Page::default(),
            customize: None,
            help: Help::default(),
            pill: None,
            old_pill: None,
            opened: Instant::now(),
        };
        app.restart_feed(ctx);
        app
    }

    /// Goes online only if the user said yes; otherwise back to built-in figures.
    fn restart_feed(&mut self, ctx: &egui::Context) {
        if self.settings.live_data == Some(true) {
            let ctx = ctx.clone();
            self.feed = Feed::start(Local::now().year(), move || ctx.request_repaint());
        } else {
            self.feed = Feed::off();
            self.data = WorldData::built_in();
        }
    }

    fn set_live_data(&mut self, ctx: &egui::Context, on: bool) {
        let result = self.settings.set_live_data(on);
        self.note_save(result);
        self.restart_feed(ctx);
    }

    fn note_save(&mut self, result: io::Result<()>) {
        self.error = result.err().map(|e| format!("Couldn't save Deadline.txt: {e}"));
    }

    fn open_pill(&mut self, ctx: &egui::Context) {
        if self.pill.is_some() {
            return;
        }
        match handoff::start(true, Place::of(ctx, self.page.active())) {
            Ok(child) => (self.pill, self.error) = (Some(child), None),
            Err(e) => self.error = Some(format!("Couldn't open the overlay: {e}")),
        }
    }

    /// Finishes a swap in either direction, only once the new window can be
    /// seen, so there's never a moment with neither.
    fn swap(&mut self, ctx: &egui::Context) {
        // This window only shows after its first frame, so the pill goes on the second.
        if ctx.cumulative_frame_nr() == 0 {
            ctx.request_repaint();
        } else if let Some(pill) = self.old_pill.take() {
            pill.close();
        }
        let Some(child) = &mut self.pill else { return };
        if Window::find().is_some_and(Window::is_visible) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if handoff::has_quit(child) {
            self.pill = None;
            self.error = Some("The overlay closed before it could open".into());
        }
        ctx.request_repaint_after(Duration::from_millis(15));
    }

    fn show_birthday(&mut self, ui: &mut egui::Ui) {
        let Some(form) = &mut self.form else { return };
        match birthday::show(ui, form, self.settings.dob.is_some()) {
            Some(birthday::Action::Save(dob)) => {
                let result = self.settings.set_dob(dob);
                self.note_save(result);
                self.form = None;
                self.page = Page::default();
            }
            Some(birthday::Action::Cancel) => self.form = None,
            None => {}
        }
    }

    fn show_main(&mut self, ui: &mut egui::Ui, dob: NaiveDate) {
        let state = sidebar::State {
            active: self.customize.is_none().then(|| self.page.active()),
            live_data: self.settings.live_data == Some(true),
            status: self.feed.status(),
            error: self.error.as_deref(),
        };
        match sidebar::show(ui, &state) {
            Some(sidebar::Action::Jump(section)) => {
                if self.customize.take().is_some() {
                    self.page = Page::at(section);
                } else {
                    self.page.go_to(section, ui.input(|i| i.time));
                }
            }
            Some(sidebar::Action::LiveData(on)) => self.set_live_data(ui.ctx(), on),
            Some(sidebar::Action::Overlay) => self.open_pill(ui.ctx()),
            Some(sidebar::Action::Customize) => {
                self.customize.get_or_insert_with(|| Customize::new(&self.settings.overlay));
            }
            Some(sidebar::Action::ChangeBirthday) => self.form = Some(Form::from_date(dob)),
            None => {}
        }

        let now = Local::now().naive_local();
        let stats = Stats::new(dob, now);
        let view = View {
            stats: &stats,
            data: &self.data,
            open_secs: self.opened.elapsed().as_secs_f64(),
            reveal: 0.0,
            tint: self.page.tint(),
        };
        let mut action = None;
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| {
            let area = ui.max_rect().shrink(20.0);
            match &mut self.customize {
                Some(customize) => action = customize.show(ui, &stats),
                None => self.page.show(ui, &view),
            }
            self.help.show(ui, area, &self.data);
        });
        match action {
            Some(customize::Action::Save(overlay)) => {
                let result = self.settings.set_overlay(overlay);
                self.note_save(result);
            }
            Some(customize::Action::Done) => {
                self.customize = None;
                self.page = Page::at(self.page.active());
            }
            None => {}
        }

        // Sleep until the next second, or sooner if the visible section moves faster.
        let to_second = 1.0 - f64::from(now.nanosecond() % 1_000_000_000) / 1e9;
        let focused = ui.input(|i| i.focused);
        let wait = SECTIONS[self.page.active()].repaint_secs.filter(|_| focused).unwrap_or(1.0).min(to_second + 0.005);
        ui.ctx().request_repaint_after(Duration::from_secs_f64(wait));
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.swap(ui.ctx());
        self.feed.poll(&mut self.data);
        theme::paint_background(ui, self.page.tint());
        match (self.settings.dob, self.settings.live_data) {
            (Some(dob), Some(_)) if self.form.is_none() => self.show_main(ui, dob),
            (Some(_), None) if self.form.is_none() => {
                if let Some(on) = consent::show(ui) {
                    self.set_live_data(ui.ctx(), on);
                }
            }
            _ => self.show_birthday(ui),
        }
    }
}
