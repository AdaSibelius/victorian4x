//! Goods brought together at a building site or yard before they become something else.

use defs::{Cause, Defs, GoodId, Term};

use crate::explain::Sum;
use crate::state::Goods;

pub(crate) fn missing(needed: &Goods, delivered: &Goods) -> Vec<(GoodId, f64)> {
    needed
        .ids()
        .map(|good| (good, needed[good] - delivered[good]))
        .filter(|(_, amount)| *amount > 0.0)
        .collect()
}

/// The share of all work that the goods on site are enough for: the scarcest one decides.
pub(crate) fn supplied(needed: &Goods, delivered: &Goods) -> f64 {
    needed
        .ids()
        .filter(|good| needed[*good] > 0.0)
        .map(|good| delivered[good] / needed[good])
        .fold(1.0, f64::min)
}

/// Share of the needed goods that were delivered, each counted by its cost at base prices.
pub(crate) fn explain_delivered(
    defs: &Defs,
    needed: &Goods,
    delivered: &Goods,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let cost = |good: GoodId| needed[good] * defs.goods[good].base_price;
    let total: f64 = needed.ids().map(cost).sum();
    let mut sum = Sum::new(out);
    for good in needed.ids().filter(|good| needed[*good] > 0.0) {
        let share = (delivered[good] / needed[good]).min(1.0);
        sum.add(Cause::Good(good), share * cost(good) / total);
    }
    sum.total()
}
