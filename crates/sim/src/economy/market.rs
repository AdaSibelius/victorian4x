//! Weekly clearing of one node's market: prices, rationing, and payment at the new prices.

use std::collections::BTreeMap;

use defs::{BuildingId, Cause, Defs, GoodId, NodeId, Posting, Term};

use super::labor::Payroll;
use super::orders::{self, Order, Payer, Priority, Purpose};
use super::roster::Roster;
use crate::explain::Sum;
use crate::state::{no_goods, Goods, Market, Source, State};

pub(super) fn clear(
    state: &mut State,
    defs: &Defs,
    roster: &Roster,
    payroll: &Payroll,
    node: NodeId,
) {
    let mut orders = orders::collect(state, defs, roster, payroll, node);
    let old_price = &state.nodes.market[node].price;
    orders::limit_to_funds(&mut orders, old_price, state, defs, payroll);

    let offers = offers(state, roster, node);
    let mut supply = no_goods(defs);
    for ((good, _), amount) in &offers {
        supply[*good] += amount;
    }
    let market = &mut state.nodes.market[node];
    market.previous_price = market.price.clone();
    market.demand = total(defs, &orders);
    market.supply = supply;
    market.offers = offers;
    market.orders = Priority::ORDER.map(|class| {
        let of_class = orders.iter().filter(|order| order.priority() == class);
        total(defs, of_class)
    });
    for good in defs.goods.ids() {
        market.price[good] = explain_price(defs, market, good, None);
    }

    let new_price = &state.nodes.market[node].price;
    orders::limit_to_funds(&mut orders, new_price, state, defs, payroll);
    ration(&state.nodes.market[node].supply, &mut orders);
    state.nodes.market[node].sold = total(defs, &orders);

    for pop in &roster.pops[node] {
        state.pops.basic[*pop].fill(0.0);
        state.pops.luxury[*pop].fill(0.0);
    }
    for order in &orders {
        pay(state, node, order);
        deliver(state, defs, node, order);
    }
    pay_producers(state, defs, roster, node);
}

/// ADR-006: `target = base * (1 + swing * ratio); price += speed * (target - price)`, written
/// as distances from the base price.
pub(crate) fn explain_price(
    defs: &Defs,
    market: &Market,
    good: GoodId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let (rules, base) = (&defs.economy.market, defs.goods[good].base_price);
    let ratio = scarcity(market.demand[good], market.supply[good]);
    let mut sum = Sum::new(out);
    sum.add(Cause::BasePrice, base);
    sum.add(
        Cause::CarriedOver,
        (1.0 - rules.price_speed) * (market.previous_price[good] - base),
    );
    sum.add(
        Cause::Scarcity,
        rules.price_speed * rules.price_swing * ratio * base,
    );
    sum.total()
}

/// How far the price is above its base, as a share of it.
pub(crate) fn explain_price_over_base(
    defs: &Defs,
    market: &Market,
    good: GoodId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let base = defs.goods[good].base_price;
    let mut price = Vec::new();
    explain_price(defs, market, good, Some(&mut price));
    let mut sum = Sum::new(out);
    for term in price.iter().filter(|term| term.cause != Cause::BasePrice) {
        sum.add(term.cause, term.amount / base);
    }
    sum.total()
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
    for good in supply.ids() {
        let mut wanted = [0.0; Priority::ORDER.len()];
        for order in orders.iter().filter(|order| order.good == good) {
            wanted[order.priority() as usize] += order.amount;
        }
        let served = shares_served(supply[good], wanted);
        for order in orders.iter_mut().filter(|order| order.good == good) {
            order.amount *= served[order.priority() as usize];
        }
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

/// Orders never exceed the purse, except by a rounding trace. That is dropped, because a
/// purse below zero would turn shares of it negative.
pub(super) fn spend(purse: &mut f64, pounds: f64) {
    *purse = (*purse - pounds).max(0.0);
}

fn pay(state: &mut State, node: NodeId, order: &Order) {
    let pounds = order.amount * state.nodes.market[node].price[order.good];
    match order.payer {
        Payer::Pop(pop) => {
            spend(&mut state.pops.wealth[pop], pounds);
            let savings = &mut state.pops.savings[pop];
            match order.priority() {
                Priority::Luxuries => savings.luxuries -= pounds,
                _ => savings.basic_needs -= pounds,
            }
        }
        Payer::Building(building) => spend(&mut state.buildings.cash[building], pounds),
        Payer::State(country) => {
            let (posting, source) = match order.purpose {
                Purpose::Input(building)
                | Purpose::Spare(building)
                | Purpose::Upgrade(building) => {
                    (Posting::PublicPurchases, Source::Building(building))
                }
                _ => (Posting::ConstructionMaterials, Source::Node(node)),
            };
            state.countries.post(country, posting, source, -pounds);
        }
    }
}

fn deliver(state: &mut State, defs: &Defs, node: NodeId, order: &Order) {
    let Order { good, amount, .. } = *order;
    match order.purpose {
        Purpose::BasicNeed { pop, need } => {
            let def = &defs.professions[state.pops.profession[pop]];
            let full = def.basic_needs[need].amount * state.pops.size[pop] / 1000.0;
            state.pops.basic[pop][need] = amount / full;
        }
        Purpose::LuxuryNeed { pop, need } => {
            let def = &defs.professions[state.pops.profession[pop]];
            let basket = def.luxury_needs[need].amount * state.pops.size[pop] / 1000.0;
            state.pops.luxury[pop][need] = amount / basket;
        }
        Purpose::Input(building) => state.buildings.inputs[building][good] += amount,
        Purpose::Spare(building) => state.buildings.equipment[building][good] += amount,
        Purpose::Upgrade(building) => state.buildings.buffer[building][good] += amount,
        Purpose::Colony => {
            if let Some(colony) = &mut state.nodes.colony[node] {
                colony.delivered[good] += amount;
            }
        }
        // Only the first project of a queue orders anything.
        Purpose::Project => state.nodes.projects[node][0].delivered[good] += amount,
    }
}

/// Everyone with goods for sale here, local or not, sells the same share of them.
fn pay_producers(state: &mut State, defs: &Defs, roster: &Roster, node: NodeId) {
    let (market, depot) = (&state.nodes.market[node], &mut state.nodes.depot[node]);
    for good in defs.goods.ids().filter(|good| market.sold[*good] > 0.0) {
        let share = (market.sold[good] / market.supply[good]).min(1.0);
        for building in &roster.buildings[node] {
            let store = &mut state.buildings.outputs[*building][good];
            let sold = *store * share;
            *store -= sold;
            state.buildings.cash[*building] += sold * market.price[good];
        }
        for ((_, owner), stored) in depot.iter_mut().filter(|((g, _), _)| *g == good) {
            let sold = *stored * share;
            *stored -= sold;
            state.buildings.cash[*owner] += sold * market.price[good];
        }
    }
    depot.retain(|_, stored| *stored > 0.0);
}

#[cfg(test)]
mod tests {
    use defs::PopId;

    use super::*;

    #[test]
    fn scarce_goods_go_to_needs_then_inputs_then_building_then_luxuries() {
        let (pop, building) = (PopId(0), BuildingId(0));
        // Listed backwards, since the place in the list must not matter.
        let wanted = [
            (Purpose::LuxuryNeed { pop, need: 0 }, 10.0),
            (Purpose::Upgrade(building), 5.0),
            (Purpose::Spare(building), 5.0),
            (Purpose::Project, 20.0),
            (Purpose::Input(building), 50.0),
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
        assert_eq!(filled(20.0), [0.0, 0.0, 0.0, 0.0, 0.0, 20.0]);
        assert_eq!(filled(65.0), [0.0, 0.0, 0.0, 0.0, 25.0, 40.0]);
        assert_eq!(filled(105.0), [0.0, 2.5, 2.5, 10.0, 50.0, 40.0]);
        assert_eq!(filled(125.0), [5.0, 5.0, 5.0, 20.0, 50.0, 40.0]);
    }

    #[test]
    fn purses_and_stocks_are_shared_out_in_the_same_order() {
        // `limit_to_funds` walks ORDER, `ration` indexes by class: they must agree.
        for (rank, class) in Priority::ORDER.into_iter().enumerate() {
            assert_eq!(class as usize, rank);
        }
    }

    #[test]
    fn military_supply_ranks_between_basic_needs_and_inputs() {
        // Nothing orders it yet, so only the ranking can be checked: 100 units for
        // 40 + 30 + 40 + 20 + 10 leave the third class 30 of its 40.
        let served = shares_served(100.0, [40.0, 30.0, 40.0, 20.0, 10.0]);
        assert_eq!(served, [1.0, 1.0, 0.75, 0.0, 0.0]);
        assert_eq!(Priority::ORDER[1], Priority::Military);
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
