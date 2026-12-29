//! Gregorian calendar date used by the daily tick.

use std::fmt;

use serde::{Deserialize, Serialize};

const MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Written in files as `(year, month, day)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(into = "(i32, u8, u8)", try_from = "(i32, u8, u8)")]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}

impl Date {
    /// 1 January 1836, the first day of the campaign.
    pub const CAMPAIGN_START: Self = Self {
        year: 1836,
        month: 1,
        day: 1,
    };

    /// `None` when the calendar has no such day.
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        let valid = (1..=12).contains(&month) && (1..=days_in_month(year, month)).contains(&day);
        valid.then_some(Self { year, month, day })
    }

    pub fn next_day(self) -> Self {
        if self.day < days_in_month(self.year, self.month) {
            Self {
                day: self.day + 1,
                ..self
            }
        } else if self.month < 12 {
            Self {
                month: self.month + 1,
                day: 1,
                ..self
            }
        } else {
            Self {
                year: self.year + 1,
                month: 1,
                day: 1,
            }
        }
    }

    /// The same day `years` later. 29 February becomes 1 March in a common year.
    pub fn plus_years(self, years: u16) -> Self {
        let year = self.year + i32::from(years);
        Self::new(year, self.month, self.day).unwrap_or(Self {
            year,
            month: 3,
            day: 1,
        })
    }

    /// Months since the year 0, for whatever happens every few months.
    pub fn months(self) -> i32 {
        self.year * 12 + i32::from(self.month) - 1
    }

    pub fn is_first_of_month(self) -> bool {
        self.day == 1
    }

    pub fn is_new_year(self) -> bool {
        self.month == 1 && self.day == 1
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("there is no day {2} in month {1} of {0}")]
pub struct NoSuchDate(i32, u8, u8);

impl TryFrom<(i32, u8, u8)> for Date {
    type Error = NoSuchDate;

    fn try_from((year, month, day): (i32, u8, u8)) -> Result<Self, NoSuchDate> {
        Self::new(year, month, day).ok_or(NoSuchDate(year, month, day))
    }
}

impl From<Date> for (i32, u8, u8) {
    fn from(date: Date) -> Self {
        (date.year, date.month, date.day)
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let month = MONTH_NAMES[usize::from(self.month) - 1];
        write!(f, "{} {month} {}", self.day, self.year)
    }
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u8, day: u8) -> Date {
        Date::new(year, month, day).expect("test date exists")
    }

    #[test]
    fn february_follows_gregorian_leap_rules() {
        assert_eq!(date(1836, 2, 28).next_day(), date(1836, 2, 29));
        assert_eq!(date(1837, 2, 28).next_day(), date(1837, 3, 1));
        // 1900 is divisible by 100 but not by 400, so it is a common year.
        assert_eq!(date(1900, 2, 28).next_day(), date(1900, 3, 1));
    }

    #[test]
    fn campaign_spans_the_real_number_of_days() {
        // 1836-01-01 to 1914-01-01: 78 * 365 + 19 leap days (1836..=1912 has 20, minus 1900).
        let end = date(1914, 1, 1);
        let mut day = Date::CAMPAIGN_START;
        let mut elapsed = 0;
        while day < end {
            day = day.next_day();
            elapsed += 1;
        }
        assert_eq!(elapsed, 28_489);
        assert_eq!(day, end);
    }

    #[test]
    fn impossible_dates_are_rejected() {
        assert_eq!(Date::new(1837, 2, 29), None);
        assert_eq!(Date::new(1836, 13, 1), None);
        assert_eq!(Date::new(1836, 0, 1), None);
        assert_eq!(Date::new(1836, 4, 0), None);
    }

    #[test]
    fn a_leap_day_anniversary_in_a_common_year_is_the_first_of_march() {
        assert_eq!(date(1836, 1, 1).plus_years(10), date(1846, 1, 1));
        assert_eq!(date(1836, 2, 29).plus_years(4), date(1840, 2, 29));
        assert_eq!(date(1836, 2, 29).plus_years(1), date(1837, 3, 1));
    }

    #[test]
    fn dates_read_as_day_month_year() {
        assert_eq!(date(1836, 1, 1).to_string(), "1 Jan 1836");
        assert_eq!(date(1913, 12, 31).to_string(), "31 Dec 1913");
    }
}
