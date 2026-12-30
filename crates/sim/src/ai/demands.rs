//! What a country demands of others, and when it gives in.

use defs::{Arm, CountryId, Defs, Demand, Demands, NodeId, TreatyTerms, WarId, WorldCommand};

use super::order;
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

/// Make demands of the country that is the most tempting, if any is tempting enough.
pub(super) fn demand(state: &mut State, defs: &Defs, reach: &Reach, country: CountryId) {
    if !has_army(state, defs, country) {
        return;
    }
    let others = defs.scenario.countries.ids().filter(|id| *id != country);
    let threats = others.map(|id| (threat(state, defs, reach, country, id), id));
    let mut tempting: Vec<(f64, CountryId)> = threats.filter(|(t, _)| *t >= 0.0).collect();
    tempting.sort_by(|(a, _), (b, _)| b.total_cmp(a));
    for (_, target) in tempting {
        let Some(demands) = aims(state, defs, country, target) else {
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

/// The service of its debts, if it no longer pays them. Or else the most populous node across the
/// border. From a country overseas, a port and money instead, or money alone if it has no port to
/// give. `None` when there is no way to it.
pub(super) fn aims(
    state: &State,
    defs: &Defs,
    country: CountryId,
    target: CountryId,
) -> Option<Demands> {
    let possible = war::demandable(state, defs, [country, target]);
    let links = economy::joined(defs, state);
    let borders = |node: NodeId, by_sea: bool| {
        links
            .iter()
            .filter(|(_, sea)| *sea == by_sea)
            .any(|(link, _)| {
                let def = &defs.scenario.links[*link];
                let ours = |end| state.governor(end) == Some(country);
                (def.from == node && ours(def.to)) || (def.to == node && ours(def.from))
            })
    };
    let in_reach = || {
        let theirs = |node: &NodeId| state.governor(*node) == Some(target);
        let mut nodes = state.nodes.owner.ids().filter(theirs);
        nodes.any(|node| borders(node, false) || borders(node, true))
    };
    let people = |demand: &Demand| {
        let at = |pop: &defs::PopId| Some(state.pops.node[*pop]) == demand.node();
        let pops = state.pops.node.ids().filter(at);
        pops.map(|pop| state.pops.size[pop]).sum::<f64>()
    };
    let largest = |wanted: &dyn Fn(&Demand) -> bool| {
        let found = possible.iter().copied().filter(|demand| wanted(demand));
        found.max_by(|a, b| people(a).total_cmp(&people(b)))
    };
    let province = largest(&|demand| matches!(demand, Demand::Cession(n) if borders(*n, false)));
    let held = |node: NodeId| {
        let mut treaties = state.diplomacy.in_force();
        treaties.any(|(_, treaty)| {
            treaty.terms == TreatyTerms::TreatyPort(node) && treaty.countries[0] == country
        })
    };
    let port = largest(
        &|demand| matches!(demand, Demand::TreatyPort(n) if borders(*n, true) && !held(*n)),
    );
    if in_reach() && possible.contains(&Demand::DebtService) {
        return Demands::new(&[Demand::DebtService]);
    }
    let aims = match (province, port) {
        (Some(province), _) => vec![province],
        (None, Some(port)) => vec![port, Demand::Reparations],
        (None, None) if in_reach() => vec![Demand::Reparations],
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
        let aims = |world: &World| aims(&world.state, &world.defs, lender, debtor);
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
