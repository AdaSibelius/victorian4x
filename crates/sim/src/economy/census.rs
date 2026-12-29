//! Who lives where, owns what, works, and leans to which interest group.

use std::collections::BTreeMap;

use defs::{
    BuildingId, Cause, CountryId, Defs, IgId, Livelihood, NodeId, PopId, ProfessionId, Term,
};

use super::explain_standard_of_living;
use super::labor::workers;
use super::livings::is_owner;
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
    sum.add(Cause::Backing, savings.backing);
    sum.add(Cause::Migration, savings.moved);
    sum.total()
}

/// People at work in a building in its last weekly production, by profession.
pub(crate) fn explain_workers(
    state: &State,
    defs: &Defs,
    building: BuildingId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut sum = Sum::new(out);
    for (profession, people) in staff_at_work(state, defs, building) {
        sum.add(Cause::Staff(profession), people);
    }
    sum.total()
}

fn staff_at_work<'a>(
    state: &'a State,
    defs: &'a Defs,
    building: BuildingId,
) -> impl Iterator<Item = (ProfessionId, f64)> + 'a {
    let run = state.buildings.last_run[building].iter();
    run.flat_map(|run| {
        let staff = defs.methods[run.method].workforce.iter();
        staff.map(|staff| {
            let jobs = f64::from(staff.workers) * f64::from(run.level);
            (staff.profession, jobs * run.staffing)
        })
    })
}

/// Share of a pop's workforce that had nothing to live on last week. `local` are all buildings at its
/// node.
pub(crate) fn explain_unemployment(
    state: &State,
    defs: &Defs,
    pop: PopId,
    local: impl Iterator<Item = BuildingId>,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let profession = state.pops.profession[pop];
    let mut hired = Vec::new();
    for building in local {
        let staff = staff_at_work(state, defs, building);
        let ours = staff.filter(|(p, people)| *p == profession && *people > 0.0);
        hired.extend(ours.map(|(_, people)| (building, people)));
    }
    // A pop may have shrunk since it was hired.
    let at_work: f64 = hired.iter().map(|(_, people)| people).sum();
    let others = state.pops.livings[pop].total();
    let workforce = workers(state, defs, pop).max(at_work + others);
    let mut sum = Sum::new(out);
    if workforce > 0.0 {
        sum.add(Cause::Whole, 1.0);
        for (building, people) in hired {
            sum.add(Cause::Building(building), -people / workforce);
        }
        for living in Livelihood::ALL {
            let people = match living {
                // Named one by one above.
                Livelihood::Job => 0.0,
                Livelihood::Property if is_owner(state, defs, pop) => workforce - at_work,
                other => living_by(state, defs, pop, other),
            };
            if people > 0.0 {
                sum.add(Cause::Living(living), -people / workforce);
            }
        }
    }
    sum.total()
}

/// Workers of a pop with one kind of living last week. Owners need none but their property.
fn living_by(state: &State, defs: &Defs, pop: PopId, living: Livelihood) -> f64 {
    let livings = &state.pops.livings[pop];
    let hired = state.pops.employed[pop];
    match living {
        Livelihood::Job => hired,
        Livelihood::Office => livings.office,
        Livelihood::Army => livings.army,
        Livelihood::Service => livings.service,
        Livelihood::Land => livings.land,
        Livelihood::Property if is_owner(state, defs, pop) => {
            (workers(state, defs, pop) - hired).max(0.0)
        }
        Livelihood::Property => 0.0,
    }
}

/// Share of a country's workforce with one kind of living last week, by node.
pub(crate) fn explain_living(
    state: &State,
    defs: &Defs,
    citizens: &[PopId],
    living: Livelihood,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let citizens = || citizens.iter().copied();
    let workforce = sum_by_node(state, citizens(), None, 1.0, |pop| {
        workers(state, defs, pop)
    });
    sum_by_node(state, citizens(), out, workforce, |pop| {
        living_by(state, defs, pop, living)
    })
}

/// Share of a pop that leans to an interest group: the group's weight for the profession, out of
/// those of all groups.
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
    let total: f64 = defs.interest_groups.ids().map(weight).sum();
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

/// Share of a country's workforce that found no job last week, from the `unemployment` of each of
/// its citizens.
pub(crate) fn explain_national_unemployment(
    state: &State,
    defs: &Defs,
    citizens: &[PopId],
    unemployment: impl Fn(PopId) -> f64,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let workers = |pop| workers(state, defs, pop);
    let workforce = sum_by_node(state, citizens.iter().copied(), None, 1.0, workers);
    sum_by_node(state, citizens.iter().copied(), out, workforce, |pop| {
        workers(pop) * unemployment(pop)
    })
}

/// `amount` of all these pops, divided by `whole`, with one term per node.
fn sum_by_node(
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
            let total: f64 = nodes
                .iter()
                .map(|node| {
                    super::market::explain_price_over_base(
                        defs,
                        &state.nodes.market[*node],
                        good,
                        None,
                    )
                })
                .sum();
            sum.add(Cause::Good(good), total / count);
        }
    }
    sum.total()
}
