//! Colours, fonts and the overall look. Change these to restyle the app.

use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, Ui, vec2,
};

use super::gradient;
use crate::life::TimeUse;

/// Window background, top and bottom.
const BACKGROUND: [Color32; 2] = [Color32::from_rgb(12, 12, 16), Color32::from_rgb(20, 20, 27)];
/// See-through, so the background glow carries on behind it.
pub const SIDEBAR: Color32 = Color32::from_black_alpha(120);
pub const PANEL: Color32 = Color32::from_gray(26);
pub const FIELD: Color32 = Color32::from_gray(40);
pub const LINE: Color32 = Color32::from_gray(60);
/// Bars, dots and figures that aren't the point.
pub const DIM: Color32 = Color32::from_gray(58);
pub const ACCENT: Color32 = Color32::from_gray(235);
pub const TEXT: Color32 = Color32::from_gray(238);
pub const SOFT: Color32 = Color32::from_gray(190);
pub const MUTED: Color32 = Color32::from_gray(145);
pub const LINK: Color32 = Color32::from_rgb(100, 170, 255);
pub const HEART: Color32 = Color32::from_rgb(240, 52, 72);
pub const ERROR: Color32 = Color32::from_rgb(255, 120, 120);

/// A kind of time: its name, colour, and share of a stretch of life.
pub struct Kind {
    pub name: &'static str,
    pub color: Color32,
    pub years: fn(&TimeUse) -> f64,
}

/// In bar order. The colours and their order were checked for colour
/// blindness, so re-check before changing them.
pub const KINDS: [Kind; 5] = [
    Kind { name: "Asleep", color: Color32::from_rgb(57, 135, 229), years: |t| t.asleep },
    Kind { name: "Work and school", color: Color32::from_rgb(217, 89, 38), years: |t| t.work },
    Kind { name: "Chores, meals, travel", color: Color32::from_rgb(25, 158, 112), years: |t| t.upkeep },
    Kind { name: "Free time", color: Color32::from_rgb(201, 133, 0), years: |t| t.free },
    Kind { name: "Childhood", color: Color32::from_rgb(144, 133, 233), years: |t| t.childhood },
];

/// A spent (already used up) version of a colour.
pub fn faded(color: Color32) -> Color32 {
    PANEL.lerp_to_gamma(color, 0.42)
}

pub fn regular(size: f32) -> FontId {
    FontId::proportional(size)
}

/// Thin strokes, for very large text.
pub fn light(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("light".into()))
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

pub fn apply(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        style.interaction.selectable_labels = false;
        // Tooltips show at once, and keep up with a moving mouse.
        style.interaction.tooltip_delay = 0.0;
        style.interaction.show_tooltips_only_when_still = false;
        style.spacing.button_padding = vec2(16.0, 9.0);
        style.spacing.menu_margin = egui::Margin::same(8);
        for (kind, font) in &mut style.text_styles {
            font.size = match kind {
                egui::TextStyle::Small => 12.0,
                egui::TextStyle::Heading => 24.0,
                _ => 15.0,
            };
        }
        let v = &mut style.visuals;
        v.override_text_color = Some(TEXT);
        v.window_fill = Color32::from_gray(24);
        v.window_stroke = Stroke::new(1.0, LINE);
        v.text_edit_bg_color = Some(FIELD);
        v.selection.bg_fill = Color32::from_gray(85);
        v.selection.stroke = Stroke::new(1.0, ACCENT);
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            w.corner_radius = CornerRadius::same(6);
        }
        v.widgets.inactive.weak_bg_fill = FIELD;
    });
}

/// Segoe UI from Windows, with egui's own fonts as the fallback.
fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let fallback = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let dir = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_default()).join("Fonts");
    for (family, file) in [
        (FontFamily::Proportional, "segoeui.ttf"),
        (FontFamily::Name("light".into()), "segoeuil.ttf"),
        (FontFamily::Name("semibold".into()), "seguisb.ttf"),
    ] {
        let mut names = fallback.clone();
        if let Ok(bytes) = std::fs::read(dir.join(file)) {
            fonts.font_data.insert(file.into(), Arc::new(FontData::from_owned(bytes)));
            names.insert(0, file.into());
        }
        fonts.families.insert(family, names);
    }
    fonts
}

pub fn paint_background(ui: &Ui, tint: Color32) {
    gradient::background(ui, BACKGROUND[0], BACKGROUND[1], tint);
}
