//! What governments decide, research, and are thought of, and the colonies they set up.

use std::collections::BTreeMap;

use defs::{CountryId, GoodId, LawId, PopId, ResearchShares, TechBranch, TechId};
use serde::{Deserialize, Serialize};

use super::Goods;

const BRANCHES: usize = TechBranch::ALL.len();

/// The research of a country. Arrays hold one item per [`TechBranch`], in their order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Research {
    /// The techs being worked on.
    pub active: [Option<TechId>; BRANCHES],
    pub shares: ResearchShares,
    /// Points spent so far on techs that are not known yet.
    pub progress: BTreeMap<TechId, f64>,
    /// Points that wait for a tech to be chosen.
    pub spare: [f64; BRANCHES],
}

impl Research {
    pub(crate) fn new(shares: ResearchShares) -> Self {
        Self {
            active: [None; BRANCHES],
            shares,
            progress: BTreeMap::new(),
            spare: [0.0; BRANCHES],
        }
    }

    pub fn active_in(&self, branch: TechBranch) -> Option<TechId> {
        self.active[branch as usize]
    }
}

/// Where an interest group stood at the last monthly count.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Standing {
    /// The share of all clout in the country that each pop gives the group, before laws.
    pub backing: BTreeMap<PopId, f64>,
    /// What the laws in force multiply that by, if anything.
    pub favor: BTreeMap<LawId, f64>,
    pub mood: Mood,
}

/// Points. The approval of a group is the sum of all fields.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Mood {
    pub living: f64,
    pub real_wage: f64,
    pub income_tax: f64,
    /// For groups that lent to a state that then went bankrupt.
    pub bankruptcy: f64,
    pub laws: BTreeMap<LawId, f64>,
    pub tariffs: BTreeMap<GoodId, f64>,
}

/// A colony under way on a frontier. The node changes hands once it is established.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Colony {
    pub country: CountryId,
    /// Share of the work that was done before `last_month`.
    pub earlier: f64,
    /// `None` until the first monthly count.
    pub last_month: Option<ColonyMonth>,
    /// Supplies on site.
    pub delivered: Goods,
}

/// The circumstances of a month of colonization. Growth follows from them alone.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ColonyMonth {
    pub law: LawId,
    /// Those that speed up colonies.
    pub techs: Vec<TechId>,
    /// Share of the needed bureaucracy that the state could spare.
    pub bureaucracy: f64,
    /// Share of the needed supplies that was on site: the scarcest good decides.
    pub supplies: f64,
}
