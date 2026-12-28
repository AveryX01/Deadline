//! App state, and which screen is showing. How things look lives in `ui`.

use std::io;
use std::process::Child;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use chrono::{Datelike, Local, NaiveDate, Timelike};
use eframe::egui;

use crate::data::WorldData;
use crate::data::live::Feed;
use crate::handoff::{self, Place};
use crate::life::Stats;
use crate::overlay::Window;
use crate::settings::Settings;
use crate::single::Instance;
use crate::tray::{Request, Tray};
use crate::ui::birthday::{self, Form};
use crate::ui::customize::{self, Customize};
use crate::ui::help::Help;
use crate::ui::page::Page;
use crate::ui::sections::View;
use crate::ui::{consent, sidebar, theme};
use crate::update;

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
    /// Where this window was before any minimizing, so the pill can bring it back there.
    place: Option<Place>,
    minimized: bool,
    /// Always there outside of tests.
    tray: Option<Tray>,
    update_check: Option<Receiver<String>>,
    /// The tag of a release newer than this one.
    new_version: Option<String>,
    opened: Instant,
}

impl App {
    pub fn new(ctx: &egui::Context, section: usize, instance: Instance) -> Self {
        let tray = Some(Tray::new(ctx, instance, false));
        let settings = Settings::load();
        let page = Page::at(settings.mode, section);
        Self { page, tray, old_pill: Window::find(), ..Self::with_settings(ctx, settings) }
    }

    pub fn with_settings(ctx: &egui::Context, settings: Settings) -> Self {
        theme::apply(ctx);
        let mut app = Self {
            form: settings.dob.is_none().then(Form::default),
            page: Page::at(settings.mode, 0),
            settings,
            error: None,
            data: WorldData::built_in(),
            feed: Feed::off(),
            customize: None,
            help: Help::default(),
            pill: None,
            old_pill: None,
            place: None,
            minimized: false,
            tray: None,
            update_check: None,
            new_version: None,
            opened: Instant::now(),
        };
        app.go_online(ctx);
        app
    }

    /// Only if the user said yes; otherwise back to built-in figures.
    fn go_online(&mut self, ctx: &egui::Context) {
        if self.settings.live_data == Some(true) {
            let ctx = ctx.clone();
            let repaint = move || ctx.request_repaint();
            self.update_check = Some(update::check(repaint.clone()));
            self.feed = Feed::start(Local::now().year(), repaint);
        } else {
            self.update_check = None;
            self.feed = Feed::off();
            self.data = WorldData::built_in();
        }
    }

    fn set_live_data(&mut self, ctx: &egui::Context, on: bool) {
        let result = self.settings.set_live_data(on);
        self.note_save(result);
        self.go_online(ctx);
    }

    fn note_save(&mut self, result: io::Result<()>) {
        self.error = result.err().map(|e| format!("Couldn't save Deadline.txt: {e}"));
    }

    fn open_pill(&mut self) {
        if self.pill.is_some() {
            return;
        }
        let mut place = self.place;
        if let Some(place) = &mut place {
            place.section = self.page.active();
        }
        match handoff::start(true, place) {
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

    /// Minimizing opens the pill instead, once there's something for it to count.
    fn watch_minimize(&mut self, ctx: &egui::Context) {
        let was = self.minimized;
        self.minimized = ctx.input(|i| i.viewport().minimized) == Some(true);
        if !self.minimized {
            self.place = Place::of(ctx, self.page.active());
        } else if !was && self.settings.dob.is_some() {
            self.open_pill();
        }
        // It didn't open, so come back and say why.
        if self.minimized && self.settings.dob.is_some() && self.pill.is_none() {
            bring_back(ctx);
        }
    }

    fn answer_tray(&mut self, ctx: &egui::Context) {
        while let Some(request) = self.tray.as_ref().and_then(Tray::next) {
            match request {
                Request::Open => bring_back(ctx),
                Request::Overlay => self.open_pill(),
                Request::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            }
        }
    }

    fn show_birthday(&mut self, ui: &mut egui::Ui) {
        let Some(form) = &mut self.form else { return };
        match birthday::show(ui, form, self.settings.dob.is_some()) {
            Some(birthday::Action::Save(dob)) => {
                let result = self.settings.set_dob(dob);
                self.note_save(result);
                self.form = None;
                self.page = Page::at(self.settings.mode, 0);
            }
            Some(birthday::Action::Cancel) => self.form = None,
            None => {}
        }
    }

    fn show_main(&mut self, ui: &mut egui::Ui, dob: NaiveDate) {
        let state = sidebar::State {
            mode: self.settings.mode,
            active: self.customize.is_none().then(|| self.page.active()),
            live_data: self.settings.live_data == Some(true),
            status: self.feed.status(),
            error: self.error.as_deref(),
            new_version: self.new_version.as_deref(),
        };
        match sidebar::show(ui, &state) {
            Some(sidebar::Action::Jump(section)) => {
                if self.customize.take().is_some() {
                    self.page = Page::at(self.settings.mode, section);
                } else {
                    self.page.go_to(section, ui.input(|i| i.time));
                }
            }
            Some(sidebar::Action::Mode(mode)) => {
                let result = self.settings.set_mode(mode);
                self.note_save(result);
                self.page = Page::at(mode, 0);
                if self.customize.is_some() {
                    self.customize = Some(Customize::new(&self.settings));
                }
            }
            Some(sidebar::Action::LiveData(on)) => self.set_live_data(ui.ctx(), on),
            Some(sidebar::Action::Overlay) => self.open_pill(),
            Some(sidebar::Action::Customize) => {
                self.customize.get_or_insert_with(|| Customize::new(&self.settings));
            }
            Some(sidebar::Action::ChangeBirthday) => self.form = Some(Form::from_date(dob)),
            None => {}
        }

        let now = Local::now().naive_local();
        let mode = self.settings.mode;
        let stats = Stats::within(mode, dob, now);
        let period = mode.title(now.date());
        let view = View {
            stats: &stats,
            data: &self.data,
            period: &period,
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
                let result = self.settings.set_readouts(overlay);
                self.note_save(result);
            }
            Some(customize::Action::SaveNotes(notes)) => {
                let result = self.settings.set_notes(notes);
                self.note_save(result);
            }
            Some(customize::Action::SaveNoteSecs(secs)) => {
                let result = self.settings.set_note_secs(secs);
                self.note_save(result);
            }
            Some(customize::Action::Done) => {
                self.customize = None;
                self.page = Page::at(mode, self.page.active());
            }
            None => {}
        }

        // Sleep until the next second, or sooner if the visible section moves faster.
        let to_second = 1.0 - f64::from(now.nanosecond() % 1_000_000_000) / 1e9;
        let focused = ui.input(|i| i.focused);
        let wait = self.page.repaint_secs().filter(|_| focused).unwrap_or(1.0).min(to_second + 0.005);
        ui.ctx().request_repaint_after(Duration::from_secs_f64(wait));
    }
}

fn bring_back(ctx: &egui::Context) {
    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
}

impl eframe::App for App {
    /// Unlike `ui`, this also runs while minimized.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.answer_tray(ctx);
        self.watch_minimize(ctx);
        self.swap(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.feed.poll(&mut self.data);
        if let Some(tag) = self.update_check.as_ref().and_then(|check| check.try_recv().ok()) {
            self.new_version = Some(tag);
        }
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
