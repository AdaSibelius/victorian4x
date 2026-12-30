//! The state of version 13.

use std::collections::BTreeMap;
use std::sync::Arc;

use defs::{CountryId, Date, FrontId, IdVec, LogEntry, NodeId, TreatyId, WarId};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;

use crate::state::{
    Buildings, Companies, Countries, Diplomacy, Forces, Front, Links, LoggedCommand, Nodes, Pops,
    Shipments, State, Treaty, War,
};

/// Also the shape of version 12.
#[derive(Deserialize)]
pub(in crate::save) struct StateV13 {
    date: Date,
    days_elapsed: u64,
    seed: u64,
    rng: ChaCha8Rng,
    log: Arc<Vec<LogEntry>>,
    commands: Vec<LoggedCommand>,
    countries: Countries,
    nodes: Nodes,
    links: Links,
    shipments: Shipments,
    buildings: Buildings,
    pops: Pops,
    forces: Forces,
    diplomacy: DiplomacyV13,
    companies: Companies,
}

/// Also the shape of versions 7 to 12.
#[derive(Deserialize)]
pub(in crate::save) struct DiplomacyV13 {
    treaties: IdVec<TreatyId, Treaty>,
    grudges: BTreeMap<(CountryId, CountryId), f64>,
    wars: IdVec<WarId, War>,
    fronts: IdVec<FrontId, Front>,
    occupied: BTreeMap<NodeId, CountryId>,
}

impl StateV13 {
    pub(in crate::save) fn migrate(self) -> State {
        State {
            date: self.date,
            days_elapsed: self.days_elapsed,
            seed: self.seed,
            rng: self.rng,
            log: self.log,
            commands: self.commands,
            countries: self.countries,
            nodes: self.nodes,
            links: self.links,
            shipments: self.shipments,
            buildings: self.buildings,
            pops: self.pops,
            forces: self.forces,
            diplomacy: self.diplomacy.migrate(),
            companies: self.companies,
        }
    }
}

impl DiplomacyV13 {
    /// Nobody remembers which offers were refused.
    pub(in crate::save) fn migrate(self) -> Diplomacy {
        Diplomacy {
            treaties: self.treaties,
            grudges: self.grudges,
            refused: BTreeMap::new(),
            wars: self.wars,
            fronts: self.fronts,
            occupied: self.occupied,
        }
    }
}
