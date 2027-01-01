//! Times of day for people.

use std::time::{Duration, SystemTime};

use chrono::{DateTime, Days, Local, TimeDelta, TimeZone};

/// After about half a year, a day and a month no longer say which year it was.
const MONTHS_TOLD_APART: TimeDelta = TimeDelta::days(180);

/// When a file was written, by the clock of this computer.
pub fn written(at: SystemTime) -> String {
    moment(&DateTime::<Local>::from(at), &Local::now())
}

fn moment<Z: TimeZone>(at: &DateTime<Z>, now: &DateTime<Z>) -> String
where
    Z::Offset: std::fmt::Display,
{
    let (day, today) = (at.date_naive(), now.date_naive());
    let time = at.format("%H:%M");
    if day == today {
        format!("today {time}")
    } else if day.checked_add_days(Days::new(1)) == Some(today) {
        format!("yesterday {time}")
    } else if today - day < MONTHS_TOLD_APART {
        at.format("%-d %b %H:%M").to_string()
    } else {
        at.format("%-d %b %Y").to_string()
    }
}

pub fn ago(since: Duration) -> String {
    match since.as_secs() / 60 {
        0 => "less than a minute ago".to_owned(),
        1 => "1 minute ago".to_owned(),
        minutes => format!("{minutes} minutes ago"),
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;

    use super::*;

    #[test]
    fn a_time_is_told_as_precisely_as_its_age_needs() {
        let on = |year, month, day, hour| {
            let at = Utc.with_ymd_and_hms(year, month, day, hour, 5, 0);
            at.single().expect("there is such a time")
        };
        let now = on(2027, 1, 1, 1);
        assert_eq!(moment(&on(2027, 1, 1, 0), &now), "today 00:05");
        // Two hours ago, but before midnight.
        assert_eq!(moment(&on(2026, 12, 31, 23), &now), "yesterday 23:05");
        assert_eq!(moment(&on(2026, 12, 30, 23), &now), "30 Dec 23:05");
        let summer = on(2027, 7, 1, 12);
        assert_eq!(moment(&now, &summer), "1 Jan 2027");
        // A clock that was set back must not call it yesterday.
        assert_eq!(moment(&on(2027, 1, 2, 1), &now), "2 Jan 01:05");
    }
}
