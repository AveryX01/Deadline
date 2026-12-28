//! What the app counts down: a whole life, or just the current year or quarter.

use chrono::{Datelike, Months, NaiveDate, NaiveDateTime, NaiveTime};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Life,
    Year,
    Quarter,
}

/// A stretch of the calendar, up to but not including `end`.
pub struct Span {
    pub start: NaiveDateTime,
    pub end: NaiveDateTime,
}

impl Mode {
    pub const ALL: [Self; 3] = [Self::Life, Self::Year, Self::Quarter];
    /// Until the user picks. A year feels endless in January, a quarter doesn't.
    pub const DEFAULT: Self = Self::Quarter;

    /// On the switch, and in lowercase in Deadline.txt.
    pub fn name(self) -> &'static str {
        match self {
            Self::Life => "Life",
            Self::Year => "Year",
            Self::Quarter => "Quarter",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.name().eq_ignore_ascii_case(text))
    }

    /// Follows a number and its unit: "40 free hours" + " left this quarter".
    pub fn left(self) -> &'static str {
        match self {
            Self::Life => " left",
            Self::Year => " left this year",
            Self::Quarter => " left this quarter",
        }
    }

    /// The one that `day` is in. `None` for a life, which depends on the birthday.
    pub fn span(self, day: NaiveDate) -> Option<Span> {
        let (month, months) = match self {
            Self::Life => return None,
            Self::Year => (1, 12),
            Self::Quarter => (day.month0() / 3 * 3 + 1, 3),
        };
        let start = NaiveDate::from_ymd_opt(day.year(), month, 1)?;
        let end = start.checked_add_months(Months::new(months))?;
        Some(Span { start: start.and_time(NaiveTime::MIN), end: end.and_time(NaiveTime::MIN) })
    }

    /// "2027" or "Q1 2027". Empty for a life.
    pub fn title(self, day: NaiveDate) -> String {
        match self {
            Self::Life => String::new(),
            Self::Year => day.year().to_string(),
            Self::Quarter => format!("Q{} {}", day.month0() / 3 + 1, day.year()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans() {
        let date = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        let days = |mode: Mode, day| mode.span(day).map(|s| (s.start.date(), s.end.date()));
        let last = date(2026, 12, 31);
        assert_eq!(days(Mode::Quarter, last), Some((date(2026, 10, 1), date(2027, 1, 1))));
        assert_eq!(days(Mode::Year, last), Some((date(2026, 1, 1), date(2027, 1, 1))));
        assert_eq!(days(Mode::Quarter, date(2027, 1, 1)), Some((date(2027, 1, 1), date(2027, 4, 1))));
        assert_eq!(days(Mode::Life, last), None);
        assert_eq!((Mode::Quarter.title(last), Mode::Year.title(last)), ("Q4 2026".into(), "2026".into()));
        assert!(Mode::ALL.into_iter().all(|mode| Mode::parse(&mode.name().to_lowercase()) == Some(mode)));
    }
}
