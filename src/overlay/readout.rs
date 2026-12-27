//! The things the overlay can count down. To add one, list it in `ALL`, then
//! fill in the matches here and draw it in `icons`.

use crate::life::Left;
use crate::ui::format::group_digits;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum Readout {
    Seconds,
    Hours,
    Heartbeats,
    Days,
    Weekends,
    Birthdays,
    WakingHours,
    FreeHours,
}

use Readout::*;

pub const ALL: [Readout; 8] = [Seconds, Hours, Heartbeats, Days, Weekends, Birthdays, WakingHours, FreeHours];

/// Shown until the user picks their own.
pub const DEFAULT: Readout = Seconds;

const HOURS_PER_YEAR: f64 = 365.25 * 24.0;

impl Readout {
    /// What it counts. Also its name in Deadline.txt.
    pub fn unit(self) -> &'static str {
        match self {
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
            Hours => left.total_secs / 3600,
            Heartbeats => left.heartbeats as i64,
            Days => left.total_secs / 86_400,
            Weekends => left.total_secs / (7 * 86_400),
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
        let values = [Hours, Days, Weekends, Birthdays, Seconds].map(|r| r.value(&left));
        assert_eq!(values, ["337", "14", "2", "1", "1,213,200"]);
        // 337 hours at 72.5 bpm.
        assert!((left.heartbeats - 337.0 * 60.0 * 72.5).abs() < 1.0, "{}", left.heartbeats);
    }
}
