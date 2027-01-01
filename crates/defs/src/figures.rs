//! Every number of one day, packed so that a million of them are quick to fill, read, and free.

use std::borrow::Cow;

use crate::keys::Keys;
use crate::{Measure, Term};

/// A displayed number with the terms that sum to it.
#[derive(Clone, Debug, PartialEq)]
pub struct Figure<'a> {
    pub value: f64,
    pub terms: Cow<'a, [Term]>,
}

/// Figures in a row, before it is known whose they are. Threads fill several at once.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Batch {
    values: Vec<f64>,
    terms: Vec<Term>,
    /// Where the terms of each figure end.
    ends: Vec<u32>,
}

impl Batch {
    /// The next figure: `explain` adds its terms to those of the others, and returns its value.
    pub fn push(&mut self, explain: impl FnOnce(&mut Vec<Term>) -> f64) {
        self.values.push(explain(&mut self.terms));
        let end = u32::try_from(self.terms.len());
        self.ends
            .push(end.expect("a batch has fewer than four billion terms"));
    }

    fn terms(&self, place: usize) -> &[Term] {
        let end_of = |place: usize| self.ends[place] as usize;
        let start = place.checked_sub(1).map_or(0, end_of);
        &self.terms[start..end_of(place)]
    }
}

/// The value and the derivation of every [`Measure`] there is, in the order of the measures. All
/// of them are of the same day.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Figures {
    keys: Keys,
    values: Vec<f64>,
    /// Each with the place of its first figure. Their values have moved to `values`.
    batches: Vec<(usize, Batch)>,
}

impl Figures {
    /// `measures` are sorted, and each has its figure at the same place in `batches`, counted
    /// through all of them.
    pub fn new(measures: &[Measure], batches: Vec<Batch>) -> Self {
        let mut values = Vec::with_capacity(measures.len());
        let batches = batches.into_iter().map(|mut batch| {
            let start = values.len();
            values.append(&mut std::mem::take(&mut batch.values));
            (start, batch)
        });
        let batches = batches.collect();
        assert_eq!(values.len(), measures.len(), "I5: one figure a measure");
        Self {
            keys: Keys::new(measures),
            values,
            batches,
        }
    }

    pub fn count(&self) -> usize {
        self.values.len()
    }

    /// `None` for what is gone, such as a finished project.
    pub fn value(&self, measure: Measure) -> Option<f64> {
        Some(self.values[self.keys.position(measure)?])
    }

    /// The value with its derivation.
    pub fn get(&self, measure: Measure) -> Option<Figure<'_>> {
        Some(self.at(self.keys.position(measure)?))
    }

    fn at(&self, place: usize) -> Figure<'_> {
        let after = self.batches.partition_point(|(start, _)| *start <= place);
        let (start, batch) = &self.batches[after - 1];
        Figure {
            value: self.values[place],
            terms: batch.terms(place - start).into(),
        }
    }

    pub fn measures(&self) -> impl Iterator<Item = Measure> + '_ {
        let kinds = self.keys.kinds();
        kinds.flat_map(|(_, kind)| kind.iter().copied())
    }

    pub fn iter(&self) -> impl Iterator<Item = (Measure, Figure<'_>)> {
        self.measures().zip((0..).map(|place| self.at(place)))
    }

    /// The values from `first` on that are of the same kind. To walk along them is much faster
    /// than to look up each one.
    pub fn values_from(&self, first: Measure) -> impl Iterator<Item = (Measure, f64)> + '_ {
        let (start, measures) = self.keys.from(first);
        let values = self.values[start..].iter().copied();
        measures.iter().copied().zip(values)
    }

    pub(crate) fn keys(&self) -> &Keys {
        &self.keys
    }

    pub(crate) fn values(&self) -> &[f64] {
        &self.values
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cause, GoodId, NodeId};

    fn price(good: u16) -> Measure {
        Measure::Price(NodeId(0), GoodId(good))
    }

    /// The price of each good is the sum of as many terms as its number, in batches of these sizes.
    fn prices(batches: &[u16]) -> Figures {
        let mut goods = 0..batches.iter().sum();
        let measures: Vec<_> = goods.clone().map(price).collect();
        let batches = batches.iter().map(|size| {
            let mut batch = Batch::default();
            for good in goods.by_ref().take(usize::from(*size)) {
                batch.push(|terms| {
                    terms.extend((0..good).map(|amount| term(amount.into())));
                    (0..good).map(f64::from).sum()
                });
            }
            batch
        });
        Figures::new(&measures, batches.collect())
    }

    fn term(amount: f64) -> Term {
        Term {
            cause: Cause::AsSet,
            factor: None,
            amount,
        }
    }

    #[test]
    fn each_figure_keeps_its_own_terms_however_they_are_shared_out() {
        for batches in [&[7][..], &[3, 4], &[1, 0, 5, 1, 0], &[0, 7]] {
            let figures = prices(batches);
            assert_eq!(figures.count(), 7);
            for (good, (measure, figure)) in (0..).zip(figures.iter()) {
                assert_eq!(measure, price(good), "{batches:?}");
                let own: Vec<_> = (0..good).map(|amount| term(amount.into())).collect();
                assert_eq!(*figure.terms, own, "{batches:?}");
                assert_eq!(
                    figure.value,
                    own.iter().map(|term| term.amount).sum::<f64>()
                );
                assert_eq!(figures.value(measure), Some(figure.value));
                assert_eq!(figures.get(measure), Some(figure));
            }
            assert_eq!(figures.get(price(7)), None);
            assert_eq!(Figures::default().value(price(0)), None);
        }
    }

    #[test]
    fn values_follow_from_any_measure_to_the_end_of_its_kind() {
        let found: Vec<_> = prices(&[2, 3]).values_from(price(3)).collect();
        // 0 + 1 + 2, and 3 more.
        assert_eq!(found, [(price(3), 3.0), (price(4), 6.0)]);
        let stock = Measure::Stock(NodeId(0), GoodId(0));
        assert_eq!(prices(&[5]).values_from(stock).count(), 0);
    }
}
