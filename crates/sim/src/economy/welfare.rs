//! What a pop's purchases mean for its life.

use defs::{Amount, Cause, Defs, GoodId, PopId, Term};

use super::basket_cost;
use crate::explain::Sum;
use crate::state::Pops;

/// Points for meeting every basic need, and again for buying every luxury a pop would.
const POINTS: f64 = 10.0;
pub(super) const MOST_POINTS: f64 = 2.0 * POINTS;

/// From 0 to 20. Each need counts by its share of the basket's cost at base prices.
pub(crate) fn explain_standard_of_living(
    defs: &Defs,
    pops: &Pops,
    pop: PopId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let def = &defs.professions[pops.profession[pop]];
    let most = defs.economy.population.luxury_baskets_max;
    let mut sum = Sum::new(out);
    for (good, share) in cost_shares(defs, &def.basic_needs, &pops.basic[pop]) {
        sum.add(Cause::BasicNeed(good), POINTS * share);
    }
    for (good, share) in cost_shares(defs, &def.luxury_needs, &pops.luxury[pop]) {
        sum.add(Cause::LuxuryNeed(good), POINTS * share / most);
    }
    sum.total()
}

/// Share of the basic needs met, from 0 to 1.
pub(super) fn basic_needs_met(defs: &Defs, pops: &Pops, pop: PopId) -> f64 {
    let needs = &defs.professions[pops.profession[pop]].basic_needs;
    cost_shares(defs, needs, &pops.basic[pop])
        .map(|(_, share)| share)
        .sum()
}

/// How much each need contributes to the basket, at base prices, times how far it is met.
fn cost_shares<'a>(
    defs: &'a Defs,
    needs: &'a [Amount],
    met: &'a [f64],
) -> impl Iterator<Item = (GoodId, f64)> + 'a {
    let base = defs.goods.iter().map(|good| good.base_price).collect();
    let total = basket_cost(needs, &base);
    needs.iter().zip(met).map(move |(need, met)| {
        let cost = need.amount * defs.goods[need.good].base_price;
        (need.good, cost / total * met)
    })
}
