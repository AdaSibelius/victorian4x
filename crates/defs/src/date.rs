//! Gregorian calendar date used by the daily tick.

use std::fmt;

const MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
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

    pub fn is_new_year(self) -> bool {
        self.month == 1 && self.day == 1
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
    fn dates_read_as_day_month_year() {
        assert_eq!(date(1836, 1, 1).to_string(), "1 Jan 1836");
        assert_eq!(date(1913, 12, 31).to_string(), "31 Dec 1913");
    }
}
