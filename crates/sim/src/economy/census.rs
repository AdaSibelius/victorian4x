//! Who lives where, owns what, and leans to which interest group.

use std::collections::BTreeMap;

use defs::{Cause, CountryId, Defs, IgId, NodeId, PopId, Term};

use super::explain_standard_of_living;
use crate::explain::Sum;
use crate::state::State;

pub(crate) fn explain_pop_size(state: &State, pop: PopId, out: Option<&mut Vec<Term>>) -> f64 {
    let census = &state.pops.census[pop];
    let mut sum = Sum::new(out);
    sum.add(Cause::PeopleBefore, census.before);
    sum.add(Cause::Migration, census.moved);
    sum.add(Cause::Retraining, census.retrained);
    sum.add(Cause::Births, census.births);
    sum.add(Cause::Deaths, census.deaths);
    sum.add(Cause::HungerDeaths, census.hunger_deaths);
    if census.emigrated != 0.0 {
        sum.add(Cause::Emigration, census.emigrated);
    }
    if census.freed != 0.0 {
        sum.add(Cause::Abolition, census.freed);
    }
    sum.total()
}

pub(crate) fn explain_wealth(state: &State, pop: PopId, out: Option<&mut Vec<Term>>) -> f64 {
    let savings = &state.pops.savings[pop];
    let mut sum = Sum::new(out);
    sum.add(Cause::OpeningBalance, savings.opening);
    sum.add(Cause::Wages, savings.wages);
    sum.add(Cause::Dividends, savings.dividends);
    sum.add(Cause::FreightEarnings, savings.freight);
    sum.add(Cause::StatePay, savings.state_pay);
    sum.add(Cause::ServiceEarnings, savings.service);
    sum.add(Cause::TaxPaid, savings.tax);
    sum.add(Cause::BasicPurchases, savings.basic_needs);
    sum.add(Cause::LuxuryPurchases, savings.luxuries);
    sum.add(Cause::ServicePurchases, savings.services_bought);
    for (cause, pounds) in [
        (Cause::BuildingEarnings, savings.building),
        (Cause::Rent, savings.rent),
        (Cause::Keep, savings.keep),
        (Cause::LandTaxPaid, savings.land_tax),
        (Cause::ExcisePaid, savings.excise),
        (Cause::ReliefReceived, savings.relief),
        (Cause::BondsBought, savings.lent),
        (Cause::BondIncome, savings.interest),
        (Cause::BankLoans, savings.bank),
    ] {
        if pounds != 0.0 {
            sum.add(cause, pounds);
        }
    }
    sum.add(Cause::Backing, savings.backing);
    sum.add(Cause::Migration, savings.moved);
    sum.total()
}

/// Share of a pop that leans to an interest group: the group's weight for the profession, out of
/// those of all groups. Enslaved people have no say.
pub(crate) fn explain_support(
    state: &State,
    defs: &Defs,
    pop: PopId,
    group: IgId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let profession = state.pops.profession[pop];
    let weight = |group: IgId| -> f64 {
        let support = defs.interest_groups[group].support.iter();
        let ours = support.filter(|support| support.profession == profession);
        ours.map(|support| support.weight).sum()
    };
    let total: f64 = if state.pops.enslaved[pop] {
        0.0
    } else {
        defs.interest_groups.ids().map(weight).sum()
    };
    let mut sum = Sum::new(out);
    if total > 0.0 {
        sum.add(Cause::Whole, 1.0);
        for other in defs.interest_groups.ids() {
            if other != group && weight(other) > 0.0 {
                sum.add(Cause::LeaningTo(other), -weight(other) / total);
            }
        }
    }
    sum.total()
}

pub(crate) fn explain_population(
    state: &State,
    country: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let people = |pop| state.pops.size[pop];
    sum_by_node(state, state.citizens(country), out, 1.0, people)
}

/// The standard of living of the average person in a country.
pub(crate) fn explain_average_standard_of_living(
    state: &State,
    defs: &Defs,
    country: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let people = explain_population(state, country, None);
    sum_by_node(state, state.citizens(country), out, people, |pop| {
        state.pops.size[pop] * explain_standard_of_living(defs, &state.pops, pop, None)
    })
}

/// `amount` of all these pops, divided by `whole`, with one term per node.
pub(super) fn sum_by_node(
    state: &State,
    pops: impl Iterator<Item = PopId>,
    out: Option<&mut Vec<Term>>,
    whole: f64,
    amount: impl Fn(PopId) -> f64,
) -> f64 {
    let mut by_node: BTreeMap<NodeId, f64> = BTreeMap::new();
    for pop in pops {
        *by_node.entry(state.pops.node[pop]).or_default() += amount(pop);
    }
    let mut sum = Sum::new(out);
    for (node, amount) in by_node {
        if whole > 0.0 {
            sum.add(Cause::Node(node), amount / whole);
        }
    }
    sum.total()
}

/// Population-weighted standard of living of the pops at a single node, by pop.
pub(crate) fn explain_node_standard_of_living(
    state: &State,
    defs: &Defs,
    pops: &[PopId],
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let people: f64 = pops.iter().map(|pop| state.pops.size[*pop]).sum();
    let mut sum = Sum::new(out);
    if people > 0.0 {
        for &pop in pops {
            let size = state.pops.size[pop];
            if size > 0.0 {
                let life = explain_standard_of_living(defs, &state.pops, pop, None);
                sum.add(Cause::Pop(pop), size * life / people);
            }
        }
    }
    sum.total()
}

/// Mean price distance from base across all markets owned by a country, by good.
pub(crate) fn explain_price_index(
    state: &State,
    defs: &Defs,
    country: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let nodes: Vec<NodeId> = state
        .nodes
        .owner
        .ids()
        .filter(|node| state.nodes.owner[*node] == Some(country))
        .collect();
    let count = (nodes.len() * defs.goods.len()) as f64;
    let mut sum = Sum::new(out);
    if count > 0.0 {
        for good in defs.goods.ids() {
            let base = defs.goods[good].base_price;
            let prices = nodes
                .iter()
                .map(|node| state.nodes.market[*node].price[good]);
            let total: f64 = prices.map(|price| price / base - 1.0).sum();
            sum.add(Cause::Good(good), total / count);
        }
    }
    sum.total()
}
