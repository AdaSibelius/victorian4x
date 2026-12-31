//! Payment and delivery of what a market sold, at its new prices.

use defs::{BuildingId, Defs, NodeId, Posting};

use super::orders::{Order, Payer, Priority, Purpose};
use super::roster::Roster;
use super::taxes;
use crate::state::{Source, State};

/// Orders never exceed the purse, except by a rounding trace. That is dropped, because a
/// purse below zero would turn shares of it negative.
pub(super) fn spend(purse: &mut f64, pounds: f64) {
    *purse = (*purse - pounds).max(0.0);
}

pub(super) fn pay(state: &mut State, node: NodeId, order: &Order) {
    let pounds = order.amount * state.nodes.market[node].price[order.good];
    match order.payer {
        Payer::Pop(pop) => {
            spend(&mut state.pops.wealth[pop], pounds);
            let savings = &mut state.pops.savings[pop];
            match order.priority() {
                Priority::Luxuries => savings.luxuries -= pounds,
                _ => savings.basic_needs -= pounds,
            }
            taxes::pay_excise(state, order, pounds);
        }
        Payer::Building(building) => spend(&mut state.buildings.cash[building], pounds),
        Payer::Site(node) => {
            let project = state.nodes.projects[node].first_mut();
            if let Some(purse) = project.and_then(|project| project.purse.as_mut()) {
                spend(purse, pounds);
            }
        }
        Payer::Company(company) => {
            // The same rounding as in `spend`.
            let pounds = pounds.min(state.companies.cash[company]);
            state
                .companies
                .post(company, |accounts| &mut accounts.supplies, -pounds);
        }
        Payer::State(country) => {
            let (posting, source) = match order.purpose {
                Purpose::Input(building)
                | Purpose::Spare(building)
                | Purpose::Upgrade(building) => {
                    (Posting::PublicPurchases, Source::Building(building))
                }
                Purpose::Supplies(formation) | Purpose::Refit(formation) => {
                    (Posting::PublicPurchases, Source::Formation(formation))
                }
                Purpose::Units(yard) => (Posting::ConstructionMaterials, Source::Building(yard)),
                _ => (Posting::ConstructionMaterials, Source::Node(node)),
            };
            state.countries.post(country, posting, source, -pounds);
        }
    }
}

pub(super) fn deliver(state: &mut State, defs: &Defs, node: NodeId, order: &Order) {
    let Order { good, amount, .. } = *order;
    match order.purpose {
        Purpose::BasicNeed { pop, need } => {
            let def = &defs.professions[state.pops.profession[pop]];
            let full = def.basic_needs[need].amount * state.pops.size[pop] / 1000.0;
            // On top of what its own plots yield.
            state.pops.basic[pop][need] += amount / full;
        }
        Purpose::LuxuryNeed { pop, need } => {
            let def = &defs.professions[state.pops.profession[pop]];
            let basket = def.luxury_needs[need].amount * state.pops.size[pop] / 1000.0;
            state.pops.luxury[pop][need] = amount / basket;
        }
        Purpose::Input(building) => state.buildings.inputs[building][good] += amount,
        Purpose::Upkeep(carrier) => {
            if let Some(supply) = state.companies.supplies.get_mut(&(carrier, good)) {
                supply.used += amount;
            }
        }
        Purpose::Spare(building) => state.buildings.equipment[building][good] += amount,
        Purpose::Upgrade(building) => state.buildings.buffer[building][good] += amount,
        Purpose::Colony => {
            if let Some(colony) = &mut state.nodes.colony[node] {
                colony.delivered[good] += amount;
            }
        }
        Purpose::Units(yard) => {
            let queue = state.forces.yards.get_mut(&yard);
            if let Some(order) = queue.and_then(|queue| queue.first_mut()) {
                order.delivered[good] += amount;
            }
        }
        Purpose::Supplies(formation) => state.forces.formations.stores[formation][good] += amount,
        Purpose::Refit(formation) => state.forces.formations.refit[formation][good] += amount,
        // Only the first project of a queue orders anything.
        Purpose::Project => state.nodes.projects[node][0].delivered[good] += amount,
    }
}

/// Everyone with goods for sale here, local or not, sells the same share of them.
pub(super) fn pay_producers(state: &mut State, defs: &Defs, roster: &Roster, node: NodeId) {
    let (market, depot) = (&state.nodes.market[node], &mut state.nodes.depot[node]);
    for good in defs.goods.ids().filter(|good| market.sold[*good] > 0.0) {
        let share = (market.sold[good] / market.supply[good]).min(1.0);
        for building in &roster.buildings[node] {
            let store = &mut state.buildings.outputs[*building][good];
            let sold = *store * share;
            *store -= sold;
            state.buildings.cash[*building] += sold * market.price[good];
        }
        if !depot.is_empty() {
            let all = (good, BuildingId(0))..=(good, BuildingId(u32::MAX));
            for ((_, owner), stored) in depot.range_mut(all) {
                let sold = *stored * share;
                *stored -= sold;
                state.buildings.cash[*owner] += sold * market.price[good];
            }
        }
    }
    depot.retain(|_, stored| *stored > 0.0);
}
