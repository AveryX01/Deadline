//! Small drawings, one per readout, about 16 points across.

use std::f32::consts::TAU;

use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, vec2};

use super::readout::Readout;
use crate::life::Left;
use crate::ui::gradient::alpha;
use crate::ui::theme::HEART;

/// How strongly the heart is beating, from 1 on the beat down to about 0.
pub fn beat(left: &Left) -> f32 {
    (-since_beat(left) as f32 * 5.0).exp()
}

/// In seconds. The heart beats just as its number drops by one.
pub fn since_beat(left: &Left) -> f64 {
    (1.0 - left.heartbeats.fract()) / left.beat_rate
}

pub fn paint(painter: &Painter, readout: Readout, center: Pos2, left: &Left) {
    let at = |x: f32, y: f32| center + vec2(x, y);
    let line = |color: Color32| Stroke::new(1.6, color);
    // Clockwise from the top, as a share of a full turn.
    let hand = |turn: f32| Vec2::angled((turn - 0.25) * TAU);
    let secs = left.total_secs;
    match readout {
        Readout::Heartbeats => heart(painter, center, beat(left)),
        Readout::Hours | Readout::Minutes => {
            let hours = readout == Readout::Hours;
            let color = if hours { Color32::from_rgb(92, 160, 245) } else { Color32::from_rgb(70, 200, 215) };
            painter.circle_stroke(center, 7.0, line(color));
            painter.line_segment([center, at(0.0, -4.5)], line(color));
            painter.line_segment([center, at(3.0, 1.8)], line(color));
        }
        Readout::Seconds => {
            let color = Color32::from_rgb(170, 178, 200);
            painter.circle_stroke(at(0.0, 1.0), 6.5, line(color));
            painter.line_segment([at(-2.0, -8.0), at(2.0, -8.0)], line(color));
            // Its hand goes round once a minute.
            let turn = 1.0 - secs.rem_euclid(60) as f32 / 60.0;
            painter.line_segment([at(0.0, 1.0), at(0.0, 1.0) + hand(turn) * 4.5], line(color));
        }
        Readout::Days => {
            let color = Color32::from_rgb(250, 196, 70);
            painter.circle_filled(center, 3.8, color);
            for ray in 0..8 {
                let way = hand(ray as f32 / 8.0);
                painter.line_segment([center + way * 5.8, center + way * 8.0], line(color));
            }
        }
        Readout::Weekends => {
            let color = Color32::from_rgb(64, 196, 146);
            let page = Rect::from_center_size(at(0.0, 0.8), vec2(14.0, 12.5));
            painter.rect_stroke(page, 2.5, line(color), StrokeKind::Middle);
            painter.line_segment([at(-7.0, -2.2), at(7.0, -2.2)], line(color));
            for x in [-3.2, 3.2] {
                painter.line_segment([at(x, -7.6), at(x, -5.0)], line(color));
            }
            // Saturday and Sunday.
            for x in [0.6, 3.4] {
                painter.rect_filled(Rect::from_center_size(at(x, 2.6), vec2(2.0, 2.6)), 0.0, color);
            }
        }
        Readout::Birthdays => {
            let color = Color32::from_rgb(240, 120, 190);
            let cake = Rect::from_min_max(at(-7.0, -0.5), at(7.0, 7.0));
            painter.rect_stroke(cake, 2.0, line(color), StrokeKind::Middle);
            painter.line_segment([at(-7.0, 3.2), at(7.0, 3.2)], line(color));
            painter.line_segment([at(0.0, -0.5), at(0.0, -4.0)], line(color));
            painter.circle_filled(at(0.0, -6.4), 1.7, Color32::from_rgb(255, 200, 90));
        }
        Readout::WakingHours => {
            let color = Color32::from_rgb(164, 152, 250);
            let lid = |side: f32| {
                let along = (0..=12).map(move |i| i as f32 / 6.0 - 1.0);
                along.map(|x| at(x * 8.0, side * 5.0 * (1.0 - x * x))).collect::<Vec<_>>()
            };
            painter.line(lid(-1.0), line(color));
            painter.line(lid(1.0), line(color));
            painter.circle_filled(center, 2.5, color);
        }
        Readout::FreeHours => {
            // A mug, with steam.
            let color = Color32::from_rgb(240, 136, 82);
            let mug = Rect::from_min_max(at(-7.0, -1.5), at(3.0, 7.0));
            painter.rect_stroke(mug, 2.0, line(color), StrokeKind::Middle);
            painter.circle_stroke(at(4.4, 2.4), 2.6, line(color));
            painter.rect_filled(mug.shrink(0.8), 1.0, Color32::from_rgb(70, 42, 32));
            for x in [-4.4, 0.4] {
                painter.line_segment([at(x, -7.0), at(x, -4.4)], line(alpha(color, 0.6)));
            }
        }
    }
}

fn heart(painter: &Painter, center: Pos2, beat: f32) {
    let size = 0.44 * (1.0 + 0.28 * beat);
    let outline: Vec<Pos2> = (0..36)
        .map(|i| {
            let (sin, cos) = (i as f32 / 36.0 * TAU).sin_cos();
            let cos_of = |n: f32| (n * i as f32 / 36.0 * TAU).cos();
            let y = 13.0 * cos - 5.0 * cos_of(2.0) - 2.0 * cos_of(3.0) - cos_of(4.0);
            center + vec2(16.0 * sin.powi(3), -y) * size
        })
        .collect();
    painter.circle_filled(center, 8.0 + 4.0 * beat, alpha(HEART, 0.25 * beat));
    // egui only fills convex shapes, so this is a fan of triangles. The line
    // around it smooths the edge.
    let mut mesh = eframe::egui::Mesh::default();
    mesh.colored_vertex(center, HEART);
    for point in &outline {
        mesh.colored_vertex(*point, HEART);
    }
    for i in 0..36 {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % 36);
    }
    painter.add(Shape::mesh(mesh));
    painter.add(Shape::closed_line(outline, Stroke::new(1.0, HEART)));
}
