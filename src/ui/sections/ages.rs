//! Everyone alive by age group, with yours picked out.

use eframe::egui::{Align2, Rect, Sense, Ui, pos2, vec2};

use super::View;
use crate::data::population::Population;
use crate::ui::format::{people, percent};
use crate::ui::gradient;
use crate::ui::theme::{ACCENT, MUTED, TEXT, regular, semibold};
use crate::ui::widgets::{facts, hero, instant_tip, note};

pub fn show(ui: &mut Ui, view: &View) {
    let (world, canada) = (&view.data.world.population, &view.data.canada.population);
    let (age, median) = (view.stats.age, world.median_age());
    let compare = if age < median { "You're still on the younger side." } else { "You're on the older side of it." };
    hero(ui, &format!("{median:.0}"), &format!("is the world's median age. {compare}"), view.tint);
    ui.add_space(30.0);
    chart(ui, world, age, view);
    note(ui, "People alive in each five-year age group. The bright bar is yours.");
    ui.add_space(28.0);
    let share = |part: f64| percent(part / world.total());
    facts(
        ui,
        &[
            (format!("{:.0}", canada.median_age()), "is Canada's median age".into()),
            (share(world.younger_than(30.0)), "of the world is under 30".into()),
            (share(world.total() - world.younger_than(65.0)), "of the world is 65 or older".into()),
        ],
    );
}

fn chart(ui: &mut Ui, world: &Population, age: f64, view: &View) {
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 230.0), Sense::hover());
    let plot = Rect::from_min_max(area.min + vec2(0.0, 22.0), area.max - vec2(0.0, 24.0));
    let groups = world.0.len();
    let step = plot.width() / groups as f32;
    let tallest = world.0.iter().copied().fold(0.0, f64::max);
    let yours = world.group(age);
    for (i, &count) in world.0.iter().enumerate() {
        let left = plot.left() + i as f32 * step;
        let column = Rect::from_min_max(pos2(left, area.top()), pos2(left + step, plot.bottom()));
        let hover = ui.interact(column, ui.scope_id().with(("age", i)), Sense::hover());
        let mut bar = column;
        bar.max.x -= 3.0;
        bar.min.y = plot.bottom() - plot.height() * (count / tallest) as f32 * view.reveal;
        let color = match (i == yours, hover.hovered()) {
            (true, _) => ACCENT,
            (_, true) => view.tint.lerp_to_gamma(ACCENT, 0.4),
            _ => gradient::alpha(view.tint, 0.75),
        };
        gradient::vertical(ui.painter(), bar, color, gradient::alpha(color, if i == yours { 0.6 } else { 0.25 }));
        let middle = bar.center().x;
        if i == yours {
            ui.painter().text(pos2(middle, bar.top() - 4.0), Align2::CENTER_BOTTOM, "You", semibold(13.0), TEXT);
        }
        let last = i + 1 == groups;
        if i % 2 == 0 {
            let label = if last { "80+".into() } else { (i * 5).to_string() };
            ui.painter().text(pos2(left, plot.bottom() + 7.0), Align2::LEFT_TOP, label, regular(13.0), MUTED);
        }
        let ages = if last { "80 and over".into() } else { format!("{} to {}", i * 5, i * 5 + 4) };
        instant_tip(&hover, format!("Ages {ages}: {} people", people(count)));
    }
}
