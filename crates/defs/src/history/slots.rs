//! One week of the history, and one quarter made of such weeks.

use std::collections::BTreeMap;

use super::keys::Keys;
use crate::{Date, Downsample, Figure, Measure};

#[derive(Debug, PartialEq)]
pub struct Week {
    /// Weeks since the campaign began.
    pub number: u64,
    /// Its last day.
    pub ends: Date,
    pub(super) keys: Keys,
    values: Vec<f64>,
}

/// Up to thirteen weeks in a row. The latest quarter grows until it has all of them.
#[derive(Clone, Debug, PartialEq)]
pub struct Quarter {
    /// The numbers of its first and last week.
    pub first: u64,
    pub last: u64,
    /// The last day of its first week, and its own last day.
    pub first_ends: Date,
    pub ends: Date,
    pub(super) weeks: usize,
    keys: Keys,
    /// The latest value where that is what counts, and otherwise the sum.
    totals: Vec<f64>,
    /// Weeks with a value, for each measure: things come and go within a quarter.
    counts: Vec<u8>,
}

impl Week {
    pub(super) fn new(
        number: u64,
        ends: Date,
        figures: &BTreeMap<Measure, Figure>,
        before: Option<&Self>,
    ) -> Self {
        let entries = figures.iter();
        let (sorted, values): (Vec<_>, Vec<_>) = entries
            .map(|(measure, figure)| (*measure, figure.value))
            .unzip();
        Self {
            number,
            ends,
            keys: Keys::new(&sorted, before.map(|week| &week.keys)),
            values,
        }
    }

    /// `None` when there was nothing to measure yet.
    pub fn value(&self, measure: Measure) -> Option<f64> {
        Some(self.values[self.keys.position(measure)?])
    }
}

impl Quarter {
    pub(super) fn opened_by(week: &Week) -> Self {
        Self {
            first: week.number,
            last: week.number,
            first_ends: week.ends,
            ends: week.ends,
            weeks: 1,
            keys: week.keys.clone(),
            totals: week.values.clone(),
            counts: vec![1; week.values.len()],
        }
    }

    /// This quarter with the week that follows it.
    pub(super) fn with(&self, week: &Week) -> Self {
        let keys = self.keys.union(&week.keys);
        let mut totals = vec![0.0; keys.len()];
        let mut counts = vec![0; keys.len()];
        for (start, kind) in keys.kinds() {
            let totals = &mut totals[start..];
            let counts = &mut counts[start..];
            self.keys.places_in(kind).for_each(|(place, known)| {
                totals[place] = self.totals[known];
                counts[place] = self.counts[known];
            });
            let rule = kind[0].downsample();
            week.keys.places_in(kind).for_each(|(place, known)| {
                let value = week.values[known];
                totals[place] = match rule {
                    Downsample::Last => value,
                    Downsample::Sum | Downsample::Mean => totals[place] + value,
                };
                counts[place] += 1;
            });
        }
        Self {
            first: self.first,
            last: week.number,
            first_ends: self.first_ends,
            ends: week.ends,
            weeks: self.weeks + 1,
            keys,
            totals,
            counts,
        }
    }

    /// The sum, the mean, or the last of its weeks, as [`Measure::downsample`] says.
    pub fn value(&self, measure: Measure) -> Option<f64> {
        let place = self.keys.position(measure)?;
        Some(match measure.downsample() {
            Downsample::Sum | Downsample::Last => self.totals[place],
            Downsample::Mean => self.totals[place] / f64::from(self.counts[place]),
        })
    }

    /// The same, but for a sum, its average week: a number to set beside those of single weeks.
    pub fn typical_week(&self, measure: Measure) -> Option<f64> {
        let place = self.keys.position(measure)?;
        Some(match measure.downsample() {
            Downsample::Last => self.totals[place],
            Downsample::Sum | Downsample::Mean => {
                self.totals[place] / f64::from(self.counts[place])
            }
        })
    }
}
