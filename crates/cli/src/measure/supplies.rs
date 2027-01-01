//! What armies and fleets got of what they needed.

use std::collections::BTreeMap;

use defs::{Defs, GoodId, IdVec};
use sim::World;

/// Sums over the days of a campaign.
pub struct Supplies {
    needed: IdVec<GoodId, f64>,
    used: IdVec<GoodId, f64>,
}

impl Supplies {
    pub fn new(defs: &Defs) -> Self {
        let none: IdVec<GoodId, f64> = defs.goods.iter().map(|_| 0.0).collect();
        Self {
            needed: none.clone(),
            used: none,
        }
    }

    pub fn day_passed(&mut self, world: &World) {
        for day in world.state().forces.formations.last_day.iter().flatten() {
            for good in world.defs().goods.ids() {
                self.needed[good] += day.needed[good];
                self.used[good] += day.used[good];
            }
        }
    }

    /// The part of it that they got, by the name of each good that they needed.
    pub fn finish(&self, defs: &Defs) -> BTreeMap<String, f64> {
        let goods = defs.goods.ids().filter(|good| self.needed[*good] > 0.0);
        let share = |good| self.used[good] / self.needed[good];
        goods
            .map(|good| (defs.goods[good].key.clone(), share(good)))
            .collect()
    }
}
