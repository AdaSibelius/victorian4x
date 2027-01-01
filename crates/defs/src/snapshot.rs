//! Immutable view of the simulation, published to the UI.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::{
    Bargain, BuildingId, BuildingTypeId, Claim, CompanyId, ComponentId, CountryId, Date, Demand,
    Demands, DesignId, Figures, FormationId, FrontId, GoodId, History, IdVec, IndustryId, LawSet,
    LinkId, LinkPriority, LogEntry, MethodId, Mission, NodeId, Parts, PopId, ProfessionId,
    ProjectId, ResearchShares, TechId, TickSpeed, TreatyId, TreatyPhase, TreatyTerms, WarId,
    WarPhase, Work, WorldCommand,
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

    /// Every number the UI shows, with its derivation. Shared, since the history of a week
    /// takes its values from those of its last day.
    pub figures: Arc<Figures>,
    pub history: Arc<History>,

    /// `None` is an uncolonized frontier.
    pub owners: IdVec<NodeId, Option<CountryId>>,
    pub techs: IdVec<CountryId, BTreeSet<TechId>>,
    pub unlocked_components: IdVec<CountryId, BTreeSet<ComponentId>>,
    pub laws: IdVec<CountryId, LawSet>,
    /// Whether the treasury sets the rates itself.
    pub automated: IdVec<CountryId, bool>,
    /// Countries whose people hold bonds of each country.
    pub lenders: IdVec<CountryId, Vec<CountryId>>,
    pub research: IdVec<CountryId, ResearchRow>,
    pub markets: Vec<MarketRow>,
    pub buildings: IdVec<BuildingId, BuildingRow>,
    /// Queue after queue, each in the order it is built.
    pub projects: Vec<ProjectRow>,
    pub links: IdVec<LinkId, LinkRow>,
    pub companies: IdVec<CompanyId, CompanyRow>,
    pub pops: IdVec<PopId, PopRow>,
    pub designs: IdVec<DesignId, DesignRow>,
    /// Yard queue after yard queue, each in the order it is built.
    pub yard_orders: Vec<YardOrderRow>,
    pub formations: IdVec<FormationId, FormationRow>,

    /// Those that are over included, as for wars and fronts, so that the log can name them.
    pub treaties: IdVec<TreatyId, TreatyRow>,
    pub wars: IdVec<WarId, WarRow>,
    pub fronts: IdVec<FrontId, FrontRow>,
    /// Nodes that an army holds against their owner, and the country it belongs to.
    pub occupied: BTreeMap<NodeId, CountryId>,
    /// Frontiers that a partition in force leaves to one of the two who signed it.
    pub partitions: BTreeMap<(TreatyId, NodeId), CountryId>,
    /// Pairs of great powers that both build ships against each other.
    pub naval_races: Vec<[CountryId; 2]>,
    /// The strongest first.
    pub great_powers: Vec<CountryId>,
    /// Frontiers with a colony under way, and whose it is.
    pub colonies: BTreeMap<NodeId, CountryId>,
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
    /// `None` if it belongs to local owners or the state.
    pub company: Option<CompanyId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkRow {
    pub priority: LinkPriority,
    /// Who runs each end of it, unless local people do.
    pub carriers: [Option<CompanyId>; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompanyRow {
    /// Whose laws hold for it.
    pub country: Option<CountryId>,
    pub home: NodeId,
    /// `None` for those that carry freight.
    pub industry: Option<IndustryId>,
    /// Whether it still does business.
    pub is_open: bool,
    /// The good of which it offers the largest share.
    pub main_good: Option<GoodId>,
    /// Whether it alone may open new places of its industry in its country.
    pub has_charter: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProjectRow {
    pub id: ProjectId,
    pub node: NodeId,
    pub work: Work,
    /// Position in the queue of its node. Only the first receives goods and work.
    pub place: u32,
    /// Paid for by owners and not by the state.
    pub is_private: bool,
    /// The company that pays for it, if one does.
    pub company: Option<CompanyId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PopRow {
    pub node: NodeId,
    pub profession: ProfessionId,
    pub enslaved: bool,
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
    pub mission: Option<Mission>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TreatyRow {
    pub terms: TreatyTerms,
    /// Who proposed a pact or won a right, and the other side.
    pub countries: [CountryId; 2],
    pub phase: TreatyPhase,
}

/// A diplomatic play, and the war it leads to unless one side gives in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WarRow {
    /// Who made the demands, and who they were made of.
    pub sides: [SideRow; 2],
    pub phase: WarPhase,
    /// Members whose leaders signed a deal, and who have not said whether they will pay for it.
    pub asked: Vec<CountryId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SideRow {
    /// The first one leads, and signs the peace for all.
    pub members: Vec<CountryId>,
    pub claims: Vec<Claim>,
    /// Allies who were called and have not answered.
    pub called: Vec<CountryId>,
    /// What it would settle for.
    pub offer: Option<Bargain>,
}

/// Two nodes under opposite sides of a war, in the order of its sides, and the way between them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrontRow {
    pub war: WarId,
    pub link: LinkId,
    pub ends: [NodeId; 2],
    pub open: bool,
}

impl SideRow {
    /// Everything it demands, whoever does.
    pub fn demands(&self) -> Demands {
        let demands: Vec<Demand> = self.claims.iter().map(|claim| claim.demand).collect();
        Demands::new(&demands).expect("I2: no side has more claims than fit")
    }
}

impl WarRow {
    /// `None` for a country that has no part in it.
    pub fn side_of(&self, country: CountryId) -> Option<usize> {
        let mut sides = self.sides.iter();
        sides.position(|side| side.members.contains(&country))
    }
}
