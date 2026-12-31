//! Weekly clearing of one node's market: prices and rationing.

use std::collections::BTreeMap;

use defs::{BuildingId, Cause, Defs, GoodId, IdVec, NodeId, Term};

use super::labor::Payroll;
use super::land::own_harvest;
use super::orders::{self, Order, Priority};
use super::roster::Roster;
use super::settlement::{deliver, pay, pay_producers};
use crate::explain::Sum;
use crate::state::{no_goods, Goods, Market, State};

pub(super) fn clear(
    state: &mut State,
    defs: &Defs,
    roster: &Roster,
    payroll: &Payroll,
    node: NodeId,
) {
    let mut orders = orders::collect(state, defs, roster, payroll, node);
    let old_price = &state.nodes.market[node].price;
    orders::limit_to_funds(&mut orders, old_price, state, payroll);

    let offers = offers(state, roster, node);
    let mut supply = no_goods(defs);
    for ((good, _), amount) in &offers {
        supply[*good] += amount;
    }
    let mut demand = no_goods(defs);
    let mut by_class = Priority::ORDER.map(|_| no_goods(defs));
    for order in &orders {
        demand[order.good] += order.amount;
        by_class[order.priority() as usize][order.good] += order.amount;
    }
    let level = state.nodes.level[node];
    let market = &mut state.nodes.market[node];
    market.level = level;
    market.previous_price = market.price.clone();
    market.demand = demand;
    market.supply = supply;
    market.offers = offers;
    market.orders = by_class;
    for good in defs.goods.ids() {
        market.price[good] = explain_price(defs, market, good, None);
    }

    let new_price = &state.nodes.market[node].price;
    orders::limit_to_funds(&mut orders, new_price, state, payroll);
    ration(&state.nodes.market[node].supply, &mut orders);
    state.nodes.market[node].sold = total(defs, &orders);

    for pop in &roster.pops[node] {
        let own = own_harvest(state, defs, *pop);
        state.pops.basic[*pop].fill(own);
        state.pops.luxury[*pop].fill(0.0);
    }
    for order in &orders {
        pay(state, node, order);
        deliver(state, defs, node, order);
    }
    pay_producers(state, defs, roster, node);
}

/// ADR-006: `target = base * (1 + swing * ratio); price += speed * (target - price)`, written
/// as distances from the normal price. That is the base price at the price level of the country
/// (ADR-063). The ratio leaves out what [`pressing`] does (ADR-088).
pub(crate) fn explain_price(
    defs: &Defs,
    market: &Market,
    good: GoodId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut sum = Sum::new(out);
    sum.add(Cause::BasePrice, defs.goods[good].base_price);
    if market.level != 1.0 {
        sum.scale(Cause::PriceLevel, market.level);
    }
    for (cause, pounds) in above_base(defs, market, good) {
        sum.add(cause, pounds);
    }
    sum.total()
}

fn normal_price(defs: &Defs, market: &Market, good: GoodId) -> f64 {
    defs.goods[good].base_price * market.level
}

/// What takes the price away from normal, in pounds.
fn above_base(defs: &Defs, market: &Market, good: GoodId) -> [(Cause, f64); 2] {
    let (rules, base) = (&defs.economy.market, normal_price(defs, market, good));
    let demand = market.demand[good];
    let ratio = scarcity(demand, pressing(defs, demand, market.supply[good]));
    let carried_over = (1.0 - rules.price_speed) * (market.previous_price[good] - base);
    let scarcity = rules.price_speed * rules.price_swing * ratio * base;
    [
        (Cause::CarriedOver, carried_over),
        (Cause::Scarcity, scarcity),
    ]
}

/// How far the price is above normal, as a share of that.
pub(crate) fn explain_price_over_normal(
    defs: &Defs,
    market: &Market,
    good: GoodId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let base = normal_price(defs, market, good);
    let mut sum = Sum::new(out);
    for (cause, pounds) in above_base(defs, market, good) {
        sum.add(cause, pounds / base);
    }
    sum.total()
}

/// The supply that weighs on the price: all but the reserve that sellers usually keep.
fn pressing(defs: &Defs, demand: f64, supply: f64) -> f64 {
    supply - (supply - demand).clamp(0.0, usual_reserve(defs, demand))
}

/// Units for later weeks that are no sign of too much (ADR-088). Buyers order for one week, and sellers
/// stock up to `stock_weeks`. What they have beyond this week sells and comes back, so that half of
/// it is there on average.
pub(super) fn usual_reserve(defs: &Defs, demand: f64) -> f64 {
    demand * (defs.economy.freight.stock_weeks - 1.0).max(0.0) / 2.0
}

/// From -1 (nobody wants any) to 1 (there is none).
pub(crate) fn scarcity(demand: f64, supply: f64) -> f64 {
    (demand - supply) / demand.max(supply).max(0.001)
}

/// Everything for sale at a node, by good and by the building that made it.
fn offers(state: &State, roster: &Roster, node: NodeId) -> BTreeMap<(GoodId, BuildingId), f64> {
    let mut offers = state.nodes.depot[node].clone();
    for building in &roster.buildings[node] {
        let store = &state.buildings.outputs[*building];
        for good in store.ids().filter(|good| store[*good] > 0.0) {
            offers.insert((good, *building), store[good]);
        }
    }
    offers
}

fn total<'a>(defs: &Defs, orders: impl IntoIterator<Item = &'a Order>) -> Goods {
    let mut total = no_goods(defs);
    for order in orders {
        total[order.good] += order.amount;
    }
    total
}

/// Cut orders to the supply, class by class.
fn ration(supply: &Goods, orders: &mut [Order]) {
    let mut wanted: IdVec<GoodId, [f64; Priority::ORDER.len()]> =
        supply.ids().map(|_| [0.0; Priority::ORDER.len()]).collect();
    for order in orders.iter() {
        wanted[order.good][order.priority() as usize] += order.amount;
    }
    let served: IdVec<GoodId, [f64; Priority::ORDER.len()]> = supply
        .ids()
        .map(|good| shares_served(supply[good], wanted[good]))
        .collect();
    for order in orders.iter_mut() {
        order.amount *= served[order.good][order.priority() as usize];
    }
}

/// The share of each class's orders that is filled, in the order of [`Priority::ORDER`].
fn shares_served(
    supply: f64,
    wanted: [f64; Priority::ORDER.len()],
) -> [f64; Priority::ORDER.len()] {
    let mut left = supply;
    wanted.map(|wanted| {
        let share = if wanted > left { left / wanted } else { 1.0 };
        left = (left - wanted).max(0.0);
        share
    })
}

#[cfg(test)]
mod tests {
    use defs::{FormationId, PopId};

    use super::super::orders::{Payer, Purpose};
    use super::*;

    #[test]
    fn scarce_goods_go_to_needs_then_forces_then_inputs_then_building_then_luxuries() {
        let (pop, building) = (PopId(0), BuildingId(0));
        // Listed backwards, since the place in the list must not matter.
        let wanted = [
            (Purpose::LuxuryNeed { pop, need: 0 }, 10.0),
            (Purpose::Upgrade(building), 5.0),
            (Purpose::Spare(building), 5.0),
            (Purpose::Project, 20.0),
            (Purpose::Units(building), 10.0),
            (Purpose::Input(building), 50.0),
            (Purpose::Supplies(FormationId(0)), 30.0),
            (Purpose::BasicNeed { pop, need: 0 }, 40.0),
        ];
        let filled = |supply: f64| {
            let mut orders = wanted.map(|(purpose, amount)| Order {
                payer: Payer::Pop(pop),
                purpose,
                good: GoodId(0),
                amount,
            });
            ration(&[supply].into_iter().collect(), &mut orders);
            orders.map(|order| order.amount)
        };
        // Each supply runs out in the middle of another class.
        assert_eq!(filled(20.0), [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 20.0]);
        assert_eq!(filled(55.0), [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 15.0, 40.0]);
        assert_eq!(filled(95.0), [0.0, 0.0, 0.0, 0.0, 0.0, 25.0, 30.0, 40.0]);
        assert_eq!(filled(140.0), [0.0, 2.5, 2.5, 10.0, 5.0, 50.0, 30.0, 40.0]);
        assert_eq!(filled(165.0), [5.0, 5.0, 5.0, 20.0, 10.0, 50.0, 30.0, 40.0]);
    }

    #[test]
    fn purses_and_stocks_are_shared_out_in_the_same_order() {
        // `limit_to_funds` walks ORDER, `ration` indexes by class: they must agree.
        for (rank, class) in Priority::ORDER.into_iter().enumerate() {
            assert_eq!(class as usize, rank);
        }
    }

    #[test]
    fn a_usual_reserve_leaves_the_price_alone_and_more_than_that_lowers_it() {
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let defs = defs::load_defs(&data.join("../defs/tests/fixtures/valid"));
        let defs = defs.expect("the fixture is valid");
        // Sellers stock two weeks of the 100 that buyers want in one.
        assert_eq!(defs.economy.freight.stock_weeks, 2.0);
        let ratio = |supply| scarcity(100.0, pressing(&defs, 100.0, supply));
        for (supply, expected) in [
            (0.0, 1.0),
            (60.0, 0.4),
            (100.0, 0.0),
            (150.0, 0.0),
            // 50 are the reserve: (100 - 125) / 125, and (100 - 250) / 250.
            (175.0, -0.2),
            (300.0, -0.6),
        ] {
            assert_eq!(ratio(supply), expected, "{supply}");
        }
        // Nobody wants any, so nobody keeps a reserve.
        assert_eq!(scarcity(0.0, pressing(&defs, 0.0, 10.0)), -1.0);
    }

    #[test]
    fn scarcity_is_bounded_and_ignores_traces() {
        // ADR-006: (demand - supply) / max(demand, supply, 0.001).
        assert_eq!(scarcity(10.0, 0.0), 1.0);
        assert_eq!(scarcity(0.0, 10.0), -1.0);
        assert_eq!(scarcity(50.0, 40.0), 0.2);
        assert_eq!(scarcity(0.0, 0.0), 0.0);
        assert_eq!(scarcity(0.000_5, 0.0), 0.5);
    }
}
