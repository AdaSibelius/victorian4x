//! Shared contracts, schemas, and typed IDs for Iron Ledger.

mod command;
mod content;
mod date;
mod design;
mod explain;
mod history;
mod id;
mod measure;
mod snapshot;

pub use command::{Command, LinkPriority, TickSpeed, Work, WorldCommand};
pub use content::{
    load_defs, AdministrationRules, Amount, ArmyRules, Berths, BuildingDef, ColonizationRules,
    ComponentDef, ComponentKind, Control, CountryDef, Defs, DefsError, EconomyDef, FreightRules,
    GoodDef, GovernanceDef, HarvestRules, IndustryRules, InterestGroupDef, LaborRules, LawDef,
    LawEffect, LawKind, LawSet, LinkDef, LinkModeDef, MarketRules, MethodDef, MilitaryDef, NodeDef,
    PerThousand, PoliticsRules, PopulationRules, ProfessionDef, ResearchRules, ResearchShares,
    Scenario, School, ShipRules, Site, Staff, Stance, StartBuilding, StartPop, StateRules,
    SupplyRules, Support, TariffInterest, TechBonus, TechBranch, TechDef, Yard,
};
pub use date::{Date, NoSuchDate};
pub use design::{Arm, DesignStat, Part, Parts};
pub use explain::{Cause, Term};
pub use history::{History, Week};
pub use id::{
    BuildingId, BuildingTypeId, ComponentId, CountryId, DesignId, FormationId, FrontId, GoodId, Id,
    IdVec, IgId, LawId, LinkId, LinkModeId, MethodId, NodeId, PopId, ProfessionId, ProjectId,
    TechId, TreatyId,
};
pub use measure::{Figure, Measure, Posting};
pub use snapshot::{
    BuildingRow, DesignRow, FormationRow, Interrupt, LogEntry, MarketRow, PopRow, ProjectRow,
    ResearchRow, Snapshot, VoyageRow, YardOrderRow,
};
