//! Great powers that build ships against each other.

use std::collections::BTreeSet;

use defs::{Arm, CountryId, Defs, Pact};

use super::Nations;
use crate::forces;
use crate::state::State;

/// The great power with the strongest fleets of all but `country`, unless the two are allies.
/// Smaller countries have no rivals at sea.
pub(crate) fn rival_at_sea(
    state: &State,
    nations: &Nations,
    country: CountryId,
) -> Option<CountryId> {
    let powers = nations.great_powers();
    if !powers.contains(&country) {
        return None;
    }
    let allied = |other: CountryId| {
        let mut pacts = [Pact::Alliance, Pact::Defense].into_iter();
        pacts.any(|pact| state.diplomacy.pact(country, other, pact).is_some())
    };
    let others = powers.iter().copied();
    let others = others.filter(|other| *other != country && nations.fleets(*other) > 0.0);
    let strongest = others.max_by(|a, b| nations.fleets(*a).total_cmp(&nations.fleets(*b)));
    strongest.filter(|other| !allied(*other))
}

/// Countries with a ship on order race with their rivals who have one, too.
pub(super) fn count_races(state: &mut State, defs: &Defs) {
    let mut builders: BTreeSet<CountryId> = BTreeSet::new();
    for order in state.forces.yards.values().flatten() {
        let designs = &state.forces.designs;
        if forces::arm_of_design(state, defs, order.design) == Arm::Ships {
            builders.insert(designs.country[order.design]);
        }
    }
    state.diplomacy.naval_races.clear();
    if builders.len() < 2 {
        return;
    }
    let nations = Nations::new(state, defs);
    let rivals = builders.iter().filter_map(|country| {
        let rival = rival_at_sea(state, &nations, *country)?;
        let pair = (*country.min(&rival), *country.max(&rival));
        builders.contains(&rival).then_some(pair)
    });
    state.diplomacy.naval_races = rivals.collect();
}
