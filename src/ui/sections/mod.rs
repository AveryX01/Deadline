//! The main page, one file per section. To add one, write its `show` and list
//! it in `SECTIONS`; the side panel follows.

mod ages;
mod everyone;
mod months;
mod odds;
mod right_now;
mod time_left;
mod your_time;

use eframe::egui::{Color32, Ui};

use crate::data::WorldData;
use crate::life::Stats;

/// What a section gets to draw from.
#[derive(Clone, Copy)]
pub struct View<'a> {
    pub stats: &'a Stats,
    pub data: &'a WorldData,
    /// Seconds since the app was opened.
    pub open_secs: f64,
    /// Runs from 0 to 1 each time the section comes into view.
    pub reveal: f32,
    /// The section's own colour.
    pub tint: Color32,
}

pub struct Section {
    /// Shown in the side panel.
    pub name: &'static str,
    /// How often it needs redrawing, if more than once a second.
    pub repaint_secs: Option<f64>,
    /// Lights the background and tints the big number.
    pub tint: Color32,
    pub show: fn(&mut Ui, &View),
}

pub const SECTIONS: [Section; 7] = [
    Section {
        name: "Time left",
        repaint_secs: None,
        tint: Color32::from_rgb(64, 104, 230),
        show: time_left::show,
    },
    Section {
        name: "Your time",
        repaint_secs: Some(0.04),
        tint: Color32::from_rgb(226, 44, 70),
        show: your_time::show,
    },
    Section {
        name: "Every month",
        repaint_secs: None,
        tint: Color32::from_rgb(134, 84, 232),
        show: months::show,
    },
    Section {
        name: "You and everyone else",
        repaint_secs: None,
        tint: Color32::from_rgb(22, 150, 160),
        show: everyone::show,
    },
    Section {
        name: "The odds",
        repaint_secs: None,
        tint: Color32::from_rgb(222, 120, 40),
        show: odds::show,
    },
    Section {
        name: "Everyone, by age",
        repaint_secs: None,
        tint: Color32::from_rgb(44, 156, 96),
        show: ages::show,
    },
    Section {
        name: "Right now",
        repaint_secs: Some(0.1),
        tint: Color32::from_rgb(206, 64, 168),
        show: right_now::show,
    },
];
