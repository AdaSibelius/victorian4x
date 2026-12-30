//! One simulated day, as a fixed sequence of stages.

use defs::{Date, Defs, Interrupt};

use crate::state::State;
use crate::{ai, command, diplomacy, economy, forces, government, war};

/// A step of the tick. Systems run in the stage of their cadence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Commands,
    Daily,
    Weekly,
    Monthly,
    Yearly,
    Interrupts,
}

impl Stage {
    /// ADR-003. Replays depend on this order.
    const ORDER: [Self; 6] = [
        Self::Commands,
        Self::Daily,
        Self::Weekly,
        Self::Monthly,
        Self::Yearly,
        Self::Interrupts,
    ];

    /// The stages of the tick that reaches `date`, `day` days after the start.
    fn due(date: Date, day: u64) -> impl Iterator<Item = Self> {
        Self::ORDER.into_iter().filter(move |stage| match stage {
            Self::Commands | Self::Daily | Self::Interrupts => true,
            Self::Weekly => day.is_multiple_of(7),
            Self::Monthly => date.is_first_of_month(),
            Self::Yearly => date.is_new_year(),
        })
    }
}

pub(crate) fn tick_day(state: &mut State, defs: &Defs) -> Option<Interrupt> {
    state.date = state.date.next_day();
    state.days_elapsed += 1;
    let logged = state.log.len();
    let mut interrupt = None;
    for stage in Stage::due(state.date, state.days_elapsed) {
        match stage {
            Stage::Commands => apply_commands(state, defs),
            Stage::Daily => {
                economy::daily(state, defs);
                forces::daily(state, defs);
                diplomacy::daily(state, defs);
                war::daily(state, defs);
            }
            Stage::Weekly => {
                economy::weekly(state, defs);
                diplomacy::weekly(state, defs);
                government::weekly(state, defs);
                ai::weekly(state, defs);
            }
            Stage::Monthly => {
                economy::monthly(state, defs);
                diplomacy::monthly(state, defs);
                government::monthly(state, defs);
                ai::monthly(state, defs);
            }
            Stage::Yearly => {
                economy::yearly(state, defs);
                ai::yearly(state, defs);
            }
            Stage::Interrupts => interrupt = check_interrupts(state, defs, logged),
        }
    }
    interrupt
}

fn apply_commands(state: &mut State, defs: &Defs) {
    let today = state.days_elapsed;
    let first = state.commands.partition_point(|logged| logged.day < today);
    for index in first..state.commands.len() {
        let logged = state.commands[index];
        command::apply(state, defs, logged.command);
    }
}

/// The first urgent news among what happened today, which is everything after `logged` entries, or
/// else the first news.
fn check_interrupts(state: &mut State, defs: &Defs, logged: usize) -> Option<Interrupt> {
    if state.date.is_new_year() {
        state.report(Interrupt::NewYear);
    }
    let today = state.log[logged..].iter().map(|entry| entry.interrupt);
    let news = today.filter(|interrupt| ai::is_news(state, defs, *interrupt));
    let mut urgent = news.clone().filter(|interrupt| interrupt.is_urgent());
    urgent.next().or_else(|| news.clone().next())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn due(year: i32, month: u8, day: u8, elapsed: u64) -> Vec<Stage> {
        let date = Date::new(year, month, day).expect("test date exists");
        Stage::due(date, elapsed).collect()
    }

    #[test]
    fn stages_run_in_the_order_of_adr_003_and_only_when_due() {
        use Stage::{Commands, Daily, Interrupts, Monthly, Weekly, Yearly};
        // Days counted from 1 Jan 1836. 366 = 52 * 7 + 2, so 1 Jan 1837 is not a weekly day.
        assert_eq!(due(1836, 1, 2, 1), [Commands, Daily, Interrupts]);
        assert_eq!(due(1836, 1, 8, 7), [Commands, Daily, Weekly, Interrupts]);
        assert_eq!(due(1836, 2, 1, 31), [Commands, Daily, Monthly, Interrupts]);
        assert_eq!(
            due(1837, 1, 1, 366),
            [Commands, Daily, Monthly, Yearly, Interrupts]
        );
        // 1,827 days reach 1 Jan 1841, and 1,827 = 261 * 7: everything falls on one day.
        assert_eq!(
            due(1841, 1, 1, 1_827),
            [Commands, Daily, Weekly, Monthly, Yearly, Interrupts]
        );
    }
}
