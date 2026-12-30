//! What everyone at a node wants to buy this week.

mod funds;

use defs::{BuildingId, Cause, CompanyId, CountryId, Defs, FormationId, GoodId, NodeId, PopId};

use super::bondage::cost_of;
use super::labor::{funding, Payroll};
use super::land::own_harvest;
use super::roster::Roster;
use super::{basket_cost, companies, construction, equipment, production, running_cost};
use crate::state::State;
use crate::{forces, government};

pub(super) use funds::limit_to_funds;
use funds::share_affordable;

/// ADR-006: who is served first when a good runs short.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Priority {
    BasicNeeds,
    /// Supplies of fleets and armies.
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
    /// The purse of the first project at a node.
    Site(NodeId),
    /// One that carries freight.
    Company(CompanyId),
}

/// `need` is a position in the list of the pop's profession.
#[derive(Clone, Copy, Debug)]
pub(super) enum Purpose {
    BasicNeed {
        pop: PopId,
        need: usize,
    },
    LuxuryNeed {
        pop: PopId,
        need: usize,
    },
    Input(BuildingId),
    /// What keeps the links of a carrier in repair.
    Upkeep(CompanyId),
    Spare(BuildingId),
    Upgrade(BuildingId),
    Project,
    Colony,
    /// Materials for the first order at a yard.
    Units(BuildingId),
    Supplies(FormationId),
    /// Goods to make up for losses in battle.
    Refit(FormationId),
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
            Purpose::Supplies(_) | Purpose::Refit(_) => Priority::Military,
            Purpose::Input(_) | Purpose::Upkeep(_) => Priority::Inputs,
            Purpose::Spare(_)
            | Purpose::Upgrade(_)
            | Purpose::Project
            | Purpose::Colony
            | Purpose::Units(_) => Priority::Construction,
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
    public_orders(state, defs, roster, node, &mut orders);
    let supplies = companies::supplies(state, node);
    orders.extend(supplies.map(|(carrier, good, amount)| Order {
        payer: Payer::Company(carrier),
        purpose: Purpose::Upkeep(carrier),
        good,
        amount,
    }));
    orders
}

/// What building sites need, and what states want for their colonies, yards, and forces.
fn public_orders(
    state: &State,
    defs: &Defs,
    roster: &Roster,
    node: NodeId,
    orders: &mut Vec<Order>,
) {
    let mut order = |payer, purpose, wanted: Vec<(GoodId, f64)>| {
        orders.extend(wanted.into_iter().map(|(good, amount)| Order {
            payer,
            purpose,
            good,
            amount,
        }));
    };
    let owner = state.governor(node);
    if let (Some(project), Some(country)) = (state.nodes.projects[node].first(), owner) {
        let payer = match project.purse {
            Some(_) => Payer::Site(node),
            None => Payer::State(country),
        };
        let missing = construction::missing(defs, project);
        order(payer, Purpose::Project, missing);
    }
    if let Some(colony) = &state.nodes.colony[node] {
        let missing = government::missing_supplies(state, defs, colony);
        order(Payer::State(colony.country), Purpose::Colony, missing);
    }
    if let Some(country) = owner {
        for yard in &roster.buildings[node] {
            let missing = forces::missing_materials(state, defs, *yard);
            order(Payer::State(country), Purpose::Units(*yard), missing);
        }
    }
    for formation in forces::supplied_at(state, node) {
        let payer = Payer::State(state.forces.formations.country[formation]);
        let missing = forces::missing_stores(state, defs, formation);
        order(payer, Purpose::Supplies(formation), missing);
        let missing = forces::missing_refit(state, defs, formation);
        order(payer, Purpose::Refit(formation), missing);
    }
}

/// Pounds that a pop has beyond its usual savings.
pub(super) fn beyond_savings(state: &State, defs: &Defs, pop: PopId) -> f64 {
    let needs = &defs.professions[state.pops.profession[pop]].basic_needs;
    let price = &state.nodes.market[state.pops.node[pop]].price;
    let weekly = basket_cost(needs, price) * state.pops.size[pop] / 1000.0;
    let savings = weekly * defs.economy.population.savings_weeks;
    (state.pops.wealth[pop] - savings).max(0.0)
}

fn pop_orders(state: &State, defs: &Defs, pop: PopId, orders: &mut Vec<Order>) {
    let def = &defs.professions[state.pops.profession[pop]];
    let rules = &defs.economy.population;
    let price = &state.nodes.market[state.pops.node[pop]].price;
    let thousands = state.pops.size[pop] / 1000.0;
    let payer = Payer::Pop(pop);
    let bought = 1.0 - own_harvest(state, defs, pop);
    for (need, item) in def.basic_needs.iter().enumerate() {
        orders.push(Order {
            payer,
            purpose: Purpose::BasicNeed { pop, need },
            good: item.good,
            amount: item.amount * thousands * bought,
        });
    }
    let budget = beyond_savings(state, defs, pop) * rules.luxury_spending;
    let country = state.governor(state.pops.node[pop]);
    let excise = country.map_or(0.0, |country| state.countries.rates[country].comforts);
    let one_basket = basket_cost(&def.luxury_needs, price) * thousands * (1.0 + excise);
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
        let [free, enslaved] = roster.of_trade((node, profession));
        free.or(enslaved)
            .map_or(0.0, |pop| cost_of(state, defs, pop))
    };
    let price = &state.nodes.market[node].price;
    let level = f64::from(state.buildings.level[building]);
    level * running_cost(defs, state.buildings.method[building], price, wage)
}
