//! How many people make it to each age.

use eframe::egui::{Align2, Color32, Pos2, Rect, Sense, Stroke, Ui, pos2, vec2};

use super::View;
use crate::data::survival::Survival;
use crate::life::LIFESPAN_YEARS;
use crate::ui::format::{percent, percent_fine};
use crate::ui::gradient;
use crate::ui::theme::{ACCENT, LINE, MUTED, SOFT, TEXT, regular, semibold};
use crate::ui::widgets::{facts, hero, instant_tip, note};

const MAX_AGE: f64 = 100.0;
const WORLD_COLOR: Color32 = MUTED;

pub fn show(ui: &mut Ui, view: &View) {
    let (world, canada) = (&view.data.world.survival, &view.data.canada.survival);
    let age = view.stats.age;
    hero(ui, &percent_fine(1.0 - world.reach(age)), "of people die before reaching your age", view.tint);
    ui.add_space(30.0);
    chart(ui, world, canada, age, view);
    note(ui, "How many of 100 newborns would still be alive at each age, at today's death rates.");
    ui.add_space(28.0);

    let mut list = vec![(percent_fine(1.0 - canada.reach(age)), "of Canadians die before your age".into())];
    let target = f64::from(LIFESPAN_YEARS);
    if age < target {
        let miss = 1.0 - canada.reach(target) / canada.reach(age);
        list.push((percent(miss), format!("of Canadians your age won't make it to {LIFESPAN_YEARS}")));
    }
    if age >= 18.0 {
        list.push(("About half".into(), "of all children, for most of history, never grew up. You did.".into()));
    }
    facts(ui, &list);
}

fn chart(ui: &mut Ui, world: &Survival, canada: &Survival, age: f64, view: &View) {
    let (area, response) = ui.allocate_exact_size(vec2(ui.available_width(), 230.0), Sense::hover());
    let plot = Rect::from_min_max(area.min + vec2(38.0, 18.0), area.max - vec2(64.0, 24.0));
    let at = |age: f64, alive: f64| {
        pos2(plot.left() + (age / MAX_AGE) as f32 * plot.width(), plot.bottom() - alive as f32 * plot.height())
    };
    let painter = ui.painter();
    for share in [0.0, 0.5, 1.0] {
        let y = at(0.0, share).y;
        painter.hline(plot.x_range(), y, (1.0, LINE));
        painter.text(pos2(plot.left() - 10.0, y), Align2::RIGHT_CENTER, format!("{:.0}", share * 100.0), regular(13.0), MUTED);
    }
    for mark in [0, 20, 40, 60, 80, 100] {
        let x = at(f64::from(mark), 0.0).x;
        painter.text(pos2(x, plot.bottom() + 7.0), Align2::CENTER_TOP, mark.to_string(), regular(13.0), MUTED);
    }
    // The lines draw themselves from left to right.
    let last = (MAX_AGE * f64::from(view.reveal)) as u32;
    for (survival, color, name, nudge) in [(world, WORLD_COLOR, "World", 6.0), (canada, ACCENT, "Canada", -6.0)] {
        let points: Vec<Pos2> = (0..=last).map(|a| at(a.into(), survival.reach(a.into()))).collect();
        if name == "Canada" {
            gradient::under_curve(painter, &points, plot.bottom(), gradient::alpha(view.tint, 0.42));
        }
        painter.line(points, Stroke::new(2.0, color));
        if view.reveal > 0.98 {
            let end = at(MAX_AGE, survival.reach(MAX_AGE)) + vec2(8.0, nudge);
            painter.text(end, Align2::LEFT_CENTER, name, regular(13.0), if color == ACCENT { TEXT } else { SOFT });
        }
    }

    let you = at(age.min(MAX_AGE), 0.0).x;
    painter.vline(you, plot.y_range(), (1.0, TEXT));
    painter.text(pos2(you, plot.top() - 3.0), Align2::CENTER_BOTTOM, "You", semibold(13.0), TEXT);

    if let Some(pointer) = response.hover_pos().filter(|p| plot.x_range().contains(p.x)) {
        let hovered = f64::from((pointer.x - plot.left()) / plot.width()) * MAX_AGE;
        for (survival, color) in [(world, WORLD_COLOR), (canada, ACCENT)] {
            painter.circle_filled(at(hovered, survival.reach(hovered)), 4.0, color);
        }
        let (canada, world) = (percent(canada.reach(hovered)), percent(world.reach(hovered)));
        instant_tip(&response, format!("Alive at {hovered:.0}\nCanada: {canada}\nWorld: {world}"));
    }
}
