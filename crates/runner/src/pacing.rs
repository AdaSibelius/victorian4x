//! Decides when the next day is due. Takes the current time as input, so it needs no clock.

use std::time::{Duration, Instant};

use defs::TickSpeed;

pub(crate) struct Pacer {
    speed: TickSpeed,
    resume_speed: TickSpeed,
    due: Option<Instant>,
}

impl Pacer {
    pub(crate) fn paused() -> Self {
        Self {
            speed: TickSpeed::Pause,
            resume_speed: TickSpeed::X1,
            due: None,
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
    }

    pub(crate) fn toggle_pause(&mut self, now: Instant) {
        let speed = match self.speed {
            TickSpeed::Pause => self.resume_speed,
            _ => TickSpeed::Pause,
        };
        self.set_speed(speed, now);
    }

    /// Schedule the day after one that was just ticked. A late tick keeps the average rate,
    /// but a long stall is dropped instead of being replayed as a burst.
    pub(crate) fn ticked(&mut self, now: Instant) {
        self.due = match (self.due, interval(self.speed)) {
            (Some(due), Some(wait)) => Some((due + wait).max(now)),
            _ => None,
        };
    }

    /// True when days can pass faster than a display refreshes.
    pub(crate) fn outruns_ui(&self) -> bool {
        matches!(self.speed, TickSpeed::X5 | TickSpeed::RunToInterrupt)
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
        pacer.ticked(woke);
        assert_eq!(pacer.due(), Some(woke));
        pacer.ticked(woke);
        assert_eq!(pacer.due(), Some(woke + Duration::from_millis(100)));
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
}
