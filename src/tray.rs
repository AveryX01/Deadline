//! The tray icon, there for both the main window and the pill, and everything
//! else that can ask the app for something from outside its window.

use std::sync::mpsc::{self, Receiver, Sender};

use eframe::egui;
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::icon;
use crate::single::Instance;

pub enum Request {
    /// Show the main window.
    Open,
    Overlay,
    Quit,
}

pub struct Tray {
    requests: Receiver<Request>,
    /// Gone from the tray once dropped. `None` if Windows refused it.
    _icon: Option<TrayIcon>,
}

impl Tray {
    /// `is_pill` greys out "Show overlay", as it's already showing.
    pub fn new(ctx: &egui::Context, instance: Instance, is_pill: bool) -> Self {
        let (tx, requests) = mpsc::channel();
        // These arrive outside a frame, so pass them on and wake the app up.
        let send = |tx: Sender<Request>| {
            let ctx = ctx.clone();
            move |request| {
                let _ = tx.send(request);
                ctx.request_repaint();
            }
        };
        let again = send(tx.clone());
        instance.listen(move || again(Request::Open));
        let clicked = send(tx.clone());
        TrayIconEvent::set_event_handler(Some(move |event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                clicked(Request::Open);
            }
        }));
        Self { requests, _icon: icon(send(tx), is_pill) }
    }

    pub fn next(&self) -> Option<Request> {
        self.requests.try_recv().ok()
    }
}

fn icon(send: impl Fn(Request) + Send + Sync + 'static, is_pill: bool) -> Option<TrayIcon> {
    let open = MenuItem::new("Open Deadline", true, None);
    let overlay = MenuItem::new("Show overlay", !is_pill, None);
    let quit = MenuItem::new("Quit", true, None);
    let menu = Menu::with_items(&[&open, &overlay, &quit]).ok()?;
    let ids = [open, overlay, quit].map(|item| item.id().clone());
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        match ids.iter().position(|id| *id == event.id) {
            Some(0) => send(Request::Open),
            Some(1) => send(Request::Overlay),
            Some(2) => send(Request::Quit),
            _ => {}
        }
    }));
    TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_tooltip("Deadline")
        .with_icon(Icon::from_rgba(icon::rgba(32), 32, 32).ok()?)
        .build()
        .ok()
}
