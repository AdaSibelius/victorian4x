//! How a country ends its wars.

use defs::{CountryId, Defs, Demand, Demands, WarPhase, WorldCommand};

use super::order;
use crate::state::State;
use crate::war;

const DAYS_PER_MONTH: u64 = 30;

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
    if theirs.is_some_and(|terms| readiness(side, &terms.asks) >= 0.0) {
        order(state, defs, WorldCommand::AcceptPeace { country, war });
        return;
    }
    let losing = war::score_for(state, defs, war, side) < 0.0;
    let asked = conflict.sides[1 - side].demands();
    if losing && !asked.is_empty() && readiness(side, &asked) >= 0.0 {
        order(state, defs, WorldCommand::Concede { country, war });
        return;
    }
    let mut goals = conflict.sides[side].demands();
    if goals.is_empty() {
        goals = Demands::new(&[Demand::Reparations]).expect("one is not too many");
    }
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
    let ours = conflict.sides[side].offer.map(|offer| offer.asks);
    if let Some(demands) = terms.filter(|terms| ours != Some(*terms)) {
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
