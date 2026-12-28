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
    load_defs, Amount, Berths, BuildingDef, ComponentDef, ComponentKind, Control, CountryDef, Defs,
    DefsError, EconomyDef, FreightRules, GoodDef, HarvestRules, IndustryRules, InterestGroupDef,
    LaborRules, LinkDef, LinkModeDef, MarketRules, MethodDef, NodeDef, PopulationRules,
    ProfessionDef, Scenario, Site, Staff, StartBuilding, StartPop, StateRules, Support, TechBranch,
    TechDef,
};
pub use date::{Date, NoSuchDate};
pub use explain::{Cause, Term};
pub use history::{History, Week};
pub use id::{
    BuildingId, BuildingTypeId, ComponentId, CountryId, DesignId, FormationId, FrontId, GoodId, Id,
    IdVec, IgId, LinkId, LinkModeId, MethodId, NodeId, PopId, ProfessionId, ProjectId, TechId,
    TreatyId,
};
pub use measure::{Figure, Measure, Posting};
pub use snapshot::{BuildingRow, Interrupt, LogEntry, MarketRow, PopRow, ProjectRow, Snapshot};
