//! What a pop's purchases mean for its life.

use defs::{Amount, Cause, Defs, GoodId, PopId, Term};

use super::{basket_cost, reference_wage};
use crate::explain::Sum;
use crate::state::{Pops, State};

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

/// How many times over a worker's wage buys all needs of the people who live on it, at local
/// prices and with the excise on them. The reference wage at base prices buys them once.
pub(crate) fn explain_real_wage(
    state: &State,
    defs: &Defs,
    pop: PopId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let def = &defs.professions[state.pops.profession[pop]];
    let price = &state.nodes.market[state.pops.node[pop]].price;
    let country = state.governor(state.pops.node[pop]);
    let rates = country.map(|country| state.countries.rates[country]);
    let rates = rates.unwrap_or_default();
    // What each unit costs with the excise on it.
    let basic = def
        .basic_needs
        .iter()
        .map(|need| (need, 1.0 + rates.necessities));
    let luxuries = def
        .luxury_needs
        .iter()
        .map(|need| (need, 1.0 + rates.comforts));
    let needs = || basic.clone().chain(luxuries.clone());
    let base = |good: GoodId| defs.goods[good].base_price;
    let per_worker = 1.0 / 1000.0 / defs.economy.labor.workforce_share;
    let at_base = reference_wage(defs, state.pops.profession[pop]);
    let here = needs().map(|(need, excise)| need.amount * price[need.good] * excise);
    let here = here.sum::<f64>() * per_worker;
    let nominal = state.pops.wage[pop] / at_base;
    let mut sum = Sum::new(out);
    sum.add(Cause::Wages, nominal);
    // wage / here = wage / at_base * (1 - (here - at_base) / here), split by good.
    for (need, excise) in needs() {
        let dearer = need.amount * (price[need.good] * excise - base(need.good)) * per_worker;
        sum.add(Cause::Good(need.good), -nominal * dearer / here);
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
