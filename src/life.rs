//! Life estimates from a date of birth, using North American averages.
//! Keep `sources.rs` in step with the numbers here: it's what the "?" shows.

use chrono::{Datelike, Months, NaiveDate, NaiveDateTime, NaiveTime};

use crate::period::Mode;

/// Between the US (79.3) and Canadian (82.2) life expectancy at birth.
pub const LIFESPAN_YEARS: u32 = 80;

pub const HOURS_PER_YEAR: f64 = 365.25 * 24.0;
const YEAR_SECS: f64 = HOURS_PER_YEAR * 3600.0;

/// Resting pulse as (age, beats per minute), straight lines in between.
/// The adult value is the midpoint of women (74) and men (71).
const PULSE: &[(f64, f64)] = &[(0.0, 129.0), (1.0, 129.0), (5.0, 96.0), (13.0, 78.0), (20.0, 72.5), (200.0, 72.5)];

/// Sleep as (from this age, hours per day). Under 18 is the midpoint of the
/// recommended range, adults are the surveyed average.
const SLEEP: &[(f64, f64)] =
    &[(0.0, 15.5), (0.25, 14.0), (1.0, 12.5), (3.0, 11.5), (5.0, 10.0), (14.0, 9.0), (18.0, 7.9), (65.0, 8.1)];

/// Waking hours per day as (from this age, work and study, upkeep, free time).
/// Only the proportions matter: they're scaled to fit the hours not slept.
/// Upkeep is chores, errands, care, travel, meals and washing.
const WAKING: &[(f64, [f64; 3])] = &[
    (15.0, [5.6, 4.4, 4.8]),
    (25.0, [5.6, 6.1, 3.5]),
    (35.0, [5.2, 6.9, 3.0]),
    (45.0, [5.4, 6.6, 3.4]),
    (55.0, [3.6, 6.7, 4.7]),
    (65.0, [0.7, 6.9, 7.0]),
];

/// What a stretch of life goes to, in years.
#[derive(Clone, Copy, Default)]
pub struct TimeUse {
    pub asleep: f64,
    pub work: f64,
    pub upkeep: f64,
    pub free: f64,
    /// Awake before 15, where the survey has no data.
    pub childhood: f64,
}

impl TimeUse {
    /// Between two ages.
    fn between(from: f64, to: f64) -> Self {
        let mut cuts: Vec<f64> = SLEEP.iter().map(|s| s.0).chain(WAKING.iter().map(|w| w.0)).collect();
        cuts.retain(|&age| age > from && age < to);
        cuts.extend([from, to]);
        cuts.sort_by(f64::total_cmp);
        let mut out = Self::default();
        for pair in cuts.windows(2) {
            let (start, len) = (pair[0], pair[1] - pair[0]);
            let hours = SLEEP.iter().rev().find(|s| s.0 <= start).map_or(0.0, |s| s.1);
            let asleep = len * hours / 24.0;
            out.asleep += asleep;
            match WAKING.iter().rev().find(|w| w.0 <= start) {
                Some((_, split)) => {
                    let scale = (len - asleep) / split.iter().sum::<f64>();
                    out.work += split[0] * scale;
                    out.upkeep += split[1] * scale;
                    out.free += split[2] * scale;
                }
                None => out.childhood += len - asleep,
            }
        }
        out
    }

    pub fn awake(&self) -> f64 {
        self.work + self.upkeep + self.free + self.childhood
    }
}

/// About a whole life, or only the current year or quarter.
pub struct Stats {
    pub heartbeats: f64,
    /// Current pulse, in beats per second.
    pub beat_rate: f64,
    /// In years.
    pub age: f64,
    pub spent: TimeUse,
    /// Fraction of the time used, 0 to 1.
    pub used: f64,
    /// `None` once past the assumed lifespan.
    pub left: Option<Left>,
}

pub struct Left {
    /// What this is left of.
    pub of: Mode,
    pub years: u32,
    pub days: i64,
    /// Seconds left in the last partial day.
    pub secs: i64,
    /// All of it, in seconds.
    pub total_secs: i64,
    pub weekends: i64,
    pub heartbeats: f64,
    /// Current pulse, in beats per second.
    pub beat_rate: f64,
    pub ahead: TimeUse,
}

impl Stats {
    pub fn new(dob: NaiveDate, now: NaiveDateTime) -> Self {
        let born = dob.and_time(NaiveTime::MIN);
        let end = add_years(born, LIFESPAN_YEARS);
        let years = |from: NaiveDateTime, to: NaiveDateTime| (to - from).as_seconds_f64() / YEAR_SECS;
        let age = years(born, now).max(0.0);
        let lifespan = years(born, end);

        let left = (now < end).then(|| {
            let whole = (0..=LIFESPAN_YEARS).rev().find(|&y| add_years(now, y) <= end).unwrap_or(0);
            let rest = end - add_years(now, whole);
            Left {
                of: Mode::Life,
                years: whole,
                days: rest.num_days(),
                secs: rest.num_seconds() % 86_400,
                total_secs: (end - now).num_seconds(),
                weekends: weekends(now, end),
                heartbeats: heartbeats(lifespan) - heartbeats(age),
                beat_rate: pulse(age) / 60.0,
                ahead: TimeUse::between(age, lifespan),
            }
        });

        Self {
            heartbeats: heartbeats(age),
            beat_rate: pulse(age) / 60.0,
            age,
            spent: TimeUse::between(0.0, age),
            used: (age / lifespan).clamp(0.0, 1.0),
            left,
        }
    }

    /// Only counts the year or quarter that `now` is in, unless `mode` is a life.
    pub fn within(mode: Mode, dob: NaiveDate, now: NaiveDateTime) -> Self {
        let Some(span) = mode.span(now.date()) else { return Self::new(dob, now) };
        let born = dob.and_time(NaiveTime::MIN);
        let age_at = |t: NaiveDateTime| ((t - born).as_seconds_f64() / YEAR_SECS).max(0.0);
        let (start, age, end) = (age_at(span.start), age_at(now), age_at(span.end));
        let rest = span.end - now;
        Self {
            heartbeats: heartbeats(age) - heartbeats(start),
            beat_rate: pulse(age) / 60.0,
            age,
            spent: TimeUse::between(start, age),
            used: (now - span.start).as_seconds_f64() / (span.end - span.start).as_seconds_f64(),
            left: Some(Left {
                of: mode,
                years: 0,
                days: rest.num_days(),
                secs: rest.num_seconds() % 86_400,
                total_secs: rest.num_seconds(),
                weekends: weekends(now, span.end),
                heartbeats: heartbeats(end) - heartbeats(age),
                beat_rate: pulse(age) / 60.0,
                ahead: TimeUse::between(age, end),
            }),
        }
    }
}

/// Counts Saturdays, including today but not the last day.
fn weekends(now: NaiveDateTime, end: NaiveDateTime) -> i64 {
    // Day 1 was a Monday, so Saturdays are 6, 13, 20...
    let before = |t: NaiveDateTime| i64::from(t.date().num_days_from_ce()).div_euclid(7);
    before(end) - before(now)
}

/// Feb 29 falls back to Feb 28 in common years.
fn add_years(t: NaiveDateTime, years: u32) -> NaiveDateTime {
    t.checked_add_months(Months::new(years * 12)).unwrap_or(NaiveDateTime::MAX)
}

fn pulse(age: f64) -> f64 {
    PULSE
        .windows(2)
        .find(|w| age <= w[1].0)
        .map_or(PULSE[PULSE.len() - 1].1, |w| w[0].1 + (w[1].1 - w[0].1) * (age - w[0].0) / (w[1].0 - w[0].0))
}

/// Area under the pulse line from birth to `age`.
fn heartbeats(age: f64) -> f64 {
    PULSE
        .windows(2)
        .filter(|w| w[0].0 < age)
        .map(|w| {
            let to = age.min(w[1].0);
            (to - w[0].0) * (w[0].1 + pulse(to)) / 2.0 * YEAR_SECS / 60.0
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn known_totals() {
        // One year at 129 bpm.
        assert!((heartbeats(1.0) - 129.0 * 525_960.0).abs() < 1.0);
        // Averages of each segment, by hand: 129 + 4*112.5 + 8*87 + 7*75.25 + 10*72.5.
        let expected = (129.0 + 450.0 + 696.0 + 526.75 + 725.0) * 525_960.0;
        assert!((heartbeats(30.0) - expected).abs() < 1.0);
        // 3.875 + 10.5 + 25 + 23 + 90 + 36 hour-years by 18.
        assert!((TimeUse::between(0.0, 18.0).asleep - 188.375 / 24.0).abs() < 1e-9);
    }

    #[test]
    fn countdown() {
        let s = Stats::new(date(2000, 6, 15), date(2030, 6, 14).and_hms_opt(23, 59, 50).unwrap());
        let left = s.left.unwrap();
        assert_eq!((left.years, left.days, left.secs), (50, 0, 10));
        // 50 years with 13 leap days (2032 to 2080).
        assert_eq!(left.total_secs, (50 * 365 + 13) * 86_400 + 10);
        assert!((s.spent.asleep + s.spent.awake() - 30.0).abs() < 0.01);
        assert!(left.ahead.awake() > 33.0 && left.ahead.awake() < 34.0);
    }

    #[test]
    fn time_use_adds_up() {
        let (a, b) = (TimeUse::between(0.0, 33.3), TimeUse::between(33.3, 80.0));
        assert!((a.asleep + a.awake() + b.asleep + b.awake() - 80.0).abs() < 1e-9);
        assert_eq!(b.childhood, 0.0);
        // Ages 25 to 35: 16.1 waking hours, 3.5 of every 15.2 free.
        let free = TimeUse::between(25.0, 35.0).free;
        assert!((free - 10.0 * 16.1 / 24.0 * 3.5 / 15.2).abs() < 1e-9);
    }

    #[test]
    fn within_a_quarter() {
        let noon = |y, m, d| date(y, m, d).and_hms_opt(12, 0, 0).unwrap();
        // The last three and a half days of a 92-day quarter.
        let s = Stats::within(Mode::Quarter, date(2000, 6, 15), noon(2026, 12, 28));
        let left = s.left.unwrap();
        assert_eq!((left.days, left.secs, left.weekends), (3, 43_200, 0));
        assert!((s.used - 88.5 / 92.0).abs() < 1e-9);
        let days = |time: &TimeUse| (time.asleep + time.awake()) * 365.25;
        assert!((days(&s.spent) - 88.5).abs() < 1e-6 && (days(&left.ahead) - 3.5).abs() < 1e-6);
        // Born part way through: only what they lived counts as spent.
        let born = Stats::within(Mode::Year, date(2026, 12, 18), noon(2026, 12, 28));
        assert!((days(&born.spent) - 10.5).abs() < 1e-6);
    }

    #[test]
    fn counts_weekends() {
        let day = |d| date(2027, 1, d).and_hms_opt(9, 0, 0).unwrap();
        // The 2nd, 9th, 16th, 23rd and 30th are Saturdays.
        assert_eq!([1, 2, 3, 9, 30].map(|from| weekends(day(from), day(31))), [5, 5, 4, 4, 1]);
        assert_eq!(weekends(day(1), day(2)), 0);
    }

    #[test]
    fn edges() {
        let today = date(2026, 12, 27).and_hms_opt(0, 0, 0).unwrap();
        let newborn = Stats::new(today.date(), today);
        assert_eq!((newborn.heartbeats, newborn.left.unwrap().years), (0.0, 80));
        assert!(Stats::new(date(1940, 1, 1), today).left.is_none());
        assert!(Stats::new(date(2004, 2, 29), today).left.is_some());
    }
}
