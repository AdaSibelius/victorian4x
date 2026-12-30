//! The values of every measure over the last ten years: week by week for the latest one, and by the
//! quarter before that.

mod keys;
mod slots;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

pub use slots::{Quarter, Week};

use crate::{Date, Figure, Measure};

/// Shared by all snapshots of a week, and replaced when it is over. Successive histories share
/// their weeks and quarters, so replacing one copies no values but those of the latest quarter.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct History {
    /// Oldest first. All of them end before the first of the weeks.
    quarters: VecDeque<Arc<Quarter>>,
    /// Oldest first.
    weeks: VecDeque<Arc<Week>>,
}

impl History {
    /// What sums over a year need, the current week included.
    pub const MOST_WEEKS: usize = 52;
    /// With the weeks, ten years. The latest quarter counts from its first week on.
    pub const MOST_QUARTERS: usize = 36;
    pub const WEEKS_PER_QUARTER: usize = 13;

    /// This history and one more week. The oldest week moves on into the latest quarter once there
    /// are more than [`Self::MOST_WEEKS`], and the oldest quarter goes when there is no room for
    /// a new one.
    pub fn with_week(&self, number: u64, ends: Date, figures: &BTreeMap<Measure, Figure>) -> Self {
        let mut history = self.clone();
        let before = self.weeks.back().map(|week| &**week);
        let week = Week::new(number, ends, figures, before);
        history.weeks.push_back(Arc::new(week));
        if history.weeks.len() > Self::MOST_WEEKS {
            if let Some(oldest) = history.weeks.pop_front() {
                history.downsample(&oldest);
            }
        }
        history
    }

    fn downsample(&mut self, week: &Week) {
        if let Some(latest) = self.quarters.back_mut() {
            if latest.weeks < Self::WEEKS_PER_QUARTER {
                *latest = Arc::new(latest.with(week));
                return;
            }
        }
        self.quarters.push_back(Arc::new(Quarter::opened_by(week)));
        if self.quarters.len() > Self::MOST_QUARTERS {
            self.quarters.pop_front();
        }
    }

    /// The latest weeks, oldest first.
    pub fn weeks(&self) -> impl DoubleEndedIterator<Item = &Week> {
        self.weeks.iter().map(|week| &**week)
    }

    /// What came before them, oldest first.
    pub fn quarters(&self) -> impl DoubleEndedIterator<Item = &Quarter> {
        self.quarters.iter().map(|quarter| &**quarter)
    }
}
