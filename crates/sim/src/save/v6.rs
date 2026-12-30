//! Version 6 (M7): fleets and armies that nobody fights, and countries without treaties.
//! Types whose shape has not changed since are used as they are; whoever changes one must copy the
//! old shape here first.

use std::collections::BTreeMap;
use std::sync::Arc;

use defs::{
    BuildingDef, BuildingId, BuildingTypeId, ComponentDef, ComponentId, CountryId, Date, Defs,
    DesignId, FormationId, GoodDef, GoodId, IdVec, IgId, InterestGroupDef, LinkModeDef, LinkModeId,
    LogEntry, MethodDef, MethodId, MilitaryDef, NodeId, ProfessionDef, ProfessionId, TechId,
};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;

use super::v10::EconomyDefV10;
use super::v12::TechDefV12;
use super::v13::DiplomacyDefV13;
use super::v7::DefsV7;
use super::v8::{CountriesV8, NodesV8, PopsV8, ScenarioV8};
use super::v9::GovernanceDefV9;
use crate::state::{
    no_goods, Buildings, Companies, Designs, Diplomacy, Forces, Formations, Goods, Links,
    LoggedCommand, Shipment, State, SupplyDay, UnitOrder, Voyage,
};
use crate::World;

#[derive(Deserialize)]
pub(super) struct ContentsV6 {
    defs: DefsV6,
    state: StateV6,
}

#[derive(Deserialize)]
pub(super) struct DefsV6 {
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
    pub(super) military: MilitaryDef,
}

#[derive(Deserialize)]
struct StateV6 {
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
    forces: ForcesV6,
}

#[derive(Deserialize)]
struct ForcesV6 {
    designs: Designs,
    yards: BTreeMap<BuildingId, Vec<UnitOrder>>,
    formations: FormationsV6,
}

#[derive(Deserialize)]
struct FormationsV6 {
    country: IdVec<FormationId, CountryId>,
    design: IdVec<FormationId, DesignId>,
    count: IdVec<FormationId, u16>,
    node: IdVec<FormationId, NodeId>,
    voyage: IdVec<FormationId, Option<Voyage>>,
    stores: IdVec<FormationId, Goods>,
    readiness: IdVec<FormationId, f64>,
    last_day: IdVec<FormationId, Option<SupplyDay>>,
}

impl ContentsV6 {
    pub(super) fn migrate(self) -> World {
        let (defs, old) = (self.defs.migrate(), self.state);
        let forces = old.forces.migrate(&defs);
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
            forces,
            diplomacy: Diplomacy::default(),
            companies: Companies::default(),
        };
        World {
            defs: Arc::new(defs),
            state,
        }
    }
}

impl ForcesV6 {
    /// Every formation is at full strength and has nothing to do.
    fn migrate(self, defs: &Defs) -> Forces {
        let old = self.formations;
        let each = || old.country.iter();
        let formations = Formations {
            strength: each().map(|_| 1.0).collect(),
            refit: each().map(|_| no_goods(defs)).collect(),
            mission: each().map(|_| None).collect(),
            country: old.country,
            design: old.design,
            count: old.count,
            node: old.node,
            voyage: old.voyage,
            stores: old.stores,
            readiness: old.readiness,
            last_day: old.last_day,
        };
        Forces {
            designs: self.designs,
            yards: self.yards,
            formations,
        }
    }
}

impl DefsV6 {
    /// The campaign goes on with the built-in rules of diplomacy.
    pub(super) fn migrate(self) -> Defs {
        let defs = DefsV7 {
            diplomacy: DiplomacyDefV13::standard(),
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
            military: self.military,
        };
        defs.migrate()
    }
}
