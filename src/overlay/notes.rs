//! Which note the overlay is showing. They take turns by the clock, so opening
//! the overlay again doesn't always start from the first.

use std::time::Duration;

use chrono::Local;

/// More than this and they stop getting read. The rest wait for one to be ticked off.
pub const MOST: usize = 5;

const FADE_SECS: f64 = 0.5;

pub struct Turn<'a> {
    pub note: &'a str,
    /// Fades in at the start of its turn.
    pub opacity: f32,
    /// Until it looks any different.
    pub next_change: Duration,
}

/// `every` is how long each one stays, in seconds.
pub fn current(notes: &[String], every: u64) -> Option<Turn<'_>> {
    at(notes, every, Local::now().timestamp_millis() as f64 / 1000.0)
}

fn at(notes: &[String], every: u64, now: f64) -> Option<Turn<'_>> {
    let notes = &notes[..notes.len().min(MOST)];
    let every = every.max(1) as f64;
    let turn = (now / every) as usize;
    let note = notes.get(turn.checked_rem(notes.len())?)?;
    let into = now % every;
    let fading = notes.len() > 1 && into < FADE_SECS;
    Some(Turn {
        note,
        opacity: if fading { (into / FADE_SECS) as f32 } else { 1.0 },
        next_change: Duration::from_secs_f64(if fading { 0.03 } else { every - into + 0.01 }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn take_turns() {
        let notes: Vec<String> = ["a", "b", "c", "d", "e", "waiting"].map(String::from).into();
        let shown = |now| at(&notes, 10, now).unwrap().note;
        assert_eq!([0.0, 9.9, 10.0, 49.0, 50.0].map(shown), ["a", "a", "b", "e", "a"]);
        assert_eq!(at(&notes, 10, 20.25).unwrap().opacity, 0.5);
        assert_eq!(at(&notes[..1], 10, 20.25).unwrap().opacity, 1.0);
        assert!(at(&[], 10, 5.0).is_none());
    }
}
