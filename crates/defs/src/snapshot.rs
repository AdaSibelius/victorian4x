//! Immutable view of the simulation, published to the UI.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::{
    BuildingId, BuildingTypeId, CompanyId, ComponentId, CountryId, Date, Demands, DesignId, Figure,
    FormationId, FrontId, GoodId, History, IdVec, IndustryId, LawSet, LinkId, LinkPriority,
    Measure, MethodId, Mission, NodeId, Parts, PopId, ProfessionId, ProjectId, ResearchShares,
    TechId, TickSpeed, TreatyId, TreatyPhase, TreatyTerms, WarId, WarPhase, Work, WorldCommand,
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
    pub demands: Demands,
    pub phase: WarPhase,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SideRow {
    /// The first one leads, and signs the peace for all.
    pub members: Vec<CountryId>,
    /// What it demands for peace.
    pub offer: Option<Demands>,
}

/// Two nodes under opposite sides of a war, in the order of its sides, and the way between them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrontRow {
    pub war: WarId,
    pub link: LinkId,
    pub ends: [NodeId; 2],
    pub open: bool,
}

impl WarRow {
    /// `None` for a country that has no part in it.
    pub fn side_of(&self, country: CountryId) -> Option<usize> {
        let mut sides = self.sides.iter();
        sides.position(|side| side.members.contains(&country))
    }
}

/// Something that happened, for the event log. One that the player has to know about ends
/// [`TickSpeed::RunToInterrupt`], and an urgent one pauses at every speed. Saves store the variant's position: add new variants at the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Interrupt {
    NewYear,
    PactProposed(TreatyId),
    PactSigned(TreatyId),
    /// Turned down, taken back, or left without an answer for too long.
    PactRefused(TreatyId),
    /// Broken, given up, or run out.
    TreatyEnded(TreatyId),
    DemandsMade(WarId),
    WarDeclared(WarId),
    PeaceOffered {
        war: WarId,
        by: CountryId,
    },
    /// One side gave in before the war, or both agreed on a peace.
    PeaceSigned(WarId),
    /// Taken from the enemy, or taken back.
    NodeTaken {
        node: NodeId,
        by: CountryId,
    },
    FrontierClaimed {
        node: NodeId,
        by: CountryId,
    },
    /// A colony is done, and its node belongs to the country that founded it.
    ColonyEstablished {
        node: NodeId,
        by: CountryId,
    },
    /// A country did not pay the interest on its bonds for too long.
    Bankrupt(CountryId),
}

impl Interrupt {
    /// Whether a player that it concerns should decide something before another day passes.
    pub fn is_urgent(self) -> bool {
        match self {
            Self::DemandsMade(_)
            | Self::WarDeclared(_)
            | Self::PeaceOffered { .. }
            | Self::NodeTaken { .. } => true,
            Self::NewYear
            | Self::PactProposed(_)
            | Self::PactSigned(_)
            | Self::PactRefused(_)
            | Self::TreatyEnded(_)
            | Self::PeaceSigned(_)
            | Self::FrontierClaimed { .. }
            | Self::ColonyEstablished { .. }
            | Self::Bankrupt(_) => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogEntry {
    pub date: Date,
    pub interrupt: Interrupt,
}
