//! The things the overlay can count down. To add one, list it in `ALL`, then
//! fill in the matches here and draw it in `icons`.

use crate::life::{HOURS_PER_YEAR, Left};
use crate::period::Mode;
use crate::ui::format::group_digits;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum Readout {
    Seconds,
    Minutes,
    Hours,
    Heartbeats,
    Days,
    Weekends,
    Birthdays,
    WakingHours,
    FreeHours,
}

use Readout::*;

pub const ALL: [Readout; 9] = [Seconds, Minutes, Hours, Heartbeats, Days, Weekends, Birthdays, WakingHours, FreeHours];

/// The ones that make sense for a mode.
pub fn choices(mode: Mode) -> &'static [Readout] {
    match mode {
        Mode::Life => &ALL,
        Mode::Year | Mode::Quarter => &[FreeHours, WakingHours, Hours, Minutes, Seconds, Days, Weekends],
    }
}

/// Shown until the user picks their own.
pub fn default(mode: Mode) -> Readout {
    match mode {
        Mode::Life => Seconds,
        Mode::Year | Mode::Quarter => FreeHours,
    }
}

impl Readout {
    /// What it counts. Also its name in Deadline.txt.
    pub fn unit(self) -> &'static str {
        match self {
            Minutes => "minutes",
            Hours => "hours",
            Heartbeats => "heartbeats",
            Days => "days",
            Weekends => "weekends",
            Birthdays => "birthdays",
            WakingHours => "waking hours",
            FreeHours => "free hours",
            Seconds => "seconds",
        }
    }

    pub fn value(self, left: &Left) -> String {
        let count = match self {
            Minutes => left.total_secs / 60,
            Hours => left.total_secs / 3600,
            Heartbeats => left.heartbeats as i64,
            Days => left.total_secs / 86_400,
            Weekends => left.weekends,
            // Counts the last one, which is also the deadline.
            Birthdays => i64::from(left.years) + i64::from(left.days > 0 || left.secs > 0),
            WakingHours => (left.ahead.awake() * HOURS_PER_YEAR) as i64,
            FreeHours => (left.ahead.free * HOURS_PER_YEAR) as i64,
            Seconds => left.total_secs,
        };
        group_digits(count.max(0) as u64)
    }
}

/// Reads "hours, days", skipping anything unknown or repeated.
pub fn parse(text: &str) -> Vec<Readout> {
    let mut list = Vec::new();
    for name in text.split(',').map(str::trim) {
        if let Some(found) = ALL.into_iter().find(|r| r.unit() == name)
            && !list.contains(&found)
        {
            list.push(found);
        }
    }
    list
}

pub fn to_text(list: &[Readout]) -> String {
    list.iter().map(|r| r.unit()).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;
    use crate::life::Stats;

    #[test]
    fn text_round_trip() {
        assert_eq!(parse(&to_text(&ALL)), ALL);
        assert_eq!(parse(" days,nonsense, hours,days"), [Days, Hours]);
        assert_eq!(parse(""), []);
    }

    #[test]
    fn values() {
        let date = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        // Two weeks and an hour before the 80th birthday.
        let now = date(2030, 5, 31).and_hms_opt(23, 0, 0).unwrap();
        let left = Stats::new(date(1950, 6, 15), now).left.unwrap();
        let values = [Minutes, Hours, Days, Weekends, Birthdays, Seconds].map(|r| r.value(&left));
        assert_eq!(values, ["20,220", "337", "14", "2", "1", "1,213,200"]);
        // 337 hours at 72.5 bpm.
        assert!((left.heartbeats - 337.0 * 60.0 * 72.5).abs() < 1.0, "{}", left.heartbeats);
    }
}
