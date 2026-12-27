//! Your place among everyone alive, as a crowd of 100.

use eframe::egui::{Color32, Rect, Sense, Ui, pos2, vec2};

use super::View;
use crate::ui::format::{people, percent};
use crate::ui::theme::ACCENT;
use crate::ui::widgets::{facts, hero, note};

const COLUMNS: usize = 25;
const UNLIT: Color32 = Color32::from_rgba_premultiplied(30, 30, 30, 30);

pub fn show(ui: &mut Ui, view: &View) {
    let (world, canada) = (&view.data.world.population, &view.data.canada.population);
    let age = view.stats.age;
    let younger = world.younger_than(age);
    let share = younger / world.total();

    hero(ui, &percent(share), "of people alive are younger than you", view.tint);
    ui.add_space(30.0);
    crowd(ui, (share * 100.0).round() as usize, view);
    ui.add_space(8.0);
    note(ui, format!("Each figure is about {} people. The bright ones are younger than you.", people(world.total() / 100.0)));
    ui.add_space(30.0);

    let same_age = world.younger_than(age.floor() + 1.0) - world.younger_than(age.floor());
    facts(
        ui,
        &[
            (people(world.total() - younger), "people are older than you".into()),
            (people(same_age), format!("people are {} right now, just like you", age.floor())),
            (percent(canada.younger_than(age) / canada.total()), "of Canadians are younger than you".into()),
        ],
    );
}

fn crowd(ui: &mut Ui, bright: usize, view: &View) {
    let step = ui.available_width() / COLUMNS as f32;
    let row = step * 1.75;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), row * 4.0), Sense::hover());
    let shown = (bright as f32 * view.reveal).round() as usize;
    for i in 0..100 {
        let at = pos2(rect.left() + (i % COLUMNS) as f32 * step, rect.top() + (i / COLUMNS) as f32 * row);
        let across = (i % COLUMNS) as f32 / COLUMNS as f32;
        let color = if i < shown { view.tint.lerp_to_gamma(ACCENT, 0.35 + 0.65 * across) } else { UNLIT };
        person(ui, Rect::from_min_size(at, vec2(step, row)), color);
    }
}

/// A round head over square shoulders.
fn person(ui: &Ui, cell: Rect, color: Color32) {
    let unit = cell.width() / 10.0;
    let x = cell.center().x;
    let head = pos2(x, cell.top() + unit * 3.0);
    ui.painter().circle_filled(head, unit * 2.1, color);
    let body = Rect::from_min_max(pos2(x - unit * 2.9, cell.top() + unit * 6.0), pos2(x + unit * 2.9, cell.top() + unit * 14.5));
    ui.painter().rect_filled(body, unit * 1.6, color);
}
