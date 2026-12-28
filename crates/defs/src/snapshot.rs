//! Immutable view of the simulation, published to the UI.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::{
    BuildingId, BuildingTypeId, ComponentId, CountryId, Date, DesignId, Figure, FormationId,
    GoodId, History, IdVec, LawSet, LinkId, LinkPriority, Measure, MethodId, NodeId, Parts, PopId,
    ProfessionId, ProjectId, ResearchShares, TechId, TickSpeed, Work, WorldCommand,
};

#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub date: Date,
    /// Days simulated since the campaign start.
    pub days_elapsed: u64,
    pub speed: TickSpeed,
    /// Oldest first. Shared, so publishing a snapshot does not copy the log.
    pub log: Arc<Vec<LogEntry>>,
    /// World commands that take effect with the next day, oldest first.
    pub waiting: Vec<WorldCommand>,
    /// Why the latest world command was refused; `None` when it was accepted.
    pub refusal: Option<String>,

    /// Every number the UI shows, with its derivation.
    pub figures: BTreeMap<Measure, Figure>,
    pub history: Arc<History>,

    /// `None` is an uncolonized frontier.
    pub owners: IdVec<NodeId, Option<CountryId>>,
    pub techs: IdVec<CountryId, BTreeSet<TechId>>,
    pub unlocked_components: IdVec<CountryId, BTreeSet<ComponentId>>,
    pub laws: IdVec<CountryId, LawSet>,
    pub research: IdVec<CountryId, ResearchRow>,
    pub markets: Vec<MarketRow>,
    pub buildings: IdVec<BuildingId, BuildingRow>,
    /// Queue after queue, each in the order it is built.
    pub projects: Vec<ProjectRow>,
    pub links: IdVec<LinkId, LinkPriority>,
    pub pops: IdVec<PopId, PopRow>,
    pub designs: IdVec<DesignId, DesignRow>,
    /// Yard queue after yard queue, each in the order it is built.
    pub yard_orders: Vec<YardOrderRow>,
    pub formations: IdVec<FormationId, FormationRow>,
}

/// Active tech, branch shares, and spare points for one country (in [`TechBranch::ALL`] order).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResearchRow {
    pub active: [Option<TechId>; 3],
    pub shares: ResearchShares,
    pub spare: [f64; 3],
}

/// The trade in one good at one node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MarketRow {
    pub node: NodeId,
    pub good: GoodId,
    /// Who offered the most at the last market.
    pub top_supplier: Option<BuildingId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuildingRow {
    pub node: NodeId,
    pub building_type: BuildingTypeId,
    pub method: MethodId,
    /// The method it switches to once its equipment is complete.
    pub pending: Option<MethodId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProjectRow {
    pub id: ProjectId,
    pub node: NodeId,
    pub work: Work,
    /// Position in the queue of its node. Only the first receives goods and work.
    pub place: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PopRow {
    pub node: NodeId,
    pub profession: ProfessionId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DesignRow {
    pub country: CountryId,
    pub parts: Parts,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct YardOrderRow {
    pub id: ProjectId,
    pub building: BuildingId,
    pub node: NodeId,
    pub design: DesignId,
    pub count: u16,
    /// Position in the queue of its yard. Only the first receives goods and work.
    pub place: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VoyageRow {
    pub to: NodeId,
    /// `days_elapsed` on the day it gets there.
    pub arrives: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormationRow {
    pub country: CountryId,
    pub design: DesignId,
    pub count: u16,
    /// Where it is, or where it left when it is under way.
    pub node: NodeId,
    pub voyage: Option<VoyageRow>,
}

/// A simulation event that ends [`TickSpeed::RunToInterrupt`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Interrupt {
    NewYear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogEntry {
    pub date: Date,
    pub interrupt: Interrupt,
}
