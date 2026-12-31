//! Indexed 4-ary min-heap for Dijkstra's frontier over compact `Place` IDs.

use super::standing::Place;

const ARITY: usize = 4;
const ABSENT: u32 = u32::MAX;

/// SoA layout keeps 8 keys per 64-byte cache line for 4-ary child selection.
/// Ordered by `(cost_key(cost), place)` ascending, matching `f64::total_cmp` and tie-breaking by
/// lowest `Place`. Each `Place` appears at most once.
pub(super) struct Frontier {
    keys: Vec<u64>,
    places: Vec<Place>,
    pos: Vec<u32>,
}

impl Frontier {
    pub(super) fn new(places: usize) -> Self {
        Self {
            keys: Vec::new(),
            places: Vec::new(),
            pos: vec![ABSENT; places],
        }
    }

    pub(super) fn floor(&self) -> f64 {
        self.keys
            .first()
            .map_or(f64::INFINITY, |&key| key_to_cost(key))
    }

    pub(super) fn push_or_decrease(&mut self, place: Place, cost: f64) {
        let key = cost_key(cost);
        let slot = self.pos[place.0 as usize];
        if slot == ABSENT {
            let idx = self.keys.len();
            self.keys.push(key);
            self.places.push(place);
            self.pos[place.0 as usize] = idx as u32;
            self.sift_up(idx);
        } else {
            let idx = slot as usize;
            if self.lt_entry(key, place, idx) {
                self.keys[idx] = key;
                self.sift_up(idx);
            }
        }
    }

    pub(super) fn pop(&mut self) -> Option<(f64, Place)> {
        let key = *self.keys.first()?;
        let place = self.places[0];
        self.pos[place.0 as usize] = ABSENT;
        let last_key = self.keys.pop().expect("non-empty");
        let last_place = self.places.pop().expect("non-empty");
        if !self.keys.is_empty() {
            self.keys[0] = last_key;
            self.places[0] = last_place;
            self.sift_down(0);
        }
        Some((key_to_cost(key), place))
    }

    pub(super) fn remove(&mut self, place: Place) {
        let slot = self.pos[place.0 as usize];
        if slot != ABSENT {
            self.remove_at(slot as usize);
        }
    }

    fn remove_at(&mut self, idx: usize) {
        let removed_place = self.places.swap_remove(idx);
        let _ = self.keys.swap_remove(idx);
        self.pos[removed_place.0 as usize] = ABSENT;
        if idx < self.keys.len() {
            let moved_key = self.keys[idx];
            let moved_place = self.places[idx];
            self.pos[moved_place.0 as usize] = idx as u32;
            if idx > 0 {
                let p = (idx - 1) / ARITY;
                if self.lt_entry(moved_key, moved_place, p) {
                    self.sift_up(idx);
                    return;
                }
            }
            self.sift_down(idx);
        }
    }

    #[inline(always)]
    fn lt_entry(&self, key: u64, place: Place, idx: usize) -> bool {
        let ok = self.keys[idx];
        key < ok || (key == ok && place < self.places[idx])
    }

    fn sift_up(&mut self, mut idx: usize) {
        let key = self.keys[idx];
        let place = self.places[idx];
        while idx > 0 {
            let p = (idx - 1) / ARITY;
            let pk = self.keys[p];
            if key > pk || (key == pk && place >= self.places[p]) {
                break;
            }
            let pp = self.places[p];
            self.keys[idx] = pk;
            self.places[idx] = pp;
            self.pos[pp.0 as usize] = idx as u32;
            idx = p;
        }
        self.keys[idx] = key;
        self.places[idx] = place;
        self.pos[place.0 as usize] = idx as u32;
    }

    fn sift_down(&mut self, mut idx: usize) {
        let key = self.keys[idx];
        let place = self.places[idx];
        let len = self.keys.len();
        loop {
            let c = idx * ARITY + 1;
            if c >= len {
                break;
            }
            let (bk, best) = if c + 3 < len {
                let ks = &self.keys[c..c + 4];
                let (k0, i0) =
                    if ks[1] < ks[0] || (ks[1] == ks[0] && self.places[c + 1] < self.places[c]) {
                        (ks[1], c + 1)
                    } else {
                        (ks[0], c)
                    };
                let (k1, i1) = if ks[3] < ks[2]
                    || (ks[3] == ks[2] && self.places[c + 3] < self.places[c + 2])
                {
                    (ks[3], c + 3)
                } else {
                    (ks[2], c + 2)
                };
                if k1 < k0 || (k1 == k0 && self.places[i1] < self.places[i0]) {
                    (k1, i1)
                } else {
                    (k0, i0)
                }
            } else {
                let mut best = c;
                let mut bk = self.keys[c];
                for child in (c + 1)..len {
                    let ck = self.keys[child];
                    if ck < bk || (ck == bk && self.places[child] < self.places[best]) {
                        bk = ck;
                        best = child;
                    }
                }
                (bk, best)
            };
            if bk > key || (bk == key && self.places[best] >= place) {
                break;
            }
            let bp = self.places[best];
            self.keys[idx] = bk;
            self.places[idx] = bp;
            self.pos[bp.0 as usize] = idx as u32;
            idx = best;
        }
        self.keys[idx] = key;
        self.places[idx] = place;
        self.pos[place.0 as usize] = idx as u32;
    }
}

/// Maps every `f64` to a `u64` whose natural order matches `f64::total_cmp`.
pub(super) fn cost_key(cost: f64) -> u64 {
    let bits = cost.to_bits() as i64;
    ((bits ^ (((bits >> 63) as u64 >> 1) as i64)) as u64) ^ (1u64 << 63)
}

pub(super) fn key_to_cost(key: u64) -> f64 {
    let x = key ^ (1u64 << 63);
    let mask = if (x >> 63) != 0 { u64::MAX >> 1 } else { 0 };
    f64::from_bits(x ^ mask)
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
