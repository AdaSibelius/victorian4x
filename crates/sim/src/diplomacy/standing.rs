//! Which countries the others have to reckon with.

use defs::{Arm, Cause, Concert, CountryId, Defs, IdVec, Term};

use crate::explain::Sum;
use crate::state::State;
use crate::{economy, forces};

/// What every country has of the armies, fleets, and wages of the world.
pub(crate) struct Standing {
    /// Fighting power.
    armies: IdVec<CountryId, f64>,
    fleets: IdVec<CountryId, f64>,
    wages: IdVec<CountryId, f64>,
}

impl Standing {
    pub(crate) fn new(state: &State, defs: &Defs) -> Self {
        let nothing = || {
            let countries = state.countries.treasury.iter();
            countries.map(|_| 0.0).collect::<IdVec<CountryId, f64>>()
        };
        let (mut armies, mut fleets, mut wages) = (nothing(), nothing(), nothing());
        let formations = &state.forces.formations;
        for id in formations.country.ids() {
            let of_arm = match forces::arm_of(state, defs, id) {
                Arm::Armies => &mut armies,
                Arm::Ships => &mut fleets,
            };
            of_arm[formations.country[id]] += forces::explain_power(state, defs, id, None);
        }
        for pop in state.pops.node.ids() {
            if let Some(country) = state.governor(state.pops.node[pop]) {
                wages[country] += state.pops.employed[pop] * state.pops.wage[pop];
            }
        }
        // Nobody is hired before the first market day.
        if wages.iter().all(|pounds| *pounds <= 0.0) {
            let on_offer = economy::wages_on_offer(state, defs);
            for node in on_offer.ids() {
                if let Some(country) = state.governor(node) {
                    wages[country] += on_offer[node];
                }
            }
        }
        Self {
            armies,
            fleets,
            wages,
        }
    }

    /// Points for its share of the power of all armies, of all fleets, and of the wages of the
    /// world.
    pub(crate) fn explain(
        &self,
        defs: &Defs,
        country: CountryId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let rules = &defs.diplomacy.crises;
        let mut sum = Sum::new(out);
        for (cause, all, weight) in [
            (Concert::ShareOfArmies, &self.armies, rules.armies_weight),
            (Concert::ShareOfFleets, &self.fleets, rules.fleets_weight),
            (Concert::ShareOfWages, &self.wages, rules.wages_weight),
        ] {
            let world: f64 = all.iter().sum();
            if world > 0.0 {
                sum.add(Cause::Concert(cause), weight * all[country] / world);
            }
        }
        sum.total()
    }

    pub(super) fn fleets(&self, country: CountryId) -> f64 {
        self.fleets[country]
    }

    /// Of the fighting power of two countries, what the first has. Nothing if neither has any.
    pub(super) fn share_of_power(&self, country: CountryId, other: CountryId) -> f64 {
        let power = |id: CountryId| self.armies[id] + self.fleets[id];
        share(power(country), power(other))
    }

    /// The same of the wages that two countries earn.
    pub(super) fn share_of_wages(&self, country: CountryId, other: CountryId) -> f64 {
        share(self.wages[country], self.wages[other])
    }

    /// The strongest first. A country without anything is none of them.
    pub(crate) fn great_powers(&self, defs: &Defs) -> Vec<CountryId> {
        let all = self
            .wages
            .ids()
            .map(|id| (self.explain(defs, id, None), id));
        let mut ranked: Vec<(f64, CountryId)> = all.filter(|(points, _)| *points > 0.0).collect();
        ranked.sort_by(|(a, first), (b, second)| b.total_cmp(a).then(first.cmp(second)));
        let most = defs.diplomacy.crises.great_powers as usize;
        ranked.into_iter().take(most).map(|(_, id)| id).collect()
    }
}

fn share(ours: f64, theirs: f64) -> f64 {
    if ours > 0.0 {
        ours / (ours + theirs)
    } else {
        0.0
    }
}

pub(crate) fn is_great_power(state: &State, defs: &Defs, country: CountryId) -> bool {
    Standing::new(state, defs)
        .great_powers(defs)
        .contains(&country)
}
