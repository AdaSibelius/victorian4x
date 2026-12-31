//! Per-good 4-ary priority queues of market calls for `Exchange`, topped by an indexed heap of at
//! most one entry per good so heap operations touch 4-byte `Place` IDs and O(N) startup heapifies.

mod top;

use defs::GoodId;

use super::frontier::{cost_key, key_to_cost};
use super::standing::Place;
use top::{min_child, TopHeap, ARITY};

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
    ready: GoodHeaps,
    waiting: GoodHeaps,
}

impl CallQueue {
    pub(super) fn new(goods: usize) -> Self {
        Self {
            ready: GoodHeaps::new(goods),
            waiting: GoodHeaps::new(goods),
        }
    }

    pub(super) fn push_initial(&mut self, call: Call) {
        debug_assert!(!call.waits);
        self.ready.by_good[usize::from(call.good.0)].push_raw(!cost_key(call.profit), call.market);
    }

    pub(super) fn finish_init(&mut self) {
        self.ready.finish_init();
    }

    pub(super) fn push(&mut self, call: Call) {
        let inv = !cost_key(call.profit);
        let heap = if call.waits {
            &mut self.waiting
        } else {
            &mut self.ready
        };
        heap.push(call.good.0, inv, call.market);
    }

    pub(super) fn pop(&mut self) -> Option<Call> {
        if let Some((inv, good, market)) = self.ready.pop() {
            return Some(decode(inv, good, market, false));
        }
        self.waiting
            .pop()
            .map(|(inv, good, market)| decode(inv, good, market, true))
    }

    /// Profit of the next call with the same `waits` flag, or `0.0` if none exists.
    pub(super) fn next_profit(&self, waits: bool) -> f64 {
        let heap = if waits { &self.waiting } else { &self.ready };
        heap.top.keys.first().map_or(0.0, |&inv| key_to_cost(!inv))
    }
}

fn decode(inv: u64, good: u16, market: Place, waits: bool) -> Call {
    Call {
        waits,
        profit: key_to_cost(!inv),
        good: GoodId(good),
        market,
    }
}

struct GoodHeaps {
    by_good: Vec<GoodHeap>,
    top: TopHeap,
}

impl GoodHeaps {
    fn new(goods: usize) -> Self {
        Self {
            by_good: (0..goods).map(|_| GoodHeap::default()).collect(),
            top: TopHeap::new(goods),
        }
    }

    fn finish_init(&mut self) {
        for (g, heap) in self.by_good.iter_mut().enumerate() {
            if let Some(&root) = heap.heapify() {
                self.top.upsert(g as u16, root);
            }
        }
    }

    fn push(&mut self, good: u16, inv: u64, market: Place) {
        let heap = &mut self.by_good[usize::from(good)];
        let old_root = heap.inv_profits.first().copied();
        heap.push(inv, market);
        if old_root.is_none_or(|old| inv < old) {
            self.top.upsert(good, inv);
        }
    }

    fn pop(&mut self) -> Option<(u64, u16, Place)> {
        let good = *self.top.goods.first()?;
        let heap = &mut self.by_good[usize::from(good)];
        let (inv, market) = heap.pop().expect("top points to non-empty good heap");
        match heap.inv_profits.first() {
            Some(&next_inv) => self.top.replace_root(next_inv),
            None => self.top.pop_root(),
        }
        Some((inv, good, market))
    }
}

/// 4-ary min-heap ordered by `(!cost_key(profit), market)` ascending.
#[derive(Default)]
struct GoodHeap {
    inv_profits: Vec<u64>,
    markets: Vec<Place>,
}

impl GoodHeap {
    fn push_raw(&mut self, inv: u64, market: Place) {
        self.inv_profits.push(inv);
        self.markets.push(market);
    }

    fn heapify(&mut self) -> Option<&u64> {
        let len = self.inv_profits.len();
        if len > 1 {
            for idx in (0..=(len - 2) / ARITY).rev() {
                self.sift_down(idx);
            }
        }
        self.inv_profits.first()
    }

    fn push(&mut self, inv: u64, market: Place) {
        let mut idx = self.inv_profits.len();
        self.push_raw(inv, market);
        while idx > 0 {
            let p = (idx - 1) / ARITY;
            let pk = self.inv_profits[p];
            if inv > pk || (inv == pk && market >= self.markets[p]) {
                break;
            }
            self.inv_profits[idx] = pk;
            self.markets[idx] = self.markets[p];
            idx = p;
        }
        self.inv_profits[idx] = inv;
        self.markets[idx] = market;
    }

    fn pop(&mut self) -> Option<(u64, Place)> {
        let first_p = *self.inv_profits.first()?;
        let first_m = self.markets[0];
        let last_p = self.inv_profits.pop().expect("non-empty");
        let last_m = self.markets.pop().expect("non-empty");
        if !self.inv_profits.is_empty() {
            self.inv_profits[0] = last_p;
            self.markets[0] = last_m;
            self.sift_down(0);
        }
        Some((first_p, first_m))
    }

    fn sift_down(&mut self, mut idx: usize) {
        let key = self.inv_profits[idx];
        let market = self.markets[idx];
        let len = self.inv_profits.len();
        loop {
            let c = idx * ARITY + 1;
            if c >= len {
                break;
            }
            let (bk, best) = min_child(&self.inv_profits, &self.markets, c, len);
            if bk > key || (bk == key && self.markets[best] >= market) {
                break;
            }
            self.inv_profits[idx] = bk;
            self.markets[idx] = self.markets[best];
            idx = best;
        }
        self.inv_profits[idx] = key;
        self.markets[idx] = market;
    }
}

#[cfg(test)]
mod tests;
