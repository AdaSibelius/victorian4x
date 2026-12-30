//! The state of version 13.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use defs::{
    Bargain, Claim, CountryId, Date, Demands, FrontId, IdVec, LogEntry, NodeId, TreatyId, WarId,
    WarPhase,
};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;

use crate::state::{
    Buildings, Companies, Countries, Diplomacy, Forces, Front, Links, LoggedCommand, Nodes, Pops,
    Shipments, Side, State, Treaty, War,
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
    wars: IdVec<WarId, WarV13>,
    fronts: IdVec<FrontId, Front>,
    occupied: BTreeMap<NodeId, CountryId>,
}

#[derive(Deserialize)]
struct WarV13 {
    sides: [SideV13; 2],
    demands: Demands,
    phase: WarPhase,
}

#[derive(Deserialize)]
struct SideV13 {
    members: Vec<CountryId>,
    losses: f64,
    trade_stopped: f64,
    offer: Option<Demands>,
}

impl WarV13 {
    /// Only the first side made demands, and its leader made all of them.
    fn migrate(self) -> War {
        let mut sides = self.sides.map(SideV13::migrate);
        let by = sides[0].leader();
        let claims = self.demands.iter().map(|demand| Claim { by, demand });
        sides[0].claims = claims.collect();
        War {
            sides,
            phase: self.phase,
            deal: None,
        }
    }
}

impl SideV13 {
    fn migrate(self) -> Side {
        let grants = Demands::default();
        Side {
            members: self.members,
            claims: Vec::new(),
            called: BTreeSet::new(),
            losses: self.losses,
            trade_stopped: self.trade_stopped,
            offer: self.offer.map(|asks| Bargain { asks, grants }),
        }
    }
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
    /// Nobody remembers which offers were refused, divided any frontiers, or raced at sea.
    pub(in crate::save) fn migrate(self) -> Diplomacy {
        Diplomacy {
            treaties: self.treaties,
            grudges: self.grudges,
            refused: BTreeMap::new(),
            wars: self.wars.into_iter().map(WarV13::migrate).collect(),
            fronts: self.fronts,
            occupied: self.occupied,
            partitions: BTreeMap::new(),
            naval_races: BTreeSet::new(),
        }
    }
}
