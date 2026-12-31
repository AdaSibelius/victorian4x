//! Indexed 4-ary min-heap for Dijkstra's frontier over compact `Place` IDs.

use super::standing::Place;

const ARITY: usize = 4;
const ABSENT: u32 = u32::MAX;

#[derive(Clone, Copy, Debug)]
struct Entry {
    key: u64,
    cost: f64,
    place: Place,
}

/// Ordered by `(cost_key(cost), place)` ascending, matching `f64::total_cmp` and tie-breaking by
/// lowest `Place`. Each `Place` appears at most once.
pub(super) struct Frontier {
    entries: Vec<Entry>,
    pos: Vec<u32>,
}

impl Frontier {
    pub(super) fn new(places: usize) -> Self {
        Self {
            entries: Vec::new(),
            pos: vec![ABSENT; places],
        }
    }

    pub(super) fn floor(&self) -> f64 {
        self.entries.first().map_or(f64::INFINITY, |e| e.cost)
    }

    pub(super) fn push_or_decrease(&mut self, place: Place, cost: f64) {
        let entry = Entry {
            key: cost_key(cost),
            cost,
            place,
        };
        let slot = self.pos[place.0 as usize];
        if slot == ABSENT {
            let idx = self.entries.len();
            self.entries.push(entry);
            self.pos[place.0 as usize] = idx as u32;
            self.sift_up(idx);
        } else {
            let idx = slot as usize;
            if entry_lt(entry, self.entries[idx]) {
                self.entries[idx] = entry;
                self.sift_up(idx);
            }
        }
    }

    pub(super) fn pop(&mut self) -> Option<(f64, Place)> {
        let first = *self.entries.first()?;
        self.remove_at(0);
        Some((first.cost, first.place))
    }

    pub(super) fn remove(&mut self, place: Place) {
        let slot = self.pos[place.0 as usize];
        if slot != ABSENT {
            self.remove_at(slot as usize);
        }
    }

    fn remove_at(&mut self, idx: usize) {
        let removed = self.entries.swap_remove(idx);
        self.pos[removed.place.0 as usize] = ABSENT;
        if idx < self.entries.len() {
            let moved = self.entries[idx];
            self.pos[moved.place.0 as usize] = idx as u32;
            if idx > 0 && entry_lt(moved, self.entries[(idx - 1) / ARITY]) {
                self.sift_up(idx);
            } else {
                self.sift_down(idx);
            }
        }
    }

    fn sift_up(&mut self, mut idx: usize) {
        let item = self.entries[idx];
        while idx > 0 {
            let parent = (idx - 1) / ARITY;
            if !entry_lt(item, self.entries[parent]) {
                break;
            }
            let moved = self.entries[parent];
            self.entries[idx] = moved;
            self.pos[moved.place.0 as usize] = idx as u32;
            idx = parent;
        }
        self.entries[idx] = item;
        self.pos[item.place.0 as usize] = idx as u32;
    }

    fn sift_down(&mut self, mut idx: usize) {
        let item = self.entries[idx];
        let len = self.entries.len();
        loop {
            let first = idx * ARITY + 1;
            if first >= len {
                break;
            }
            let end = (first + ARITY).min(len);
            let mut best = first;
            for child in (first + 1)..end {
                if entry_lt(self.entries[child], self.entries[best]) {
                    best = child;
                }
            }
            if !entry_lt(self.entries[best], item) {
                break;
            }
            let moved = self.entries[best];
            self.entries[idx] = moved;
            self.pos[moved.place.0 as usize] = idx as u32;
            idx = best;
        }
        self.entries[idx] = item;
        self.pos[item.place.0 as usize] = idx as u32;
    }
}

fn entry_lt(a: Entry, b: Entry) -> bool {
    (a.key, a.place) < (b.key, b.place)
}

/// Maps every `f64` to a `u64` whose natural order matches `f64::total_cmp`.
fn cost_key(cost: f64) -> u64 {
    let bits = cost.to_bits() as i64;
    ((bits ^ (((bits >> 63) as u64 >> 1) as i64)) as u64) ^ (1u64 << 63)
}

#[cfg(test)]
mod tests {
    use std::collections::BinaryHeap;

    use super::*;
    use crate::graph::Ranked;

    #[test]
    fn frontier_matches_binary_heap_across_push_decrease_remove_and_ties() {
        let mut frontier = Frontier::new(32);
        let mut ref_costs = [f64::INFINITY; 32];
        let mut heap = BinaryHeap::new();
        let ops: &[(u32, f64, bool)] = &[
            (5, 3.0, false),
            (2, 3.0, false),
            (9, 1.5, false),
            (5, 1.5, false),
            (1, 0.0, false),
            (1, -0.0, false),
            (7, 4.0, false),
            (7, f64::INFINITY, true),
            (12, 2.0, false),
            (12, 0.5, false),
            (2, 1.5, false),
            (9, f64::INFINITY, true),
            (15, 1.5, false),
        ];
        for &(id, cost, remove) in ops {
            let place = Place(id);
            if remove {
                frontier.remove(place);
                ref_costs[id as usize] = f64::INFINITY;
            } else {
                frontier.push_or_decrease(place, cost);
                if cost.total_cmp(&ref_costs[id as usize]).is_lt() {
                    ref_costs[id as usize] = cost;
                    heap.push(Ranked {
                        rank: -cost,
                        item: place,
                    });
                }
            }
        }
        loop {
            let expected = loop {
                match heap.pop() {
                    Some(Ranked { rank, item })
                        if ref_costs[item.0 as usize].total_cmp(&-rank).is_eq() =>
                    {
                        ref_costs[item.0 as usize] = f64::INFINITY;
                        break Some((-rank, item));
                    }
                    Some(_) => continue,
                    None => break None,
                }
            };
            assert_eq!(frontier.floor(), expected.map_or(f64::INFINITY, |(c, _)| c));
            let actual = frontier.pop();
            assert_eq!(
                actual.map(|(c, p)| (c.to_bits(), p)),
                expected.map(|(c, p)| (c.to_bits(), p))
            );
            if actual.is_none() {
                break;
            }
        }
    }
}
