//! What countries make of the conflicts that have not come to war.

use defs::{CountryId, Demands, Term, WarId};

use super::Overview;
use crate::war;

impl Overview<'_> {
    pub fn explain_standing(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        self.nations.standing().explain(&self.defs, country, out)
    }

    pub fn great_powers(&self) -> Vec<CountryId> {
        self.nations.standing().great_powers(&self.defs)
    }

    pub fn explain_power_at(
        &self,
        war: WarId,
        country: CountryId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        war::explain_power_at(&self.state, &self.defs, &self.reach, war, country, out)
    }

    pub fn explain_power_of_side(
        &self,
        war: WarId,
        side: usize,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        war::explain_power_of_side(&self.state, &self.defs, &self.reach, war, side, out)
    }

    pub fn explain_backing(
        &self,
        war: WarId,
        side: usize,
        country: CountryId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let place = (war, side);
        war::explain_backing(&self.state, &self.defs, &self.reach, country, place, out)
    }

    pub fn explain_deal(
        &self,
        war: WarId,
        side: usize,
        gains: &[Demands; 2],
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let stakes = self.stakes.get(&war);
        stakes.map_or(0.0, |stakes| stakes.explain(side, gains, out))
    }

    pub fn explain_agreement(
        &self,
        war: WarId,
        country: CountryId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        war::explain_agreement(&self.state, &self.defs, &self.reach, war, country, out)
    }
}
