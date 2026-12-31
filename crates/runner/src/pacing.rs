//! Decides when the next day is due. Takes the current time as input, so it needs no clock.

use std::time::{Duration, Instant};

use defs::TickSpeed;

/// Quiet days in a week that can absorb a slow market day.
const CATCH_UP_DAYS: u32 = 6;
/// Even at slow speeds, never keep more lag than this (e.g. after a sleep stall).
const MAX_CATCH_UP: Duration = Duration::from_secs(2);

pub(crate) struct Pacer {
    speed: TickSpeed,
    resume_speed: TickSpeed,
    due: Option<Instant>,
    behind: bool,
}

impl Pacer {
    pub(crate) fn paused() -> Self {
        Self {
            speed: TickSpeed::Pause,
            resume_speed: TickSpeed::X1,
            due: None,
            behind: false,
        }
    }

    pub(crate) fn speed(&self) -> TickSpeed {
        self.speed
    }

    /// When the next day should be ticked; `None` while paused.
    pub(crate) fn due(&self) -> Option<Instant> {
        self.due
    }

    pub(crate) fn set_speed(&mut self, speed: TickSpeed, now: Instant) {
        self.speed = speed;
        if TickSpeed::NUMBERED.contains(&speed) {
            self.resume_speed = speed;
        }
        self.due = interval(speed).map(|wait| now + wait);
        self.behind = false;
    }

    pub(crate) fn toggle_pause(&mut self, now: Instant) {
        let speed = match self.speed {
            TickSpeed::Pause => self.resume_speed,
            _ => TickSpeed::Pause,
        };
        self.set_speed(speed, now);
    }

    /// Schedule the day after one that was just ticked. A slow day keeps up to one week of quiet
    /// days' lag (capped at `MAX_CATCH_UP`) so quiet days catch up, while a long stall is capped
    /// instead of being replayed as an unbounded burst.
    pub(crate) fn ticked(&mut self, now: Instant) {
        self.due = match (self.due, interval(self.speed)) {
            (Some(due), Some(wait)) => {
                // `due == now` is itself an immediate catch-up tick, so subtract one interval.
                let lag = (wait * (CATCH_UP_DAYS - 1)).min(MAX_CATCH_UP);
                let floor = now.checked_sub(lag).unwrap_or(due);
                Some((due + wait).max(floor))
            }
            _ => None,
        };
        self.behind = self.due.is_some_and(|due| due <= now);
    }

    /// True when days can pass faster than a display refreshes, or while catching up after a slow
    /// tick so unread snapshots are skipped instead of starving UI frames.
    pub(crate) fn outruns_ui(&self) -> bool {
        self.behind || matches!(self.speed, TickSpeed::X5 | TickSpeed::RunToInterrupt)
    }
}

/// Real time per simulated day; `None` while paused.
fn interval(speed: TickSpeed) -> Option<Duration> {
    let days_per_second = match speed {
        TickSpeed::Pause => return None,
        TickSpeed::RunToInterrupt => return Some(Duration::ZERO),
        TickSpeed::X1 => 1,
        TickSpeed::X2 => 3,
        TickSpeed::X3 => 10,
        TickSpeed::X4 => 30,
        TickSpeed::X5 => 240,
    };
    Some(Duration::from_secs(1) / days_per_second)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Days ticked in one simulated second when every tick runs exactly on time.
    fn days_in_one_second(speed: TickSpeed) -> u32 {
        let start = Instant::now();
        let mut pacer = Pacer::paused();
        pacer.set_speed(speed, start);
        let mut days = 0;
        // Half a millisecond of slack absorbs intervals rounded to whole nanoseconds.
        let end = start + Duration::from_micros(1_000_500);
        while let Some(due) = pacer.due().filter(|due| *due <= end) {
            pacer.ticked(due);
            days += 1;
        }
        days
    }

    #[test]
    fn numbered_speeds_tick_at_their_documented_rate() {
        // Rates from ADR-012.
        assert_eq!(
            TickSpeed::NUMBERED.map(days_in_one_second),
            [1, 3, 10, 30, 240]
        );
    }

    #[test]
    fn a_long_stall_is_not_replayed_as_a_burst() {
        let start = Instant::now();
        let mut pacer = Pacer::paused();
        pacer.set_speed(TickSpeed::X3, start);
        let woke = start + Duration::from_secs(60);
        // A 60 s stall at X3 misses 600 days; catch-up is bounded to CATCH_UP_DAYS (6).
        for i in 0..CATCH_UP_DAYS {
            pacer.ticked(woke);
            assert!(
                pacer.due().is_some_and(|due| due <= woke),
                "catch-up tick {i} should remain due immediately"
            );
            assert!(pacer.outruns_ui());
        }
        pacer.ticked(woke);
        assert_eq!(pacer.due(), Some(woke + Duration::from_millis(100)));
        assert!(!pacer.outruns_ui());
    }

    #[test]
    fn a_long_stall_at_x1_is_capped_by_max_catch_up() {
        let start = Instant::now();
        let mut pacer = Pacer::paused();
        pacer.set_speed(TickSpeed::X1, start);
        let woke = start + Duration::from_secs(60);
        // At X1 (1 s/day), wait * (CATCH_UP_DAYS - 1) = 5 s exceeds MAX_CATCH_UP (2 s), so
        // only 3 immediate catch-up ticks run (due at woke-2s, woke-1s, woke).
        for i in 0..3 {
            pacer.ticked(woke);
            assert!(
                pacer.due().is_some_and(|due| due <= woke),
                "X1 catch-up tick {i} should remain due immediately"
            );
            assert!(pacer.outruns_ui());
        }
        pacer.ticked(woke);
        assert_eq!(pacer.due(), Some(woke + Duration::from_secs(1)));
        assert!(!pacer.outruns_ui());
    }

    #[test]
    fn unpausing_restores_the_last_numbered_speed() {
        let now = Instant::now();
        let mut pacer = Pacer::paused();
        pacer.toggle_pause(now);
        assert_eq!(pacer.speed(), TickSpeed::X1);
        pacer.set_speed(TickSpeed::X4, now);
        pacer.set_speed(TickSpeed::RunToInterrupt, now);
        pacer.toggle_pause(now);
        assert_eq!((pacer.speed(), pacer.due()), (TickSpeed::Pause, None));
        pacer.toggle_pause(now);
        assert_eq!(pacer.speed(), TickSpeed::X4);
    }

    #[test]
    fn quiet_days_catch_up_after_a_slow_market_day() {
        let quiet = Duration::from_millis(2);
        for (speed, market_day, week_budget) in [
            (
                TickSpeed::X3,
                Duration::from_millis(350),
                Duration::from_millis(705),
            ),
            (
                TickSpeed::X4,
                Duration::from_millis(150),
                Duration::from_millis(238),
            ),
        ] {
            let start = Instant::now();
            let mut pacer = Pacer::paused();
            pacer.set_speed(speed, start);
            let mut now = start;
            for day in 1..=7 {
                let due = pacer.due().expect("running speed has a due time");
                now = due.max(now) + if day == 1 { market_day } else { quiet };
                pacer.ticked(now);
            }
            let elapsed = now.duration_since(start);
            assert!(
                elapsed <= week_budget,
                "{speed:?}: 7-day week took {elapsed:?}, expected <= {week_budget:?}"
            );
        }
    }

    #[test]
    fn outruns_ui_is_true_while_catching_up_and_clears_once_caught_up() {
        let start = Instant::now();
        let mut pacer = Pacer::paused();
        pacer.set_speed(TickSpeed::X3, start);
        assert!(!pacer.outruns_ui());

        // Market day at t=100ms finishes at t=450ms (350ms overrun -> due was 100ms, next 200ms).
        let after_market = start + Duration::from_millis(450);
        pacer.ticked(after_market);
        assert!(pacer.outruns_ui(), "behind after slow market day");

        // Quiet days of 2ms catch up until due > now.
        let mut now = after_market;
        for _ in 0..2 {
            now += Duration::from_millis(2);
            pacer.ticked(now);
            assert!(pacer.outruns_ui(), "still behind while catching up");
        }
        now += Duration::from_millis(2);
        pacer.ticked(now);
        assert!(
            !pacer.outruns_ui(),
            "cleared once next due time is in the future"
        );

        // Changing speed or pausing resets catch-up state immediately.
        pacer.ticked(now + Duration::from_millis(500));
        assert!(pacer.outruns_ui());
        pacer.set_speed(TickSpeed::X3, now + Duration::from_millis(500));
        assert!(!pacer.outruns_ui());
        pacer.ticked(now + Duration::from_millis(1000));
        assert!(pacer.outruns_ui());
        pacer.toggle_pause(now + Duration::from_millis(1000));
        assert!(!pacer.outruns_ui());
    }
}
