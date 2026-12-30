//! Version 1 (M1): a world without an economy.

use std::collections::BTreeSet;
use std::sync::Arc;

use defs::{
    BuildingDef, BuildingId, BuildingTypeId, ComponentDef, ComponentId, CountryId, Date, Defs,
    GoodDef, GoodId, IdVec, IgId, InterestGroupDef, LinkModeDef, LinkModeId, LogEntry, MethodDef,
    MethodId, NodeId, PopId, ProfessionDef, ProfessionId, TechId,
};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;

use super::revive;
use super::v10::EconomyDefV10;
use super::v12::TechDefV12;
use super::v2::LinksV2;
use super::v4::DefsV4;
use super::v8::ScenarioV8;
use crate::state::{
    Buildings, Companies, Countries, Diplomacy, Forces, Links, LoggedCommand, Nodes, Pops,
    Shipments, State,
};
use crate::World;

#[derive(Deserialize)]
pub(super) struct ContentsV1 {
    defs: DefsV1,
    state: StateV1,
}

#[derive(Deserialize)]
struct DefsV1 {
    goods: IdVec<GoodId, GoodDef>,
    buildings: IdVec<BuildingTypeId, BuildingDef>,
    methods: IdVec<MethodId, MethodDef>,
    techs: IdVec<TechId, TechDefV12>,
    components: IdVec<ComponentId, ComponentDef>,
    link_modes: IdVec<LinkModeId, LinkModeDef>,
    professions: IdVec<ProfessionId, ProfessionDef>,
    interest_groups: IdVec<IgId, InterestGroupDef>,
    scenario: ScenarioV8,
}

#[derive(Deserialize)]
struct StateV1 {
    date: Date,
    days_elapsed: u64,
    seed: u64,
    rng: ChaCha8Rng,
    log: Arc<Vec<LogEntry>>,
    commands: Vec<LoggedCommand>,
    countries: CountriesV1,
    nodes: NodesV1,
    links: LinksV2,
    buildings: BuildingsV1,
    pops: PopsV1,
}

#[derive(Deserialize)]
struct CountriesV1 {
    treasury: IdVec<CountryId, f64>,
    techs: IdVec<CountryId, BTreeSet<TechId>>,
    research: IdVec<CountryId, Option<TechId>>,
}

#[derive(Deserialize)]
struct NodesV1 {
    owner: IdVec<NodeId, Option<CountryId>>,
}

#[derive(Deserialize)]
struct BuildingsV1 {
    node: IdVec<BuildingId, NodeId>,
    building_type: IdVec<BuildingId, BuildingTypeId>,
    method: IdVec<BuildingId, MethodId>,
    level: IdVec<BuildingId, u32>,
}

#[derive(Deserialize)]
struct PopsV1 {
    node: IdVec<PopId, NodeId>,
    profession: IdVec<PopId, ProfessionId>,
    size: IdVec<PopId, f64>,
}

impl ContentsV1 {
    /// The economy starts on the day the save was made, the way it starts in a new campaign.
    pub(super) fn migrate(self) -> World {
        let defs = self.defs.migrate();
        let old = self.state;
        let mut buildings = Buildings::default();
        for id in old.buildings.node.ids() {
            buildings.add_running(
                &defs,
                old.buildings.node[id],
                old.buildings.building_type[id],
                old.buildings.method[id],
                old.buildings.level[id],
            );
        }
        let mut pops = Pops::default();
        for id in old.pops.node.ids() {
            pops.add_settled(
                &defs,
                old.pops.node[id],
                old.pops.profession[id],
                old.pops.size[id],
            );
        }
        let state = State {
            date: old.date,
            days_elapsed: old.days_elapsed,
            seed: old.seed,
            rng: old.rng,
            log: old.log,
            commands: old.commands,
            countries: Countries::new(
                &defs,
                old.countries.treasury,
                old.countries.techs,
                old.countries.research,
            ),
            nodes: Nodes::new(&defs, old.nodes.owner),
            links: Links::new(old.links.level),
            shipments: Shipments::default(),
            buildings,
            pops,
            forces: Forces::default(),
            diplomacy: Diplomacy::default(),
            companies: Companies::default(),
        };
        revive(defs, state)
    }
}

impl DefsV1 {
    fn migrate(self) -> Defs {
        let defs = DefsV4 {
            economy: EconomyDefV10::standard(&self.goods, &self.professions, &self.buildings),
            goods: self.goods,
            buildings: self.buildings,
            methods: self.methods,
            techs: self.techs,
            components: self.components,
            link_modes: self.link_modes,
            professions: self.professions,
            interest_groups: self.interest_groups,
            scenario: self.scenario,
        };
        defs.migrate()
    }
}
