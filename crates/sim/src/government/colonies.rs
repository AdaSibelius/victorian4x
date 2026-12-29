//! Colonies on frontiers: claimed, supplied through the local market, and one day part of the
//! country that founded them.

use defs::{Cause, CountryId, Defs, GoodId, Interrupt, NodeId, Term};

use super::administration::share_for_colonies;
use super::laws::{allows_colonies, colonial_factors};
use crate::explain::Sum;
use crate::state::{no_goods, Colony, ColonyMonth, State};

/// Counts as established despite rounding.
const ESTABLISHED: f64 = 1.0 - 1e-9;

/// Only the first claim to a node counts.
pub(crate) fn claim(state: &mut State, defs: &Defs, country: CountryId, node: NodeId) {
    let colony = &mut state.nodes.colony[node];
    if colony.is_some() {
        return;
    }
    *colony = Some(Colony {
        country,
        earlier: 0.0,
        last_month: None,
        delivered: no_goods(defs),
    });
    state.report(Interrupt::FrontierClaimed { node, by: country });
}

pub(crate) fn abandon(state: &mut State, country: CountryId, node: NodeId) {
    let colony = &mut state.nodes.colony[node];
    if colony.as_ref().is_some_and(|c| c.country == country) {
        *colony = None;
    }
}

/// Bureaucracy that each colony of a country ties up.
pub(crate) fn bureaucracy_needed(state: &State, defs: &Defs, country: CountryId) -> f64 {
    let (_, factor) = colonial_factors(defs, state.countries.laws[country].colonial);
    defs.governance.colonization.bureaucracy * factor
}

/// What the state still has to buy at the colony for the month. Nothing while its laws let no
/// colony grow.
pub(crate) fn missing_supplies(state: &State, defs: &Defs, colony: &Colony) -> Vec<(GoodId, f64)> {
    if !allows_colonies(defs, state.countries.laws[colony.country]) {
        return Vec::new();
    }
    let supplies = defs.governance.colonization.supplies.iter();
    supplies
        .map(|item| (item.good, item.amount - colony.delivered[item.good]))
        .filter(|(_, amount)| *amount > 0.0)
        .collect()
}

/// A month of work at every colony, with the bureaucracy its state can spare and the goods that
/// arrived. An established colony becomes a part of its country, with everyone and everything
/// in it.
pub(super) fn grow(state: &mut State, defs: &Defs) {
    let countries = state.countries.laws.ids();
    let spared: Vec<f64> = countries
        .map(|country| share_for_colonies(state, defs, country))
        .collect();
    for node in state.nodes.colony.ids() {
        let Some(mut colony) = state.nodes.colony[node].take() else {
            continue;
        };
        let known = &state.countries.techs[colony.country];
        let bonuses = defs.governance.colonization.tech_bonuses.iter();
        let techs = bonuses.map(|bonus| bonus.tech);
        let month = ColonyMonth {
            law: state.countries.laws[colony.country].colonial,
            techs: techs.filter(|tech| known.contains(tech)).collect(),
            bureaucracy: spared[usize::from(colony.country.0)],
            supplies: supplied(defs, &colony),
        };
        use_supplies(defs, &mut colony, &month);
        colony.earlier = explain_progress(defs, &colony, None);
        colony.last_month = Some(month);
        if explain_progress(defs, &colony, None) >= ESTABLISHED {
            let by = colony.country;
            state.nodes.owner[node] = Some(by);
            state.report(Interrupt::ColonyEstablished { node, by });
        } else {
            state.nodes.colony[node] = Some(colony);
        }
    }
}

fn supplied(defs: &Defs, colony: &Colony) -> f64 {
    let supplies = defs.governance.colonization.supplies.iter();
    supplies
        .map(|item| colony.delivered[item.good] / item.amount)
        .fold(1.0, f64::min)
}

/// Goods are used in proportion to the work done. More of one does not replace another.
fn use_supplies(defs: &Defs, colony: &mut Colony, month: &ColonyMonth) {
    let (growth, _) = colonial_factors(defs, month.law);
    let work = if growth > 0.0 {
        month.bureaucracy * month.supplies
    } else {
        0.0
    };
    for item in &defs.governance.colonization.supplies {
        let stored = &mut colony.delivered[item.good];
        *stored = (*stored - item.amount * work).max(0.0);
    }
}

/// Share of a colony's establishment that its last month brought.
pub(crate) fn explain_growth(defs: &Defs, month: &ColonyMonth, out: Option<&mut Vec<Term>>) -> f64 {
    let rules = &defs.governance.colonization;
    let mut sum = Sum::new(out);
    sum.add(Cause::ColonyGrowth, rules.growth_per_month);
    let (growth, _) = colonial_factors(defs, month.law);
    sum.scale(Cause::Law(month.law), growth);
    for bonus in &rules.tech_bonuses {
        if month.techs.contains(&bonus.tech) {
            sum.scale(Cause::Tech(bonus.tech), 1.0 + bonus.bonus);
        }
    }
    sum.scale(Cause::Bureaucracy, month.bureaucracy);
    sum.scale(Cause::ColonySupplies, month.supplies);
    sum.total()
}

/// Share of a colony's establishment that is done, from 0 to 1.
pub(crate) fn explain_progress(defs: &Defs, colony: &Colony, out: Option<&mut Vec<Term>>) -> f64 {
    let mut sum = Sum::new(out);
    sum.add(Cause::EarlierMonths, colony.earlier);
    if let Some(month) = &colony.last_month {
        let mut growth = Vec::new();
        explain_growth(defs, month, Some(&mut growth));
        for term in growth {
            sum.add(term.cause, term.amount);
        }
    }
    sum.total()
}
