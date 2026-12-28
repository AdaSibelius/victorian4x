//! Who would make demands of whom, and who would rather give in than fight.

use defs::{Cause, CountryId, Defs, Demand, Demands, Interrupt, Term};

use super::plays::{can_demand, sides_between};
use super::score::{explain_cost, subtract_costs};
use crate::diplomacy::explain_relations;
use crate::explain::Sum;
use crate::forces;
use crate::state::State;

/// How much `country` wants to make demands of `target`. From 0 on, it does.
pub(crate) fn explain_threat(
    state: &State,
    defs: &Defs,
    country: CountryId,
    target: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let rules = &defs.ai.statecraft;
    let mut sum = Sum::new(out);
    let advantage = advantage(state, defs, [country, target]);
    sum.add(Cause::MilitaryStrength, rules.strength_weight * advantage);
    let relations = explain_relations(state, defs, country, target, None);
    sum.add(Cause::Relations, -rules.relations_weight * relations);
    sum.add(Cause::RiskOfWar, -rules.risk_of_war);
    let years = years_of_peace(state, defs, country).min(rules.peace_years);
    sum.add(Cause::YearsOfPeace, rules.peace_weight * years);
    sum.total()
}

/// Since the last play or war of a country was settled, or else since the campaign began. The event
/// log is where the state remembers that.
fn years_of_peace(state: &State, defs: &Defs, country: CountryId) -> f64 {
    let settled = state.log.iter().rev().find(|entry| {
        matches!(entry.interrupt, Interrupt::PeaceSigned(war)
            if state.diplomacy.wars[war].side_of(country).is_some())
    });
    let since = settled.map_or(defs.scenario.start, |entry| entry.date);
    f64::from(state.date.months() - since.months()) / 12.0
}

/// How ready the second country is to grant `demands` to the first without a war. From 0 on, it
/// gives in.
pub(crate) fn explain_submission(
    state: &State,
    defs: &Defs,
    countries: [CountryId; 2],
    demands: &Demands,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let rules = &defs.ai.statecraft;
    let mut sum = Sum::new(out);
    let advantage = advantage(state, defs, countries);
    sum.add(Cause::MilitaryStrength, rules.strength_weight * advantage);
    sum.add(Cause::Pride, -rules.pride);
    let [_, members] = sides_between(state, countries);
    subtract_costs(&mut sum, state, defs, &members, demands);
    sum.total()
}

/// From -1, when only the allies of the second country have fleets and armies, to 1, when only
/// those of the first do. Even sides, and two without any, are at 0.
fn advantage(state: &State, defs: &Defs, countries: [CountryId; 2]) -> f64 {
    let [ours, theirs] = sides_between(state, countries).map(|members| {
        let members = members.iter();
        let power = members.map(|country| forces::national_power(state, defs, *country));
        power.sum::<f64>()
    });
    if ours + theirs > 0.0 {
        (ours - theirs) / (ours + theirs)
    } else {
        0.0
    }
}

pub(crate) fn explain_demand_cost(
    state: &State,
    defs: &Defs,
    countries: [CountryId; 2],
    demand: Demand,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let [_, members] = sides_between(state, countries);
    explain_cost(state, defs, &members, demand, out)
}

/// Everything that the first country could demand of the second now, one by one. In a war that
/// includes the nodes of its allies.
pub(crate) fn demandable(state: &State, defs: &Defs, countries: [CountryId; 2]) -> Vec<Demand> {
    let [_, target] = countries;
    let from = match state.diplomacy.war_between(countries[0], target) {
        Some(_) => sides_between(state, countries)[1].clone(),
        None => vec![target],
    };
    let nodes = state.nodes.owner.ids();
    nodes
        .flat_map(|node| [Demand::Cession(node), Demand::TreatyPort(node)])
        .chain([Demand::Reparations])
        .filter(|demand| {
            let alone = Demands::new(&[*demand]).expect("one is not too many");
            can_demand(state, defs, &from, &alone).is_ok()
        })
        .collect()
}
