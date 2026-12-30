//! When each kind of problem started and ended, for the event log and the alert sound.

use std::collections::BTreeMap;
use std::sync::Arc;

use defs::Date;

use super::problems;
use crate::facts::Facts;

/// A problem is over once it has not come back for this long. Many come and go with each market,
/// and would fill the log.
const QUIET_DAYS: u64 = 28;

#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub date: Date,
    pub kind: &'static str,
    pub text: String,
}

/// What the player has been told. Like the rest of the shell, it is not saved.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProblemLog {
    /// The day of the latest look.
    looked: Option<u64>,
    /// Problems that are not over, and the last day on which each was there.
    running: BTreeMap<&'static str, u64>,
    started: usize,
    /// Oldest first.
    changes: Arc<Vec<Change>>,
}

impl ProblemLog {
    /// Call with every snapshot. Only the first of a day counts.
    pub fn observe(&mut self, facts: Facts<'_>) {
        let (today, date) = (facts.snapshot.days_elapsed, facts.snapshot.date);
        if self.looked.replace(today) == Some(today) {
            return;
        }
        for problem in problems(facts).iter() {
            let kind = problem.kind;
            if self.running.insert(kind, today).is_none() {
                self.started += 1;
                let text = format!("{kind}: {}.", problem.extent);
                Arc::make_mut(&mut self.changes).push(Change { date, kind, text });
            }
        }
        let is_over = |_: &&str, last: &mut u64| today - *last >= QUIET_DAYS;
        for (kind, _) in self.running.extract_if(.., is_over) {
            let text = format!("{kind}: over for four weeks.");
            Arc::make_mut(&mut self.changes).push(Change { date, kind, text });
        }
    }

    /// How many have started so far.
    pub fn started(&self) -> usize {
        self.started
    }

    pub fn changes(&self) -> Arc<Vec<Change>> {
        Arc::clone(&self.changes)
    }
}
