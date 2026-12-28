//! Shared contracts, schemas, and typed IDs for Iron Ledger.

mod command;
mod content;
mod date;
mod id;
mod snapshot;

pub use command::{Command, TickSpeed, WorldCommand};
pub use content::{
    load_defs, Amount, BuildingDef, ComponentDef, ComponentKind, Control, CountryDef, Defs,
    DefsError, GoodDef, InterestGroupDef, LinkDef, LinkModeDef, MethodDef, NodeDef, ProfessionDef,
    Scenario, Site, Staff, StartBuilding, StartPop, Support, TechBranch, TechDef,
};
pub use date::{Date, NoSuchDate};
pub use id::{
    BuildingId, BuildingTypeId, ComponentId, CountryId, DesignId, FormationId, FrontId, GoodId, Id,
    IdVec, IgId, LinkId, LinkModeId, MethodId, NodeId, PopId, ProfessionId, TechId, TreatyId,
};
pub use snapshot::{Interrupt, LogEntry, Snapshot};
