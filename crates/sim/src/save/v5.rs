//! Version 5 (M6): governments without fleets and armies. Types whose shape has not changed since
//! are used as they are; whoever changes one must copy the old shape here first.

use std::sync::Arc;

use defs::{
    BuildingDef, BuildingTypeId, ComponentDef, ComponentId, Date, Defs, GoodDef, GoodId, IdVec,
    IgId, InterestGroupDef, LinkModeDef, LinkModeId, LogEntry, MethodDef, MethodId, MilitaryDef,
    ProfessionDef, ProfessionId, TechId,
};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;

use super::v10::EconomyDefV10;
use super::v12::TechDefV12;
use super::v6::DefsV6;
use super::v8::{CountriesV8, NodesV8, PopsV8, ScenarioV8};
use super::v9::GovernanceDefV9;
use crate::state::{
    Buildings, Companies, Diplomacy, Forces, Links, LoggedCommand, Shipment, State,
};
use crate::World;

#[derive(Deserialize)]
pub(super) struct ContentsV5 {
    defs: DefsV5,
    state: StateV5,
}

#[derive(Deserialize)]
pub(super) struct DefsV5 {
    pub(super) goods: IdVec<GoodId, GoodDef>,
    pub(super) buildings: IdVec<BuildingTypeId, BuildingDef>,
    pub(super) methods: IdVec<MethodId, MethodDef>,
    pub(super) techs: IdVec<TechId, TechDefV12>,
    pub(super) components: IdVec<ComponentId, ComponentDef>,
    pub(super) link_modes: IdVec<LinkModeId, LinkModeDef>,
    pub(super) professions: IdVec<ProfessionId, ProfessionDef>,
    pub(super) interest_groups: IdVec<IgId, InterestGroupDef>,
    pub(super) scenario: ScenarioV8,
    pub(super) economy: EconomyDefV10,
    pub(super) governance: GovernanceDefV9,
}

#[derive(Deserialize)]
struct StateV5 {
    date: Date,
    days_elapsed: u64,
    seed: u64,
    rng: ChaCha8Rng,
    log: Arc<Vec<LogEntry>>,
    commands: Vec<LoggedCommand>,
    countries: CountriesV8,
    nodes: NodesV8,
    links: Links,
    shipments: Vec<Shipment>,
    buildings: Buildings,
    pops: PopsV8,
}

impl ContentsV5 {
    pub(super) fn migrate(self) -> World {
        let (defs, old) = (self.defs.migrate(), self.state);
        let state = State {
            date: old.date,
            days_elapsed: old.days_elapsed,
            seed: old.seed,
            rng: old.rng,
            log: old.log,
            commands: old.commands,
            countries: old.countries.migrate(&defs),
            nodes: old.nodes.migrate(&defs),
            links: old.links,
            shipments: old.shipments.into(),
            buildings: old.buildings,
            pops: old.pops.migrate(),
            forces: Forces::default(),
            diplomacy: Diplomacy::default(),
            companies: Companies::default(),
        };
        World {
            defs: Arc::new(defs),
            state,
        }
    }
}

impl DefsV5 {
    /// The campaign goes on with the built-in military rules.
    pub(super) fn migrate(self) -> Defs {
        let defs = DefsV6 {
            military: MilitaryDef::standard(&self.goods, &self.buildings),
            goods: self.goods,
            buildings: self.buildings,
            methods: self.methods,
            techs: self.techs,
            components: self.components,
            link_modes: self.link_modes,
            professions: self.professions,
            interest_groups: self.interest_groups,
            scenario: self.scenario,
            economy: self.economy,
            governance: self.governance,
        };
        defs.migrate()
    }
}
