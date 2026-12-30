//! Derivations of battles, blockades, and the way to peace. A `side` is 0 for those who made the
//! demands and 1 for the others.

use defs::{Demands, FormationId, FrontId, LinkId, Term, WarId};

use crate::{forces, war, World};

impl World {
    /// Fighting power of a fleet or army.
    pub fn explain_power(&self, formation: FormationId, out: Option<&mut Vec<Term>>) -> f64 {
        forces::explain_power(&self.state, &self.defs, formation, out)
    }

    /// Power with which one side attacks along a front.
    pub fn explain_attack(&self, front: FrontId, side: usize, out: Option<&mut Vec<Term>>) -> f64 {
        war::explain_attack(&self.state, &self.defs, front, side, out)
    }

    /// Power with which one side holds its end of a front.
    pub fn explain_defense(&self, front: FrontId, side: usize, out: Option<&mut Vec<Term>>) -> f64 {
        war::explain_defense(&self.state, &self.defs, front, side, out)
    }

    /// Share of the way between its two nodes by which a front moves in a day, above 0 toward the
    /// node of side 1.
    pub fn explain_advance(&self, front: FrontId, out: Option<&mut Vec<Term>>) -> f64 {
        war::explain_advance(&self.state, &self.defs, front, out)
    }

    /// Share of a sea lane that the fleets of one side of a war control.
    pub fn explain_sea_control(
        &self,
        war: WarId,
        side: usize,
        lane: LinkId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        war::explain_control(&self.state, &self.defs, war, side, lane, out)
    }

    /// Share of a sea lane's capacity that enemy fleets close.
    pub fn explain_blockade(&self, lane: LinkId, out: Option<&mut Vec<Term>>) -> f64 {
        war::explain_blockade(&self.state, &self.defs, lane, out)
    }

    /// From -100 to 100: above 0, side 0 is winning.
    pub fn explain_war_score(&self, war: WarId, out: Option<&mut Vec<Term>>) -> f64 {
        war::explain_score(&self.state, &self.defs, war, out)
    }

    /// Points by which a war has worn out one side. They make it readier for peace, and its people
    /// restless.
    pub fn explain_exhaustion(&self, war: WarId, side: usize, out: Option<&mut Vec<Term>>) -> f64 {
        war::explain_exhaustion(&self.state, &self.defs, war, side, out)
    }

    /// Points for or against a peace that grants `demands` to the enemy, as `side` sees it. From 0
    /// on, it is worth signing.
    pub fn explain_peace_acceptance(
        &self,
        war: WarId,
        side: usize,
        demands: &Demands,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        war::explain_acceptance(&self.state, &self.defs, war, side, demands, out)
    }
}
