//! Shared contracts, schemas, and typed IDs for Iron Ledger.

mod command;
mod content;
mod date;
mod explain;
mod id;
mod snapshot;

pub use command::{Command, LinkPriority, TickSpeed, WorldCommand};
pub use content::{
    load_defs, Amount, Berths, BuildingDef, ComponentDef, ComponentKind, Control, CountryDef, Defs,
    DefsError, EconomyDef, FreightRules, GoodDef, HarvestRules, IndustryRules, InterestGroupDef,
    LaborRules, LinkDef, LinkModeDef, MarketRules, MethodDef, NodeDef, PopulationRules,
    ProfessionDef, Scenario, Site, Staff, StartBuilding, StartPop, StateRules, Support, TechBranch,
    TechDef,
};
pub use date::{Date, NoSuchDate};
pub use explain::{Cause, Term};
pub use id::{
    BuildingId, BuildingTypeId, ComponentId, CountryId, DesignId, FormationId, FrontId, GoodId, Id,
    IdVec, IgId, LinkId, LinkModeId, MethodId, NodeId, PopId, ProfessionId, TechId, TreatyId,
};
pub use snapshot::{Interrupt, LogEntry, Snapshot};
