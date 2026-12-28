//! Pure deterministic simulation core for Iron Ledger.

use std::sync::Arc;

use defs::{Date, Interrupt, LogEntry, Snapshot, TickSpeed};

/// The whole simulation state. Only [`World::tick_day`] advances it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct World {
    date: Date,
    days_elapsed: u64,
    log: Arc<Vec<LogEntry>>,
}

impl World {
    pub fn new(start: Date) -> Self {
        Self {
            date: start,
            days_elapsed: 0,
            log: Arc::default(),
        }
    }

    /// Advance one day, returning the interrupt raised by it, if any.
    pub fn tick_day(&mut self) -> Option<Interrupt> {
        self.date = self.date.next_day();
        self.days_elapsed += 1;
        let interrupt = self.date.is_new_year().then_some(Interrupt::NewYear);
        if let Some(interrupt) = interrupt {
            Arc::make_mut(&mut self.log).push(LogEntry {
                date: self.date,
                interrupt,
            });
        }
        interrupt
    }

    /// `speed` belongs to whoever drives the world; it is passed through for display.
    pub fn snapshot(&self, speed: TickSpeed) -> Snapshot {
        Snapshot {
            date: self.date,
            days_elapsed: self.days_elapsed,
            speed,
            log: Arc::clone(&self.log),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_year_of_ticks_raises_one_interrupt_on_new_years_day() {
        let mut world = World::new(Date::CAMPAIGN_START);
        // 1836 is a leap year: 366 ticks reach 1 Jan 1837, and only the last one interrupts.
        for day in 1..=365 {
            assert_eq!(world.tick_day(), None, "day {day}");
        }
        assert_eq!(world.tick_day(), Some(Interrupt::NewYear));

        let snapshot = world.snapshot(TickSpeed::Pause);
        let new_year = Date::new(1837, 1, 1).expect("valid date");
        assert_eq!(snapshot.date, new_year);
        assert_eq!(snapshot.days_elapsed, 366);
        assert_eq!(
            *snapshot.log,
            [LogEntry {
                date: new_year,
                interrupt: Interrupt::NewYear
            }]
        );
    }

    #[test]
    fn a_published_snapshot_does_not_change_when_the_world_moves_on() {
        let mut world = World::new(Date::CAMPAIGN_START);
        let before = world.snapshot(TickSpeed::X1);
        for _ in 0..366 {
            world.tick_day();
        }
        assert_eq!(before.date, Date::CAMPAIGN_START);
        assert!(before.log.is_empty());
    }
}
