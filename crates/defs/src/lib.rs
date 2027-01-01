//! Shared contracts, schemas, and typed IDs for Iron Ledger.

mod command;
mod content;
mod crisis;
mod date;
mod design;
mod diplomacy;
mod downsample;
mod explain;
mod figures;
mod history;
mod id;
mod keys;
mod livelihood;
mod measure;
mod news;
mod posting;
mod rate;
mod snapshot;

pub use command::{Command, LinkPriority, TickSpeed, Work, WorldCommand};
pub use content::{
    load_defs, AdministrationRules, AiDef, Amount, ArmamentRules, ArmyRules, AutomationRules,
    BankRules, Berths, BlocRules, BondRules, BudgetDef, BuildingDef, BuildingRules, CampaignRules,
    CarriedMode, CarrierRules, CharterPlans, CharterRules, ColonialPlans, ColonizationRules,
    CompaniesDef, CompanyPlans, ComponentDef, ComponentKind, Control, CountryDef, Creditor,
    CrisisPlans, CrisisRules, Defs, DefsError, DiplomacyDef, EconomyDef, EmigrationRules,
    FoundingRules, FreightRules, FrontRules, GoodDef, GovernanceDef, GrowthRules, HarvestRules,
    IndustryDef, IndustryPlans, IndustryRules, InterestGroupDef, LaborRules, LandRules, LawDef,
    LawEffect, LawKind, LawSet, LinkDef, LinkModeDef, LivelihoodDef, MarketRules, MethodDef,
    MilitaryDef, MonopolyRules, NoSuchCountry, NodeDef, OfficialRules, OwnerRules, PactRules,
    PactTerms, PeaceRules, PerThousand, PlayRules, PoliticsRules, PopulationRules, PressureRules,
    ProfessionDef, RateRules, RateSteps, RecoveryRules, ReformPlans, RelationRules, ResearchRules,
    ResearchShares, ReserveRules, RetrainingRules, Scenario, School, SchoolRules, SeaRules,
    ServiceRules, ShipRules, Site, SlaveryRules, SoldierRules, Staff, Stance, StartBuilding,
    StartForce, StartPop, StatecraftRules, SubsidyPlans, SupplyRules, Support, TariffInterest,
    TechBonus, TechBranch, TechDef, TransportRules, WeeklyBudget, Yard,
};
pub use crisis::CrisisMeasure;
pub use date::{Date, NoSuchDate};
pub use design::{Arm, DesignFlaw, DesignStat, Part, Parts};
pub use diplomacy::{
    Bargain, Claim, Demand, Demands, Mission, Pact, TreatyPhase, TreatyTerms, WarPhase,
};
pub use downsample::Downsample;
pub use explain::{Cause, Concert, Corporate, Term};
pub use figures::{Batch, Figure, Figures};
pub use history::{History, Quarter, Week};
pub use id::{
    BuildingId, BuildingTypeId, CompanyId, ComponentId, CountryId, DesignId, FormationId, FrontId,
    GoodId, Id, IdVec, IgId, IndustryId, LawId, LinkId, LinkModeId, MethodId, NodeId, PopId,
    ProfessionId, ProjectId, TechId, TreatyId, WarId,
};
pub use livelihood::Livelihood;
pub use measure::Measure;
pub use news::{Interrupt, LogEntry};
pub use posting::Posting;
pub use rate::{Rate, Rates};
pub use snapshot::{
    BuildingRow, CompanyRow, DesignRow, FormationRow, FrontRow, LinkRow, MarketRow, PopRow,
    ProjectRow, ResearchRow, SideRow, Snapshot, TreatyRow, VoyageRow, WarRow, YardOrderRow,
};
