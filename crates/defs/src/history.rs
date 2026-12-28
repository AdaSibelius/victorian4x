//! The values of every measure at the end of each of the last weeks.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

use crate::{Date, Figure, Measure};

/// Shared by all snapshots of a week, and replaced when it is over. Weeks are shared between
/// successive histories, so replacing one copies no values.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct History {
    /// Oldest first.
    weeks: VecDeque<Arc<Week>>,
}

#[derive(Debug, PartialEq)]
pub struct Week {
    /// Weeks since the campaign began.
    pub number: u64,
    /// Its last day.
    pub ends: Date,
    /// Sorted. Shared with the week before while the same things exist.
    measures: Arc<[Measure]>,
    values: Vec<f64>,
}

impl History {
    /// Ten years.
    pub const MOST_WEEKS: usize = 522;

    /// This history and one more week, without what is older than ten years.
    pub fn with_week(&self, number: u64, ends: Date, figures: &BTreeMap<Measure, Figure>) -> Self {
        let mut weeks = self.weeks.clone();
        let known = weeks.back().map(|week| &week.measures);
        let measures = match known {
            Some(known) if known.iter().eq(figures.keys()) => Arc::clone(known),
            _ => figures.keys().copied().collect(),
        };
        weeks.push_back(Arc::new(Week {
            number,
            ends,
            measures,
            values: figures.values().map(|figure| figure.value).collect(),
        }));
        if weeks.len() > Self::MOST_WEEKS {
            weeks.pop_front();
        }
        Self { weeks }
    }

    /// Oldest first.
    pub fn weeks(&self) -> impl DoubleEndedIterator<Item = &Week> {
        self.weeks.iter().map(|week| &**week)
    }
}

impl Week {
    /// `None` when there was nothing to measure yet.
    pub fn value(&self, measure: Measure) -> Option<f64> {
        let index = self.measures.binary_search(&measure).ok()?;
        Some(self.values[index])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CountryId;

    #[test]
    fn history_keeps_ten_years_and_drops_the_oldest_week() {
        let measure = Measure::Treasury(CountryId(0));
        let mut history = History::default();
        for number in 0..530_u32 {
            let value = f64::from(number);
            let figure = Figure {
                value,
                terms: Vec::new(),
            };
            let figures = BTreeMap::from([(measure, figure)]);
            history = history.with_week(number.into(), Date::CAMPAIGN_START, &figures);
        }
        let values: Vec<_> = history.weeks().map(|week| week.value(measure)).collect();
        // 522 weeks are the first count that covers 3,653 days.
        assert_eq!(values.len(), 522);
        assert_eq!(values[0], Some(8.0));
        assert_eq!(values[521], Some(529.0));
        let other = Measure::Treasury(CountryId(1));
        assert_eq!(history.weeks().find_map(|week| week.value(other)), None);
    }
}
