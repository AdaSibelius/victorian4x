//! National laws: what they allow, and who cares.

use serde::{Deserialize, Serialize};

use crate::{IgId, LawId, TechId};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LawDef<T = TechId, I = IgId> {
    pub key: String,
    pub name: String,
    pub effect: LawEffect,
    /// Groups without one are indifferent.
    pub stances: Vec<Stance<I>>,
    /// Omit when available from the start.
    pub unlocked_by: Option<T>,
}

/// A country has one law of each kind in force.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LawKind {
    Trade,
    Taxation,
    Colonial,
}

/// Tariffs and taxes are shares of a price or income.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum LawEffect {
    /// The tariffs a country may charge.
    Trade { least: f64, most: f64 },
    /// The income tax a country may charge.
    Taxation { least: f64, most: f64 },
    /// Both numbers multiply those of the colonization rules. Without growth, a country can
    /// found no colonies.
    Colonial { growth: f64, bureaucracy: f64 },
}

impl LawEffect {
    pub fn kind(self) -> LawKind {
        match self {
            Self::Trade { .. } => LawKind::Trade,
            Self::Taxation { .. } => LawKind::Taxation,
            Self::Colonial { .. } => LawKind::Colonial,
        }
    }
}

/// What an interest group makes of a law while it is in force.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stance<I = IgId> {
    pub group: I,
    /// Points of approval.
    pub approval: f64,
    /// Multiplies the group's strength.
    pub clout: f64,
}

/// One law of each kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LawSet<L = LawId> {
    pub trade: L,
    pub taxation: L,
    pub colonial: L,
}

impl LawSet {
    pub fn each(self) -> [LawId; 3] {
        [self.trade, self.taxation, self.colonial]
    }

    /// Replace the law of a kind.
    pub fn enact(&mut self, kind: LawKind, law: LawId) {
        match kind {
            LawKind::Trade => self.trade = law,
            LawKind::Taxation => self.taxation = law,
            LawKind::Colonial => self.colonial = law,
        }
    }
}
