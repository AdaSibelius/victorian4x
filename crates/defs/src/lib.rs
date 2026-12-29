//! Shared contracts, schemas, and typed IDs for Iron Ledger.

mod command;
mod content;
mod date;
mod design;
mod diplomacy;
mod explain;
mod history;
mod id;
mod livelihood;
mod measure;
mod snapshot;

pub use command::{Command, LinkPriority, TickSpeed, Work, WorldCommand};
pub use content::{
    load_defs, AdministrationRules, AiDef, Amount, ArmamentRules, ArmyRules, Berths, BudgetRules,
    BuildingDef, BuildingRules, CampaignRules, ColonialPlans, ColonizationRules, ComponentDef,
    ComponentKind, Control, CountryDef, Defs, DefsError, DiplomacyDef, EconomyDef, EmigrationRules,
    FreightRules, FrontRules, GoodDef, GovernanceDef, HarvestRules, IndustryPlans, IndustryRules,
    InterestGroupDef, LaborRules, LandRules, LawDef, LawEffect, LawKind, LawSet, LinkDef,
    LinkModeDef, LivelihoodDef, MarketRules, MethodDef, MilitaryDef, NoSuchCountry, NodeDef,
    OfficialRules, OwnerRules, PactRules, PactTerms, PeaceRules, PerThousand, PlayRules,
    PoliticsRules, PopulationRules, ProfessionDef, RecoveryRules, RelationRules, ResearchRules,
    ResearchShares, RetrainingRules, Scenario, School, SeaRules, ServiceRules, ShipRules, Site,
    SlaveryRules, SoldierRules, Staff, Stance, StartBuilding, StartPop, StateRules,
    StatecraftRules, SupplyRules, Support, TariffInterest, TechBonus, TechBranch, TechDef,
    TransportRules, Yard,
};
pub use date::{Date, NoSuchDate};
pub use design::{Arm, DesignStat, Part, Parts};
pub use diplomacy::{Demand, Demands, Mission, Pact, TreatyPhase, TreatyTerms, WarPhase};
pub use explain::{Cause, Term};
pub use history::{History, Week};
pub use id::{
    BuildingId, BuildingTypeId, ComponentId, CountryId, DesignId, FormationId, FrontId, GoodId, Id,
    IdVec, IgId, LawId, LinkId, LinkModeId, MethodId, NodeId, PopId, ProfessionId, ProjectId,
    TechId, TreatyId, WarId,
};
pub use livelihood::Livelihood;
pub use measure::{Figure, Measure, Posting};
pub use snapshot::{
    BuildingRow, DesignRow, FormationRow, FrontRow, Interrupt, LogEntry, MarketRow, PopRow,
    ProjectRow, ResearchRow, SideRow, Snapshot, TreatyRow, VoyageRow, WarRow, YardOrderRow,
};
