//! The order of the rows of a table.

use std::cmp::Ordering;
use std::thread;

use super::{first_of, Cell};
use crate::facts::Facts;

/// Rows that one thread looks at. Only the markets of the World are more than that.
const SHARE: usize = 30_000;

/// The column a table is sorted by, kept by egui between frames.
#[derive(Clone, Copy, PartialEq)]
pub struct Sort {
    pub column: usize,
    pub descending: bool,
}

/// What a cell is sorted by.
enum Key {
    Text(String),
    Number(f64),
    Nothing,
}

/// The rows by their place in `rows`. Equal ones stay as they were. Each cell is read once, since
/// comparing two rows by looking up their figures takes longer than anything else in a frame.
pub fn order<R: Sync>(
    facts: Facts<'_>,
    cell: &Cell<R>,
    rows: &[R],
    descending: bool,
) -> Vec<usize> {
    let keys = keys(facts, cell, rows);
    let mut order: Vec<usize> = (0..rows.len()).collect();
    order.sort_by(|a, b| compare(&keys[*a], &keys[*b], descending));
    order
}

fn keys<R: Sync>(facts: Facts<'_>, cell: &Cell<R>, rows: &[R]) -> Vec<Key> {
    let look_at =
        |rows: &[R]| -> Vec<Key> { rows.iter().map(|row| key(facts, cell, row)).collect() };
    let mut shares = rows.chunks(SHARE);
    let first = shares.next().unwrap_or_default();
    thread::scope(|threads| {
        let others = shares.map(|rows| threads.spawn(|| look_at(rows)));
        let others: Vec<_> = others.collect();
        let mut keys = look_at(first);
        for other in others {
            keys.extend(other.join().expect("reading figures does not panic"));
        }
        keys
    })
}

fn key<R>(facts: Facts<'_>, cell: &Cell<R>, row: &R) -> Key {
    let text = |text| Key::Text(text);
    let number = |number| Key::Number(number);
    match cell {
        Cell::Text(of) => text(of(facts, row)),
        Cell::Name(of) => of(facts, row).map_or(Key::Nothing, |(name, _)| text(name)),
        Cell::Names(of) => of(facts, row).map_or(Key::Nothing, |(names, _)| text(first_of(&names))),
        Cell::Titled(of, _) => text(of(row).to_owned()),
        Cell::Extent(of) => number(of(row).amount),
        Cell::Number(of) => {
            let value = of(facts, row).and_then(|measure| facts.telling_value(measure));
            value.map_or(Key::Nothing, number)
        }
        Cell::Control(_) => Key::Nothing,
    }
}

/// Empty cells come last in either order.
fn compare(a: &Key, b: &Key, descending: bool) -> Ordering {
    let order = match (a, b) {
        (Key::Text(a), Key::Text(b)) => a.cmp(b),
        (Key::Number(a), Key::Number(b)) => a.total_cmp(b),
        (a, b) => return matches!(a, Key::Nothing).cmp(&matches!(b, Key::Nothing)),
    };
    if descending {
        order.reverse()
    } else {
        order
    }
}
