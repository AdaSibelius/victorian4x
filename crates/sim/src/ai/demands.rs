//! What a country demands of others, and when it gives in.

use std::collections::{BTreeMap, BTreeSet};

use defs::{Arm, CountryId, Defs, Demand, Demands, NodeId, TreatyTerms, WarId, WorldCommand};

use super::order;
use crate::dice;
use crate::diplomacy::explain_relations;
use crate::state::State;
use crate::war::{Reach, Standoff};
use crate::{economy, forces, war};

/// Before a war breaks out, whoever has more to lose than to win gives in.
pub(super) fn reconsider(
    state: &mut State,
    defs: &Defs,
    reach: &Reach,
    country: CountryId,
    war: WarId,
) {
    let conflict = &state.diplomacy.wars[war];
    if conflict.phase.war_on().is_none() || conflict.deal.is_some() {
        return;
    }
    let Ok(side) = war::led_side(state, country, war) else {
        return;
    };
    let other = conflict.sides[1 - side].leader();
    let asked = conflict.sides[1 - side].demands();
    let gives_in = if asked.is_empty() {
        threat(state, defs, reach, country, other) < 0.0
    } else {
        let standoff = standoff(state, defs, reach, [other, country]);
        war::explain_submission_in(state, defs, &standoff, &asked, None) >= 0.0
    };
    if gives_in {
        order(state, defs, WorldCommand::Concede { country, war });
    }
}

fn standoff(state: &State, defs: &Defs, reach: &Reach, countries: [CountryId; 2]) -> Standoff {
    let relations = explain_relations(state, defs, countries[0], countries[1], None);
    Standoff::new(state, defs, reach, countries, relations)
}

fn threat(state: &State, defs: &Defs, reach: &Reach, country: CountryId, target: CountryId) -> f64 {
    let standoff = standoff(state, defs, reach, [country, target]);
    war::explain_threat_in(state, defs, country, &standoff, None)
}

/// Make demands of a country that is tempting enough. The most tempting comes first, but a chance has
/// to come for each one: only when it acts is up to the dice, never what the scores say (ADR-075).
pub(super) fn demand(state: &mut State, defs: &Defs, reach: &Reach, country: CountryId) {
    if !has_army(state, defs, country) {
        return;
    }
    let others = defs.scenario.countries.ids().filter(|id| *id != country);
    let threats = others.map(|id| (threat(state, defs, reach, country, id), id));
    let mut tempting: Vec<(f64, CountryId)> = threats.filter(|(t, _)| *t >= 0.0).collect();
    tempting.sort_by(|(a, _), (b, _)| b.total_cmp(a));
    if tempting.is_empty() {
        return;
    }
    let around = Surroundings::new(state, defs, country);
    for (_, target) in tempting {
        if !dice::once_in(&mut state.rng, defs.ai.statecraft.proposal_months) {
            continue;
        }
        let Some(demands) = aims(state, defs, &around, target) else {
            continue;
        };
        let play = WorldCommand::StartPlay {
            country,
            target,
            demands,
        };
        if order(state, defs, play) {
            return;
        }
    }
}

fn has_army(state: &State, defs: &Defs, country: CountryId) -> bool {
    let formations = &state.forces.formations;
    let mut ids = formations.country.ids();
    ids.any(|id| {
        formations.country[id] == country
            && formations.strength[id] >= defs.ai.campaigns.fit_to_fight
            && forces::arm_of(state, defs, id) == Arm::Armies
    })
}

/// What a country can reach with its demands. It is the same for every target.
pub(super) struct Surroundings {
    country: CountryId,
    /// The far ends of its links, by road and by sea. Those by sea are ports.
    across: [BTreeSet<NodeId>; 2],
    people: BTreeMap<NodeId, f64>,
}

impl Surroundings {
    pub(super) fn new(state: &State, defs: &Defs, country: CountryId) -> Self {
        let mut across = [BTreeSet::new(), BTreeSet::new()];
        for (link, sea) in economy::joined(defs, state) {
            let def = &defs.scenario.links[link];
            for (near, far) in [(def.from, def.to), (def.to, def.from)] {
                if state.governor(near) == Some(country) {
                    across[usize::from(sea)].insert(far);
                }
            }
        }
        let mut people = BTreeMap::new();
        for pop in state.pops.node.ids() {
            *people.entry(state.pops.node[pop]).or_default() += state.pops.size[pop];
        }
        Self {
            country,
            across,
            people,
        }
    }
}

/// The service of its debts, if it no longer pays them. Or else the most populous node across the
/// border. From a country overseas, a port and money instead, or money alone if it has no port to
/// give. `None` when there is no way to it.
pub(super) fn aims(
    state: &State,
    defs: &Defs,
    around: &Surroundings,
    target: CountryId,
) -> Option<Demands> {
    let country = around.country;
    let [by_road, by_sea] = &around.across;
    let from = war::payers(state, [country, target]);
    let nodes = by_road.union(by_sea).copied();
    let is_port = |node| by_sea.contains(&node);
    let possible = war::demands_on(state, defs, country, &from, nodes, is_port);
    let mut near = by_road.union(by_sea);
    let in_reach = near.any(|node| state.governor(*node) == Some(target));

    let people = |demand: &Demand| {
        let people = demand.node().and_then(|node| around.people.get(&node));
        people.copied().unwrap_or(0.0)
    };
    let largest = |wanted: &dyn Fn(&Demand) -> bool| {
        let found = possible.iter().copied().filter(|demand| wanted(demand));
        found.max_by(|a, b| people(a).total_cmp(&people(b)))
    };
    let province = largest(&|demand| matches!(demand, Demand::Cession(n) if by_road.contains(n)));
    let held = |node: NodeId| {
        let mut treaties = state.diplomacy.in_force();
        treaties.any(|(_, treaty)| {
            treaty.terms == TreatyTerms::TreatyPort(node) && treaty.countries[0] == country
        })
    };
    let port = largest(
        &|demand| matches!(demand, Demand::TreatyPort(n) if by_sea.contains(n) && !held(*n)),
    );
    if in_reach && possible.contains(&Demand::DebtService) {
        return Demands::new(&[Demand::DebtService]);
    }
    let aims = match (province, port) {
        (Some(province), _) => vec![province],
        (None, Some(port)) => vec![port, Demand::Reparations],
        (None, None) if in_reach => vec![Demand::Reparations],
        (None, None) => return None,
    };
    Demands::new(&aims)
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use super::*;
    use crate::World;

    #[test]
    fn a_lender_threatens_a_state_that_stopped_paying_more_and_wants_its_tariffs_first() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../defs/tests/fixtures/valid");
        let defs = defs::load_defs(&data).expect("the fixture is valid");
        let mut world = World::new(Arc::new(defs), 42);
        let [lender, debtor] = [0, 1].map(CountryId);
        // Across a road from the lender's capital.
        world.state.nodes.owner[NodeId(1)] = Some(debtor);
        let loans = &mut world.state.countries.debt[debtor].loans;
        loans.entry(lender).or_default().owed = 100.0;
        let threat = |world: &World| world.explain_threat(lender, debtor, None);
        let aims = |world: &World| {
            let around = Surroundings::new(&world.state, &world.defs, lender);
            aims(&world.state, &world.defs, &around, debtor)
        };
        let service = Demands::new(&[Demand::DebtService]).expect("one is not too many");

        let before = threat(&world);
        let usual = aims(&world).expect("there is a way from one to the other");
        assert_ne!(usual, service);
        world.state.countries.debt[debtor].shut_until = 5 * 365;
        // In `ai.ron`.
        assert!((threat(&world) - before - 25.0).abs() < 1e-9);
        assert_eq!(aims(&world), Some(service));
    }
}
