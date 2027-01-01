//! The order of the rows of a table.

use std::cmp::Ordering;
use std::thread;

use super::{first_of, Cell};
use crate::facts::Facts;

/// Rows that one thread looks at. Only the markets of the World are more than that, which make four
/// shares on Earth.
const SHARE: usize = 32_000;

/// The column a table is sorted by, kept by egui between frames.
#[derive(Clone, Copy, PartialEq)]
pub struct Sort {
    pub column: usize,
    pub descending: bool,
}

/// The rows by their place in `rows`. Equal ones stay as they were, and empty cells come last in
/// either order. Each cell is read once, since comparing two rows by looking up their figures
/// takes longer than anything else in a frame.
pub fn order<R: Sync>(
    facts: Facts<'_>,
    cell: &Cell<R>,
    rows: &[R],
    descending: bool,
) -> Vec<usize> {
    let by_text = |text: &(dyn Fn(&R) -> Option<String> + Sync)| {
        sorted(rows, text, |a, b| a.cmp(b), descending)
    };
    let by_number = |number: &(dyn Fn(&R) -> Option<f64> + Sync)| {
        sorted(rows, number, f64::total_cmp, descending)
    };
    match cell {
        Cell::Text(of) => by_text(&|row| Some(of(facts, row))),
        Cell::Name(of) => by_text(&|row| Some(of(facts, row)?.0)),
        Cell::Names(of) => by_text(&|row| Some(first_of(&of(facts, row)?.0))),
        Cell::Titled(of, _) => by_text(&|row| Some(of(row).to_owned())),
        Cell::Extent(of) => by_number(&|row| Some(of(row).amount)),
        Cell::Number(of) => by_number(&|row| facts.telling_value(of(facts, row)?)),
        Cell::Control(_) => (0..rows.len()).collect(),
    }
}

/// What one thread found in its share of the rows, each with its place.
struct Share<K> {
    told: Vec<(K, usize)>,
    empty: Vec<usize>,
}

fn sorted<R: Sync, K: Send>(
    rows: &[R],
    key: impl Fn(&R) -> Option<K> + Sync,
    compare: impl Fn(&K, &K) -> Ordering + Sync,
    descending: bool,
) -> Vec<usize> {
    let compare = |(a, _): &(K, usize), (b, _): &(K, usize)| {
        let order = compare(a, b);
        if descending {
            order.reverse()
        } else {
            order
        }
    };
    let look_at = |(share, rows): (usize, &[R])| {
        let (mut told, mut empty) = (Vec::with_capacity(rows.len()), Vec::new());
        for (row, place) in rows.iter().zip(share * SHARE..) {
            match key(row) {
                Some(key) => told.push((key, place)),
                None => empty.push(place),
            }
        }
        told.sort_by(compare);
        Share { told, empty }
    };
    let mut shares = rows.chunks(SHARE).enumerate();
    let first = shares.next().unwrap_or_default();
    let mut all = thread::scope(|threads| {
        let others = shares.map(|share| threads.spawn(move || look_at(share)));
        let others: Vec<_> = others.collect();
        let mut all = look_at(first);
        all.told.reserve_exact(rows.len() - all.told.len());
        for other in others {
            let other = other.join().expect("reading figures does not panic");
            all.told.extend(other.told);
            all.empty.extend(other.empty);
        }
        all
    });
    // The shares are in order already, which makes this little work.
    all.told.sort_by(compare);
    let told = all.told.into_iter().map(|(_, place)| place);
    told.chain(all.empty).collect()
}
