//! Everything that changes during a campaign, as one column per property.

use std::collections::BTreeSet;
use std::sync::Arc;

use defs::{
    BuildingId, BuildingTypeId, Control, CountryId, Date, IdVec, LinkId, LogEntry, MethodId,
    NodeId, PopId, ProfessionId, Scenario, TechId, WorldCommand,
};
use rand_chacha::rand_core::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

/// The state hash and saves cover every field in declaration order, so any change to this type
/// or the types in it changes the save format (see `save.rs`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct State {
    pub date: Date,
    /// Days simulated since the campaign start.
    pub days_elapsed: u64,
    pub seed: u64,
    /// The only source of randomness. Drawing from it is part of the state.
    pub rng: ChaCha8Rng,
    /// Oldest first. Shared with published snapshots.
    pub log: Arc<Vec<LogEntry>>,
    /// Every accepted command, oldest first, including those waiting for the next tick.
    pub commands: Vec<LoggedCommand>,
    pub countries: Countries,
    pub nodes: Nodes,
    pub links: Links,
    pub buildings: Buildings,
    pub pops: Pops,
}

/// A command and the tick that applies it: `day` is `days_elapsed` once that tick is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoggedCommand {
    pub day: u64,
    pub command: WorldCommand,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Countries {
    /// Pounds; negative is debt.
    pub treasury: IdVec<CountryId, f64>,
    pub techs: IdVec<CountryId, BTreeSet<TechId>>,
    /// The tech being worked on.
    pub research: IdVec<CountryId, Option<TechId>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Nodes {
    /// `None` is an uncolonized frontier.
    pub owner: IdVec<NodeId, Option<CountryId>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Links {
    pub level: IdVec<LinkId, u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Buildings {
    pub node: IdVec<BuildingId, NodeId>,
    pub building_type: IdVec<BuildingId, BuildingTypeId>,
    pub method: IdVec<BuildingId, MethodId>,
    pub level: IdVec<BuildingId, u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pops {
    pub node: IdVec<PopId, NodeId>,
    pub profession: IdVec<PopId, ProfessionId>,
    /// People. Fractional, because births and migration move parts of a person per tick.
    pub size: IdVec<PopId, f64>,
}

impl State {
    pub(crate) fn from_scenario(scenario: &Scenario, seed: u64) -> Self {
        let Scenario {
            start,
            countries,
            nodes,
            links,
            buildings,
            pops,
        } = scenario;
        Self {
            date: *start,
            days_elapsed: 0,
            seed,
            rng: ChaCha8Rng::seed_from_u64(seed),
            log: Arc::default(),
            commands: Vec::new(),
            countries: Countries {
                treasury: countries.iter().map(|c| c.treasury).collect(),
                techs: countries
                    .iter()
                    .map(|c| c.techs.iter().copied().collect())
                    .collect(),
                research: countries.iter().map(|_| None).collect(),
            },
            nodes: Nodes {
                owner: nodes
                    .iter()
                    .map(|node| match node.control {
                        Control::Country(country) => Some(country),
                        Control::Frontier => None,
                    })
                    .collect(),
            },
            links: Links {
                level: links.iter().map(|l| l.level).collect(),
            },
            buildings: Buildings {
                node: buildings.iter().map(|b| b.node).collect(),
                building_type: buildings.iter().map(|b| b.building).collect(),
                method: buildings.iter().map(|b| b.method).collect(),
                level: buildings.iter().map(|b| b.level).collect(),
            },
            pops: Pops {
                node: pops.iter().map(|p| p.node).collect(),
                profession: pops.iter().map(|p| p.profession).collect(),
                size: pops.iter().map(|p| f64::from(p.size)).collect(),
            },
        }
    }
}
