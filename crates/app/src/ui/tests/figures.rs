//! Snapshots with other numbers than the simulation gave them.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::Arc;

use defs::{Batch, Figure, Figures, Measure, Snapshot};

/// `figures` are in the order of their measures.
pub fn packed<'a>(figures: impl IntoIterator<Item = (Measure, Figure<'a>)>) -> Figures {
    let (mut measures, mut batch) = (Vec::new(), Batch::default());
    for (measure, figure) in figures {
        measures.push(measure);
        batch.push(|terms| {
            terms.extend_from_slice(&figure.terms);
            figure.value
        });
    }
    Figures::new(&measures, vec![batch])
}

/// The same terms, with the values that `value` gives instead of those there were.
pub fn revalue(snapshot: &mut Snapshot, value: impl Fn(Measure, f64) -> f64) {
    let figures = snapshot.figures.iter().map(|(measure, figure)| {
        let value = value(measure, figure.value);
        (measure, Figure { value, ..figure })
    });
    snapshot.figures = Arc::new(packed(figures));
}

pub fn set(snapshot: &mut Snapshot, measure: Measure, value: f64) {
    assert!(snapshot.figures.value(measure).is_some(), "{measure:?}");
    revalue(snapshot, |it, old| if it == measure { value } else { old });
}

/// Figures that need not be there yet, without terms.
pub fn put(snapshot: &mut Snapshot, values: impl IntoIterator<Item = (Measure, f64)>) {
    let mut figures: BTreeMap<_, _> = snapshot.figures.iter().collect();
    figures.extend(values.into_iter().map(|(measure, value)| {
        let terms = Cow::default();
        (measure, Figure { value, terms })
    }));
    snapshot.figures = Arc::new(packed(figures));
}

pub fn remove(snapshot: &mut Snapshot, gone: &[Measure]) {
    for measure in gone {
        assert!(snapshot.figures.value(*measure).is_some(), "{measure:?}");
    }
    let left = snapshot.figures.iter();
    let left = left.filter(|(measure, _)| !gone.contains(measure));
    snapshot.figures = Arc::new(packed(left));
}
