//! Derivations of who counts in a crisis, and what each side makes of it before it comes to war.
//! A `side` is 0 for those who made the first demands and 1 for the others.

use defs::{CountryId, Demand, Demands, Term, WarId};

use crate::diplomacy::Standing;
use crate::war::{Reach, Stakes};
use crate::{war, World};

impl World {
    /// Points from 0 to 100 for what a country has of the armies, fleets, and wages of the world.
    pub fn explain_standing(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        Standing::new(&self.state, &self.defs).explain(&self.defs, country, out)
    }

    /// The countries that may take a side in any crisis, the strongest first.
    pub fn great_powers(&self) -> Vec<CountryId> {
        Standing::new(&self.state, &self.defs).great_powers(&self.defs)
    }

    /// Fighting power that a country can bring to where a conflict is.
    pub fn explain_power_at(
        &self,
        war: WarId,
        country: CountryId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        war::explain_power_at(&self.state, &self.defs, &self.reach(), war, country, out)
    }

    /// The same for all members of a side.
    pub fn explain_power_of_side(
        &self,
        war: WarId,
        side: usize,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        war::explain_power_of_side(&self.state, &self.defs, &self.reach(), war, side, out)
    }

    /// Points for or against joining a side, as `country` sees it. From 0 on, a country that nobody
    /// plays joins the side that has more of them.
    pub fn explain_backing(
        &self,
        war: WarId,
        side: usize,
        country: CountryId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let place = (war, side);
        war::explain_backing(&self.state, &self.defs, &self.reach(), country, place, out)
    }

    /// Points by which a side does better if each one `gains` this than if they fight. From 0 on, a
    /// leader that nobody plays signs.
    pub fn explain_deal(
        &self,
        war: WarId,
        side: usize,
        gains: &[Demands; 2],
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        self.stakes(war).explain(side, gains, out)
    }

    /// Points that granting a demand of one side costs the other one.
    pub fn explain_stake(
        &self,
        war: WarId,
        side: usize,
        demand: Demand,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        war::explain_stake(&self.state, &self.defs, (war, side), demand, out)
    }

    /// Points for or against giving up what the leader of its side signed away, as `country` sees
    /// it. From 0 on, a country that nobody plays agrees.
    pub fn explain_agreement(
        &self,
        war: WarId,
        country: CountryId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        war::explain_agreement(&self.state, &self.defs, &self.reach(), war, country, out)
    }

    fn reach(&self) -> Reach {
        Reach::new(&self.state, &self.defs)
    }

    fn stakes(&self, war: WarId) -> Stakes {
        Stakes::new(&self.state, &self.defs, &self.reach(), war)
    }
}
