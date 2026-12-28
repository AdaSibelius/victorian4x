//! What everyone at a node wants to buy this week, and what they can pay for.

use std::collections::BTreeMap;

use defs::{BuildingId, Cause, CountryId, Defs, GoodId, NodeId, PopId};

use super::labor::{funding, state_funds, Payroll};
use super::roster::Roster;
use super::{basket_cost, construction, equipment, production, running_cost};
use crate::government;
use crate::state::{Goods, State};

/// ADR-006: who is served first when a good runs short.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Priority {
    BasicNeeds,
    /// Nothing orders in this class yet; fleets and armies will.
    Military,
    Inputs,
    Construction,
    Luxuries,
}

impl Priority {
    pub(super) const ORDER: [Self; 5] = [
        Self::BasicNeeds,
        Self::Military,
        Self::Inputs,
        Self::Construction,
        Self::Luxuries,
    ];

    pub(super) fn cause(self) -> Cause {
        match self {
            Self::BasicNeeds => Cause::OrdersForNeeds,
            Self::Military => Cause::OrdersForForces,
            Self::Inputs => Cause::OrdersForInputs,
            Self::Construction => Cause::OrdersForConstruction,
            Self::Luxuries => Cause::OrdersForLuxuries,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Payer {
    Pop(PopId),
    Building(BuildingId),
    State(CountryId),
}

/// `need` is a position in the list of the pop's profession.
#[derive(Clone, Copy, Debug)]
pub(super) enum Purpose {
    BasicNeed { pop: PopId, need: usize },
    LuxuryNeed { pop: PopId, need: usize },
    Input(BuildingId),
    Spare(BuildingId),
    Upgrade(BuildingId),
    Project,
    Colony,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Order {
    pub(super) payer: Payer,
    pub(super) purpose: Purpose,
    pub(super) good: GoodId,
    pub(super) amount: f64,
}

impl Order {
    pub(super) fn priority(&self) -> Priority {
        match self.purpose {
            Purpose::BasicNeed { .. } => Priority::BasicNeeds,
            Purpose::Input(_) => Priority::Inputs,
            Purpose::Spare(_) | Purpose::Upgrade(_) | Purpose::Project | Purpose::Colony => {
                Priority::Construction
            }
            Purpose::LuxuryNeed { .. } => Priority::Luxuries,
        }
    }
}

/// Everything wanted at last week's prices, before asking what it costs the buyer in total.
pub(super) fn collect(
    state: &State,
    defs: &Defs,
    roster: &Roster,
    payroll: &Payroll,
    node: NodeId,
) -> Vec<Order> {
    let mut orders = Vec::new();
    for pop in &roster.pops[node] {
        pop_orders(state, defs, *pop, &mut orders);
    }
    for building in &roster.buildings[node] {
        building_orders(state, defs, roster, payroll, *building, &mut orders);
    }
    let (project, owner) = (state.nodes.projects[node].first(), state.nodes.owner[node]);
    if let (Some(project), Some(country)) = (project, owner) {
        for (good, amount) in construction::missing(defs, project) {
            orders.push(Order {
                payer: Payer::State(country),
                purpose: Purpose::Project,
                good,
                amount,
            });
        }
    }
    if let Some(colony) = &state.nodes.colony[node] {
        for (good, amount) in government::missing_supplies(state, defs, colony) {
            orders.push(Order {
                payer: Payer::State(colony.country),
                purpose: Purpose::Colony,
                good,
                amount,
            });
        }
    }
    orders
}

fn pop_orders(state: &State, defs: &Defs, pop: PopId, orders: &mut Vec<Order>) {
    let def = &defs.professions[state.pops.profession[pop]];
    let rules = &defs.economy.population;
    let price = &state.nodes.market[state.pops.node[pop]].price;
    let thousands = state.pops.size[pop] / 1000.0;
    let payer = Payer::Pop(pop);
    for (need, item) in def.basic_needs.iter().enumerate() {
        orders.push(Order {
            payer,
            purpose: Purpose::BasicNeed { pop, need },
            good: item.good,
            amount: item.amount * thousands,
        });
    }
    let savings = basket_cost(&def.basic_needs, price) * thousands * rules.savings_weeks;
    let budget = (state.pops.wealth[pop] - savings).max(0.0) * rules.luxury_spending;
    let one_basket = basket_cost(&def.luxury_needs, price) * thousands;
    if one_basket <= 0.0 || budget <= 0.0 {
        return;
    }
    let baskets = (budget / one_basket).min(rules.luxury_baskets_max);
    for (need, item) in def.luxury_needs.iter().enumerate() {
        orders.push(Order {
            payer,
            purpose: Purpose::LuxuryNeed { pop, need },
            good: item.good,
            amount: item.amount * thousands * baskets,
        });
    }
}

fn building_orders(
    state: &State,
    defs: &Defs,
    roster: &Roster,
    payroll: &Payroll,
    building: BuildingId,
    orders: &mut Vec<Order>,
) {
    let payer = match funding(state, defs, building) {
        (true, Some(country)) => Payer::State(country),
        (true, None) => return,
        (false, _) => Payer::Building(building),
    };
    let method = &defs.methods[state.buildings.method[building]];
    let weeks = defs.economy.industry.input_weeks;
    let full = production::full_activity(state, defs, building);
    for input in &method.inputs {
        let store = state.buildings.inputs[building][input.good];
        let amount = input.amount * full * weeks - store;
        if amount > 0.0 {
            orders.push(Order {
                payer,
                purpose: Purpose::Input(building),
                good: input.good,
                amount,
            });
        }
    }

    let spares = equipment::missing_spares(state, defs, building).into_iter();
    let upgrade = equipment::missing_upgrade(state, defs, building).into_iter();
    let mut wanted: Vec<_> = spares
        .map(|item| (Purpose::Spare(building), item))
        .chain(upgrade.map(|item| (Purpose::Upgrade(building), item)))
        .collect();
    if let Payer::Building(_) = payer {
        // Equipment must not eat the money for next week's wages and inputs.
        let price = &state.nodes.market[state.buildings.node[building]].price;
        let running = weekly_cost(state, defs, roster, building);
        let spare_cash = state.buildings.cash[building] - payroll.due[building] - running;
        let cost: f64 = wanted
            .iter()
            .map(|(_, (good, amount))| amount * price[*good])
            .sum();
        let share = share_affordable(spare_cash, cost);
        for (_, (_, amount)) in &mut wanted {
            *amount *= share;
        }
    }
    orders.extend(wanted.into_iter().map(|(purpose, (good, amount))| Order {
        payer,
        purpose,
        good,
        amount,
    }));
}

/// Pounds per week to run a building at full staff, at local wages and prices.
pub(super) fn weekly_cost(
    state: &State,
    defs: &Defs,
    roster: &Roster,
    building: BuildingId,
) -> f64 {
    let node = state.buildings.node[building];
    let wage = |profession| {
        roster
            .pop_of
            .get(&(node, profession))
            .map_or(0.0, |pop| state.pops.wage[*pop])
    };
    let price = &state.nodes.market[node].price;
    let level = f64::from(state.buildings.level[building]);
    level * running_cost(defs, state.buildings.method[building], price, wage)
}

/// Cut orders to what their payers can afford at `price`. Payers serve their own orders by
/// priority, and orders of one priority shrink by the same share.
pub(super) fn limit_to_funds(
    orders: &mut [Order],
    price: &Goods,
    state: &State,
    defs: &Defs,
    payroll: &Payroll,
) {
    let mut funds = BTreeMap::new();
    for priority in Priority::ORDER {
        let mut cost = BTreeMap::new();
        for order in orders.iter().filter(|order| order.priority() == priority) {
            *cost.entry(order.payer).or_insert(0.0) += order.amount * price[order.good];
        }
        for (payer, cost) in &mut cost {
            let funds = funds
                .entry(*payer)
                .or_insert_with(|| spendable(state, defs, payroll, *payer));
            let share = share_affordable(*funds, *cost);
            *funds = (*funds - *cost).max(0.0);
            *cost = share;
        }
        for order in orders
            .iter_mut()
            .filter(|order| order.priority() == priority)
        {
            order.amount *= cost[&order.payer];
        }
    }
}

fn spendable(state: &State, defs: &Defs, payroll: &Payroll, payer: Payer) -> f64 {
    match payer {
        Payer::Pop(pop) => state.pops.wealth[pop],
        Payer::Building(building) => state.buildings.cash[building] - payroll.due[building],
        Payer::State(country) => state_funds(state, defs, country, payroll),
    }
}

fn share_affordable(funds: f64, cost: f64) -> f64 {
    let funds = funds.max(0.0);
    if cost > funds {
        funds / cost
    } else {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_buyer_whose_purse_rounding_left_just_below_zero_buys_nothing() {
        // Wanting nothing costs nothing, whatever the purse holds.
        assert_eq!(share_affordable(-1e-13, 0.0), 1.0);
        assert_eq!(share_affordable(-1e-13, 5.0), 0.0);
        assert_eq!(share_affordable(2.0, 5.0), 0.4);
        assert_eq!(share_affordable(5.0, 5.0), 1.0);
    }
}
