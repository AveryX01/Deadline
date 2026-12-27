//! The springy lag behind the mouse.

use std::f32::consts::PI;

use eframe::egui::Vec2;

/// How long it takes to first catch up after a sudden move. Higher lags more.
const CATCH_UP_SECS: f32 = 0.075;
/// How far it shoots past the target, as a share of the distance. Above 0, below 1.
const OVERSHOOT: f32 = 0.15;

/// All in screen pixels.
pub struct Spring {
    pub position: Vec2,
    pub target: Vec2,
    velocity: Vec2,
}

impl Spring {
    pub fn new(position: Vec2, target: Vec2) -> Self {
        Self { position, target, velocity: Vec2::ZERO }
    }

    /// Moves on by `dt` seconds. This is the exact solution of a damped spring
    /// rather than small Euler steps, so it feels the same at any frame rate
    /// and can't blow up on a slow frame.
    pub fn step(&mut self, dt: f32) {
        let ln = OVERSHOOT.ln();
        let damping = -ln / (PI * PI + ln * ln).sqrt();
        let ring = (1.0 - damping * damping).sqrt();
        let stiffness = (PI - damping.acos()) / (ring * CATCH_UP_SECS);
        let (decay, wave) = (damping * stiffness, ring * stiffness);

        let offset = self.position - self.target;
        let (sin, cos) = (wave * dt).sin_cos();
        let fade = (-decay * dt).exp();
        self.position = self.target + fade * (offset * cos + (self.velocity + decay * offset) * (sin / wave));
        self.velocity =
            fade * (self.velocity * cos - (decay * self.velocity + stiffness * stiffness * offset) * (sin / wave));

        if (self.position - self.target).length() < 0.3 && self.velocity.length() < 8.0 {
            self.position = self.target;
            self.velocity = Vec2::ZERO;
        }
    }

    pub fn at_rest(&self) -> bool {
        self.position == self.target && self.velocity == Vec2::ZERO
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::vec2;

    use super::*;

    /// Follows a sudden 1000 pixel move: when it catches up, how far it gets, when it stops.
    fn follow(fps: f32) -> (f32, f32, f32) {
        let mut spring = Spring::new(Vec2::ZERO, vec2(1000.0, 0.0));
        let (mut caught_up, mut furthest, mut secs) = (None, 0.0_f32, 0.0);
        while !spring.at_rest() {
            spring.step(1.0 / fps);
            secs += 1.0 / fps;
            furthest = furthest.max(spring.position.x);
            if spring.position.x >= 1000.0 {
                caught_up.get_or_insert(secs);
            }
            assert!(secs < 5.0, "never settles");
        }
        (caught_up.unwrap(), furthest, secs)
    }

    #[test]
    fn overshoots_then_settles() {
        let (caught_up, furthest, stopped) = follow(1000.0);
        assert!((caught_up - CATCH_UP_SECS).abs() < 0.003, "{caught_up}");
        assert!((furthest - 1000.0 * (1.0 + OVERSHOOT)).abs() < 2.0, "{furthest}");
        assert!(stopped < 1.5, "{stopped}");
    }

    #[test]
    fn same_at_any_frame_rate() {
        let run = |steps: u32| {
            let mut spring = Spring::new(Vec2::ZERO, vec2(300.0, -200.0));
            (0..steps).for_each(|_| spring.step(0.2 / steps as f32));
            spring.position
        };
        assert!((run(6) - run(48)).length() < 0.1);
    }
}
