//! Turns wheel, trackpad and keyboard input into whole steps between sections.

use eframe::egui::{Event, InputState, Key, MouseWheelSource, MouseWheelUnit};

/// Trackpads and fine wheels send small amounts; this much makes a step.
const STEP: f32 = 0.6;
/// A pause this long means the last swipe is over.
const PAUSE: f64 = 0.15;
const POINTS_PER_LINE: f32 = 50.0;

pub struct Wheel {
    turned: f32,
    last_input: f64,
    /// A step was just made: ignore the tail of the same swipe.
    spent: bool,
}

impl Default for Wheel {
    fn default() -> Self {
        Self { turned: 0.0, last_input: f64::NEG_INFINITY, spent: false }
    }
}

impl Wheel {
    /// Adds `lines` scrolled down (negative is up) and returns the step to
    /// take: -1, 0 or 1. Nothing counts while the page is still moving.
    fn turn(&mut self, lines: f32, now: f64, moving: bool) -> isize {
        if now - self.last_input > PAUSE {
            self.turned = 0.0;
            self.spent = false;
        }
        self.last_input = now;
        // A full notch of an ordinary wheel is always deliberate.
        let notch = lines.abs() >= 1.0;
        if moving || (self.spent && !notch) {
            self.turned = 0.0;
            self.spent = true;
            return 0;
        }
        if self.turned * lines < 0.0 {
            self.turned = 0.0;
        }
        self.turned += lines;
        if self.turned.abs() < STEP {
            return 0;
        }
        let step = self.turned.signum() as isize;
        self.turned = 0.0;
        self.spent = true;
        step
    }

    pub fn read(&mut self, input: &InputState, moving: bool) -> isize {
        let mut step = 0;
        for event in &input.events {
            let Event::MouseWheel { unit, delta, source, modifiers, .. } = event else { continue };
            if modifiers.ctrl || *source == MouseWheelSource::Momentum {
                continue;
            }
            let lines = match unit {
                MouseWheelUnit::Point => delta.y / POINTS_PER_LINE,
                MouseWheelUnit::Line | MouseWheelUnit::Page => delta.y,
            };
            if lines != 0.0 && step == 0 {
                step = self.turn(-lines, input.time, moving);
            }
        }
        step
    }
}

/// Where the keyboard asks to go from `current`, if anywhere.
pub fn keys(input: &InputState, current: usize, last: usize) -> Option<usize> {
    let pressed = |keys: &[Key]| keys.iter().any(|&key| input.key_pressed(key));
    if pressed(&[Key::ArrowDown, Key::PageDown]) {
        Some((current + 1).min(last))
    } else if pressed(&[Key::ArrowUp, Key::PageUp]) {
        Some(current.saturating_sub(1))
    } else if pressed(&[Key::Home]) {
        Some(0)
    } else if pressed(&[Key::End]) {
        Some(last)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_notch_is_one_step() {
        let mut wheel = Wheel::default();
        assert_eq!(wheel.turn(1.0, 0.0, false), 1);
        assert_eq!(wheel.turn(1.0, 0.1, true), 0);
        assert_eq!(wheel.turn(1.0, 0.2, false), 1);
        assert_eq!(wheel.turn(-1.0, 0.3, false), -1);
        // Several notches in one go still move one section.
        assert_eq!(wheel.turn(5.0, 9.0, false), 1);
    }

    #[test]
    fn one_swipe_is_one_step() {
        let mut wheel = Wheel::default();
        let steps: isize = (0..60).map(|i| wheel.turn(0.2, f64::from(i) * 0.016, (3..35).contains(&i))).sum();
        assert_eq!(steps, 1);
        // After a pause, the next swipe counts again.
        let steps: isize = (0..10).map(|i| wheel.turn(-0.2, 2.0 + f64::from(i) * 0.016, false)).sum();
        assert_eq!(steps, -1);
    }

    #[test]
    fn a_nudge_does_nothing() {
        let mut wheel = Wheel::default();
        assert_eq!(wheel.turn(0.3, 0.0, false), 0);
        assert_eq!(wheel.turn(0.3, 5.0, false), 0);
    }
}
