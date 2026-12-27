//! Colour blends: filled shapes, text, and the glowing background.

use std::f32::consts::TAU;

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{Color32, FontId, Mesh, Painter, Pos2, Rect, Shape, Ui, pos2, vec2};

/// A colour with a new opacity from 0 to 1.
pub fn alpha(color: Color32, opacity: f32) -> Color32 {
    color.gamma_multiply(opacity)
}

fn quad(painter: &Painter, rect: Rect, corners: [Color32; 4]) {
    let mut mesh = Mesh::default();
    let points = [rect.left_top(), rect.right_top(), rect.left_bottom(), rect.right_bottom()];
    for (point, color) in points.into_iter().zip(corners) {
        mesh.colored_vertex(point, color);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 2, 3);
    painter.add(Shape::mesh(mesh));
}

pub fn horizontal(painter: &Painter, rect: Rect, left: Color32, right: Color32) {
    quad(painter, rect, [left, right, left, right]);
}

pub fn vertical(painter: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    quad(painter, rect, [top, top, bottom, bottom]);
}

/// A bar in one colour, lit from above.
pub fn lit(painter: &Painter, rect: Rect, color: Color32) {
    vertical(painter, rect, color.lerp_to_gamma(Color32::WHITE, 0.16), color.lerp_to_gamma(Color32::BLACK, 0.22));
}

/// Fills from a curve down to `bottom`, fading out on the way.
pub fn under_curve(painter: &Painter, curve: &[Pos2], bottom: f32, color: Color32) {
    let mut mesh = Mesh::default();
    for (i, point) in curve.iter().enumerate() {
        mesh.colored_vertex(*point, color);
        mesh.colored_vertex(pos2(point.x, bottom), Color32::TRANSPARENT);
        if i > 0 {
            let n = i as u32 * 2;
            mesh.add_triangle(n - 2, n - 1, n);
            mesh.add_triangle(n - 1, n, n + 1);
        }
    }
    painter.add(Shape::mesh(mesh));
}

/// Text that shifts from one colour to another, letter by letter. Short text
/// only goes part of the way, so neighbouring letters never clash.
pub fn text(ui: &mut Ui, text: &str, font: FontId, from: Color32, to: Color32) {
    let mut job = LayoutJob::default();
    let last = (text.chars().count().max(5) - 1) as f32;
    for (i, letter) in text.chars().enumerate() {
        let color = from.lerp_to_gamma(to, i as f32 / last);
        let format = TextFormat { font_id: font.clone(), color, ..Default::default() };
        job.append(letter.encode_utf8(&mut [0; 4]), 0.0, format);
    }
    ui.label(job);
}

/// A soft round light that fades to nothing at `radius`.
fn glow(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    const RINGS: u32 = 24;
    const SPOKES: u32 = 72;
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, color);
    for ring in 1..=RINGS {
        let r = ring as f32 / RINGS as f32;
        let strength = (1.0 - r * r).powi(2);
        for spoke in 0..SPOKES {
            let (sin, cos) = (spoke as f32 / SPOKES as f32 * TAU).sin_cos();
            mesh.colored_vertex(center + vec2(cos, sin) * r * radius, alpha(color, strength));
            let at = |ring: u32, spoke: u32| 1 + (ring - 1) * SPOKES + spoke % SPOKES;
            if ring == 1 {
                mesh.add_triangle(0, at(1, spoke), at(1, spoke + 1));
            } else {
                mesh.add_triangle(at(ring - 1, spoke), at(ring, spoke), at(ring, spoke + 1));
                mesh.add_triangle(at(ring - 1, spoke), at(ring, spoke + 1), at(ring - 1, spoke + 1));
            }
        }
    }
    painter.add(Shape::mesh(mesh));
}

/// The window background: near-black, lit by the current section's colour.
pub fn background(ui: &Ui, top: Color32, bottom: Color32, tint: Color32) {
    let rect = ui.ctx().content_rect();
    let painter = ui.painter();
    vertical(painter, rect, top, bottom);
    let size = rect.width().max(rect.height());
    glow(painter, rect.right_top() + vec2(-size * 0.12, -size * 0.04), size * 0.75, alpha(tint, 0.30));
    glow(painter, rect.left_bottom() + vec2(size * 0.16, size * 0.10), size * 0.6, alpha(tint, 0.17));
}
