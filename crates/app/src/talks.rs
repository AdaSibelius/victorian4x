//! What the player is about to demand or offer in a conflict that has not come to war.

use defs::{Demand, Demands, WarId};

/// Which page of F10 is open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DiplomacyPage {
    /// One power at a time.
    #[default]
    Powers,
    /// Crises, spheres, and partitions of all countries.
    Concert,
}

/// UI-only. Nothing in here has been ordered.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Talks {
    war: Option<WarId>,
    /// What to demand when joining, or in addition.
    pub claim: Option<Demand>,
    /// What each side would get.
    gains: [Vec<Demand>; 2],
}

impl Talks {
    /// What is offered in one conflict says nothing about another.
    pub fn about(&mut self, war: WarId) {
        if self.war != Some(war) {
            *self = Self {
                war: Some(war),
                ..Self::default()
            };
        }
    }

    pub fn war(&self) -> Option<WarId> {
        self.war
    }

    pub fn is_granted(&self, side: usize, demand: Demand) -> bool {
        self.gains[side].contains(&demand)
    }

    pub fn toggle(&mut self, side: usize, demand: Demand) {
        let granted = self.is_granted(side, demand);
        self.gains[side].retain(|other| *other != demand);
        if !granted {
            self.gains[side].push(demand);
        }
    }

    /// Only what is still among the demands of each side.
    pub fn gains(&self, demanded: [Demands; 2]) -> [Demands; 2] {
        [0, 1].map(|side| {
            let kept = self.gains[side].iter().copied();
            let kept: Vec<Demand> = kept.filter(|d| demanded[side].contains(*d)).collect();
            Demands::new(&kept).expect("no more than one side demanded")
        })
    }
}
