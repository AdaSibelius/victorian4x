//! Shared contracts, schemas, and typed IDs for Iron Ledger.

mod command;
mod content;
mod date;
mod explain;
mod history;
mod id;
mod measure;
mod snapshot;

pub use command::{Command, LinkPriority, TickSpeed, Work, WorldCommand};
pub use content::{
    load_defs, AdministrationRules, Amount, Berths, BuildingDef, ColonizationRules, ComponentDef,
    ComponentKind, Control, CountryDef, Defs, DefsError, EconomyDef, FreightRules, GoodDef,
    GovernanceDef, HarvestRules, IndustryRules, InterestGroupDef, LaborRules, LawDef, LawEffect,
    LawKind, LawSet, LinkDef, LinkModeDef, MarketRules, MethodDef, NodeDef, PerThousand,
    PoliticsRules, PopulationRules, ProfessionDef, ResearchRules, ResearchShares, Scenario, School,
    Site, Staff, Stance, StartBuilding, StartPop, StateRules, Support, TariffInterest, TechBonus,
    TechBranch, TechDef,
};
pub use date::{Date, NoSuchDate};
pub use explain::{Cause, Term};
pub use history::{History, Week};
pub use id::{
    BuildingId, BuildingTypeId, ComponentId, CountryId, DesignId, FormationId, FrontId, GoodId, Id,
    IdVec, IgId, LawId, LinkId, LinkModeId, MethodId, NodeId, PopId, ProfessionId, ProjectId,
    TechId, TreatyId,
};
pub use measure::{Figure, Measure, Posting};
pub use snapshot::{
    BuildingRow, Interrupt, LogEntry, MarketRow, PopRow, ProjectRow, ResearchRow, Snapshot,
};
