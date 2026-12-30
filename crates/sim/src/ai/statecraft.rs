//! Treaties, demands, and peace: what a country signs, asks for, and settles for.

use defs::{
    Arm, CountryId, Defs, Demand, Demands, NodeId, Pact, TreatyId, TreatyPhase, TreatyTerms, WarId,
    WarPhase, WorldCommand,
};

use super::order;
use crate::diplomacy::explain_acceptance;
use crate::state::State;
use crate::{economy, forces, war};

const DAYS_PER_MONTH: u64 = 30;

pub(super) fn negotiate(state: &mut State, defs: &Defs, country: CountryId) {
    answer(state, defs, country);
    match state.diplomacy.role_of(country) {
        Some(role) => reconsider(state, defs, country, role.war),
        None => demand(state, defs, country),
    }
    propose(state, defs, country);
}

/// Sign what is worth signing, and turn down the rest.
fn answer(state: &mut State, defs: &Defs, country: CountryId) {
    let waiting: Vec<(TreatyId, CountryId, Pact)> = {
        let treaties = state.diplomacy.treaties.ids();
        let to_us = treaties.filter_map(|id| {
            let treaty = state.diplomacy.treaties[id];
            match (treaty.terms, treaty.phase, treaty.countries) {
                (TreatyTerms::Pact(pact), TreatyPhase::Proposed { .. }, [other, us])
                    if us == country =>
                {
                    Some((id, other, pact))
                }
                _ => None,
            }
        });
        to_us.collect()
    };
    for (treaty, other, pact) in waiting {
        let answer = |accept| WorldCommand::AnswerPact {
            country,
            treaty,
            accept,
        };
        let worth_it = explain_acceptance(state, defs, [other, country], pact, None) >= 0.0;
        if !(worth_it && order(state, defs, answer(true))) {
            order(state, defs, answer(false));
        }
    }
}

/// From time to time, offer everyone the first pact that both sides want. Countries take turns, so
/// that they do not all ask on the same day.
fn propose(state: &mut State, defs: &Defs, country: CountryId) {
    let turn = i64::from(state.date.months()) + i64::from(country.0);
    if turn % i64::from(defs.ai.statecraft.proposal_months) != 0 {
        return;
    }
    for partner in defs.scenario.countries.ids().filter(|id| *id != country) {
        let sides = [country, partner];
        let wanted = |state: &State, pact: &Pact| {
            let both = [sides, [partner, country]];
            both.iter()
                .all(|sides| explain_acceptance(state, defs, *sides, *pact, None) >= 0.0)
        };
        let new =
            |state: &State, pact: &Pact| state.diplomacy.pact(country, partner, *pact).is_none();
        let pact = Pact::ALL
            .into_iter()
            .find(|p| new(state, p) && wanted(state, p) && worth_asking(state, defs, sides, *p));
        if let Some(pact) = pact {
            let offer = WorldCommand::ProposePact {
                country,
                partner,
                pact,
            };
            order(state, defs, offer);
        }
    }
}

/// Whether the first country never offered the second this pact in vain, or has come to want it
/// clearly more since.
fn worth_asking(state: &State, defs: &Defs, sides: [CountryId; 2], pact: Pact) -> bool {
    let [country, partner] = sides;
    let refused = state.diplomacy.refused.get(&(country, partner, pact));
    refused.is_none_or(|then| {
        let now = explain_acceptance(state, defs, [partner, country], pact, None);
        now >= then + defs.ai.statecraft.repeat_offer_at
    })
}

/// Before a war breaks out, whoever has more to lose than to win gives in.
fn reconsider(state: &mut State, defs: &Defs, country: CountryId, war: WarId) {
    let conflict = &state.diplomacy.wars[war];
    if !matches!(conflict.phase, WarPhase::Play { .. }) {
        return;
    }
    let Ok(side) = war::led_side(state, country, war) else {
        return;
    };
    let other = conflict.sides[1 - side].leader();
    let gives_in = if side == 0 {
        war::explain_threat(state, defs, country, other, None) < 0.0
    } else {
        let demands = &conflict.demands;
        war::explain_submission(state, defs, [other, country], demands, None) >= 0.0
    };
    if gives_in {
        order(state, defs, WorldCommand::Concede { country, war });
    }
}

/// Make demands of the country that is the most tempting, if any is tempting enough.
fn demand(state: &mut State, defs: &Defs, country: CountryId) {
    if !has_army(state, defs, country) {
        return;
    }
    let others = defs.scenario.countries.ids().filter(|id| *id != country);
    let threats = others.map(|id| {
        let threat = war::explain_threat(state, defs, country, id, None);
        (threat, id)
    });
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

/// The most populous node across the border. From a country overseas, a port and money instead, or
/// money alone if it has no port to give. `None` when there is no way to it.
fn aims(state: &State, defs: &Defs, country: CountryId, target: CountryId) -> Option<Demands> {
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
    let aims = match (province, port) {
        (Some(province), _) => vec![province],
        (None, Some(port)) => vec![port, Demand::Reparations],
        (None, None) if in_reach() => vec![Demand::Reparations],
        (None, None) => return None,
    };
    Demands::new(&aims)
}

/// Sign an acceptable peace, admit defeat, or offer what the enemy would sign.
pub(super) fn seek_peace(state: &mut State, defs: &Defs, country: CountryId) {
    let Some(war) = state.diplomacy.role_of(country).map(|role| role.war) else {
        return;
    };
    let Ok(side) = war::led_side(state, country, war) else {
        return;
    };
    let conflict = &state.diplomacy.wars[war];
    let WarPhase::Fought { since } = conflict.phase else {
        return;
    };
    let readiness =
        |side, terms: &Demands| war::explain_acceptance(state, defs, war, side, terms, None);
    let theirs = conflict.sides[1 - side].offer;
    if theirs.is_some_and(|terms| readiness(side, &terms) >= 0.0) {
        order(state, defs, WorldCommand::AcceptPeace { country, war });
        return;
    }
    let losing = war::score_for(state, defs, war, side) < 0.0;
    if side == 1 && losing && readiness(side, &conflict.demands) >= 0.0 {
        order(state, defs, WorldCommand::Concede { country, war });
        return;
    }
    let goals = match side {
        0 => conflict.demands,
        _ => Demands::new(&[Demand::Reparations]).expect("one is not too many"),
    };
    let signs = |terms: &Demands| readiness(1 - side, terms) >= 0.0;
    let patience = u64::from(defs.ai.campaigns.patience_months) * DAYS_PER_MONTH;
    let terms = if signs(&goals) {
        Some(goals)
    } else if state.days_elapsed - since >= patience {
        let less = most_accepted(&goals, signs);
        let nothing = Demands::default();
        less.filter(|terms| *terms != nothing || readiness(side, &nothing) >= 0.0)
    } else {
        None
    };
    if let Some(demands) = terms.filter(|terms| conflict.sides[side].offer != Some(*terms)) {
        let offer = WorldCommand::OfferPeace {
            country,
            war,
            demands,
        };
        order(state, defs, offer);
    }
}

/// As many of the goals, the first ones first, as the enemy would grant together. `None` when it
/// would not even sign a peace that changes nothing.
fn most_accepted(goals: &Demands, signs: impl Fn(&Demands) -> bool) -> Option<Demands> {
    let mut granted: Vec<Demand> = Vec::new();
    for goal in goals.iter() {
        granted.push(goal);
        if !Demands::new(&granted).is_some_and(|terms| signs(&terms)) {
            granted.pop();
        }
    }
    Demands::new(&granted).filter(signs)
}
