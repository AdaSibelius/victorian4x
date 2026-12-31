//! Priority queue of market calls for `Exchange`, split by `waits` and stored in SoA arrays so
//! 4-ary child selection touches one cache line of `inv_profits` and skips `ids` unless tied.

use defs::GoodId;

use super::frontier::{cost_key, key_to_cost};
use super::standing::Place;

const ARITY: usize = 4;

#[derive(Clone, Copy, Debug)]
pub(super) struct Call {
    pub(super) waits: bool,
    /// Pounds per ton. What it was when last looked at, which is never less than it is now.
    pub(super) profit: f64,
    pub(super) good: GoodId,
    /// One of the places at the market's node.
    pub(super) market: Place,
}

pub(super) struct CallQueue {
    ready: Heap,
    waiting: Heap,
}

impl CallQueue {
    pub(super) fn new() -> Self {
        Self {
            ready: Heap::default(),
            waiting: Heap::default(),
        }
    }

    pub(super) fn push(&mut self, call: Call) {
        let inv_profit = !cost_key(call.profit);
        let id = (u64::from(call.good.0) << 32) | u64::from(call.market.0);
        if call.waits {
            self.waiting.push(inv_profit, id);
        } else {
            self.ready.push(inv_profit, id);
        }
    }

    pub(super) fn pop(&mut self) -> Option<Call> {
        if let Some((inv_profit, id)) = self.ready.pop() {
            return Some(decode(inv_profit, id, false));
        }
        self.waiting
            .pop()
            .map(|(inv_profit, id)| decode(inv_profit, id, true))
    }

    /// Profit of the next call with the same `waits` flag, or `0.0` if none exists.
    pub(super) fn next_profit(&self, waits: bool) -> f64 {
        let heap = if waits { &self.waiting } else { &self.ready };
        heap.inv_profits
            .first()
            .map_or(0.0, |&inv| key_to_cost(!inv))
    }
}

fn decode(inv_profit: u64, id: u64, waits: bool) -> Call {
    Call {
        waits,
        profit: key_to_cost(!inv_profit),
        good: GoodId((id >> 32) as u16),
        market: Place(id as u32),
    }
}

#[derive(Default)]
struct Heap {
    /// `!cost_key(profit)` so higher profit sorts first.
    inv_profits: Vec<u64>,
    /// `(u64::from(good.0) << 32) | u64::from(market.0)` so lowest IDs sort first.
    ids: Vec<u64>,
}

impl Heap {
    fn push(&mut self, inv_profit: u64, id: u64) {
        let mut idx = self.inv_profits.len();
        self.inv_profits.push(inv_profit);
        self.ids.push(id);
        while idx > 0 {
            let parent = (idx - 1) / ARITY;
            let pk = self.inv_profits[parent];
            if inv_profit > pk || (inv_profit == pk && id >= self.ids[parent]) {
                break;
            }
            self.inv_profits[idx] = pk;
            self.ids[idx] = self.ids[parent];
            idx = parent;
        }
        self.inv_profits[idx] = inv_profit;
        self.ids[idx] = id;
    }

    fn pop(&mut self) -> Option<(u64, u64)> {
        let first_p = *self.inv_profits.first()?;
        let first_id = self.ids[0];
        let last_p = self.inv_profits.pop().expect("non-empty");
        let last_id = self.ids.pop().expect("non-empty");
        if !self.inv_profits.is_empty() {
            let len = self.inv_profits.len();
            let mut idx = 0;
            loop {
                let c = idx * ARITY + 1;
                if c >= len {
                    break;
                }
                let (bk, best) = if c + 3 < len {
                    let ks = &self.inv_profits[c..c + 4];
                    let (k0, i0) =
                        if ks[1] < ks[0] || (ks[1] == ks[0] && self.ids[c + 1] < self.ids[c]) {
                            (ks[1], c + 1)
                        } else {
                            (ks[0], c)
                        };
                    let (k1, i1) =
                        if ks[3] < ks[2] || (ks[3] == ks[2] && self.ids[c + 3] < self.ids[c + 2]) {
                            (ks[3], c + 3)
                        } else {
                            (ks[2], c + 2)
                        };
                    if k1 < k0 || (k1 == k0 && self.ids[i1] < self.ids[i0]) {
                        (k1, i1)
                    } else {
                        (k0, i0)
                    }
                } else {
                    let mut best = c;
                    let mut bk = self.inv_profits[c];
                    for child in (c + 1)..len {
                        let ck = self.inv_profits[child];
                        if ck < bk || (ck == bk && self.ids[child] < self.ids[best]) {
                            bk = ck;
                            best = child;
                        }
                    }
                    (bk, best)
                };
                if bk > last_p || (bk == last_p && self.ids[best] >= last_id) {
                    break;
                }
                self.inv_profits[idx] = bk;
                self.ids[idx] = self.ids[best];
                idx = best;
            }
            self.inv_profits[idx] = last_p;
            self.ids[idx] = last_id;
        }
        Some((first_p, first_id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn call_queue_round_trips_profit_and_matches_waits_profit_id_order() {
        let mut queue = CallQueue::new();
        let samples = [
            Call {
                waits: true,
                profit: 10.0,
                good: GoodId(0),
                market: Place(1),
            },
            Call {
                waits: false,
                profit: 5.0,
                good: GoodId(2),
                market: Place(3),
            },
            Call {
                waits: false,
                profit: 5.0,
                good: GoodId(1),
                market: Place(9),
            },
            Call {
                waits: false,
                profit: 5.0,
                good: GoodId(1),
                market: Place(2),
            },
            Call {
                waits: false,
                profit: 12.25,
                good: GoodId(4),
                market: Place(0),
            },
            Call {
                waits: false,
                profit: 0.0,
                good: GoodId(0),
                market: Place(0),
            },
            Call {
                waits: true,
                profit: -0.5,
                good: GoodId(0),
                market: Place(0),
            },
        ];
        for call in samples {
            queue.push(call);
        }
        let popped: Vec<_> = std::iter::from_fn(|| queue.pop()).collect();
        let order: Vec<_> = popped
            .iter()
            .map(|c| (c.waits, c.profit.to_bits(), c.good, c.market))
            .collect();
        assert_eq!(
            order,
            [
                (false, 12.25f64.to_bits(), GoodId(4), Place(0)),
                (false, 5.0f64.to_bits(), GoodId(1), Place(2)),
                (false, 5.0f64.to_bits(), GoodId(1), Place(9)),
                (false, 5.0f64.to_bits(), GoodId(2), Place(3)),
                (false, 0.0f64.to_bits(), GoodId(0), Place(0)),
                (true, 10.0f64.to_bits(), GoodId(0), Place(1)),
                (true, (-0.5f64).to_bits(), GoodId(0), Place(0)),
            ]
        );
    }
}
