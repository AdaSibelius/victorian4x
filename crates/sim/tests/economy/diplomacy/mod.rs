//! Treaties, wars, and what they do to trade, observed through a running world.

mod access;
mod blocs;
mod conferences;
mod crises;
mod enslaved;
mod fronts;
mod gate;
mod navy;
mod occupation;
mod peace;
mod plays;
mod ports;
mod pressure;
mod rivals;
mod sound;
mod treaties;

use defs::{
    BuildingId, ComponentId, Control, CountryDef, CountryId, Defs, Demand, Demands, DesignId,
    FormationId, FrontId, LinkDef, LinkId, LinkModeId, Mission, NodeId, Pact, Part, Parts,
    StartBuilding, StartPop, TechId, TreatyId, WarId, WorldCommand,
};
use sim::{TreatyPhase, TreatyTerms, WarPhase, World};

use crate::common::{run, BRITAIN};
use crate::explain::assert_explained;
use crate::setup::*;

const FRANCE: CountryId = CountryId(1);
const PRUSSIA: CountryId = CountryId(2);
const PARIS: NodeId = NodeId(2);
const CAPE: NodeId = NodeId(3);
const CHANNEL: LinkId = LinkId(1);
const WAR: WarId = WarId(0);

/// The designs that both sides of [`theater`] save, in this order.
const SHIP: usize = 0;
pub const ARMY: usize = 1;

fn submit(world: &mut World, command: WorldCommand) {
    assert_eq!(world.submit(command), Ok(()), "{command:?}");
}

/// Submit a command and let the next tick apply it.
fn order(world: &mut World, command: WorldCommand) {
    submit(world, command);
    run(world, 1);
}

/// Britain in London, France in Paris and Wigan, and Prussia at the Cape. A road joins London and
/// Wigan, and a sea lane joins London and Paris, 450 km away. All have ports. Yards need a day for
/// any order and no materials, and forces need no supplies, unless `change` says otherwise.
pub fn theater(change: impl FnOnce(&mut Defs)) -> World {
    let mut world = world(|defs| {
        let hot_blast = TechId(0);
        for country in defs.scenario.countries.iter_mut() {
            country.techs.push(hot_blast);
        }
        defs.scenario.countries.push(CountryDef {
            key: "prussia".into(),
            name: "Prussia".into(),
            capital: CAPE,
            treasury: 1e6,
            techs: Vec::new(),
            laws: Vec::new(),
            rates: Vec::new(),
            debts: Vec::new(),
            weekly: None,
        });
        defs.scenario.nodes[WIGAN].control = Control::Country(FRANCE);
        defs.scenario.nodes[CAPE].control = Control::Country(PRUSSIA);
        for (node, building, method) in [
            (LONDON, COAL_MINE, HAND_MINING),
            (LONDON, IRONWORKS, SMELTING),
            (PARIS, IRONWORKS, SMELTING),
            (CAPE, COAL_MINE, HAND_MINING),
        ] {
            defs.scenario.buildings.push(StartBuilding {
                node,
                building,
                method,
                level: 1,
            });
        }
        for (node, profession) in [(LONDON, LABORERS), (PARIS, CLERKS)] {
            defs.scenario.pops.push(StartPop {
                node,
                profession,
                size: 20_000,
                enslaved: false,
            });
        }
        for component in defs.components.iter_mut() {
            component.cost.clear();
        }
        for yard in &mut defs.military.yards {
            yard.work_per_level = 1e6;
        }
        defs.military.ships.fuel = None;
        defs.military.ships.supplies.clear();
        defs.military.armies.supplies.clear();
        change(defs);
    });
    for country in [BRITAIN, FRANCE] {
        for parts in [ship(), army()] {
            submit(&mut world, WorldCommand::SaveDesign { country, parts });
        }
    }
    weeks(&mut world, 1);
    world
}

fn parts(list: &[(u16, u16)]) -> Parts {
    let list: Vec<Part> = list
        .iter()
        .map(|&(component, count)| Part {
            component: ComponentId(component),
            count,
        })
        .collect();
    Parts::new(&list).expect("they are few")
}

/// Ten guns of firepower 2, and a belt of 4 points.
fn ship() -> Parts {
    parts(&[(0, 1), (1, 1), (2, 1), (3, 10), (4, 1)])
}

/// 1,000 soldiers with a firepower of 1.
fn army() -> Parts {
    parts(&[(5, 1)])
}

const IRONWORKS: defs::BuildingTypeId = defs::BuildingTypeId(1);

/// Order `count` units at the capital of Britain or France, and wait until they are ready.
pub fn raise(world: &mut World, country: CountryId, design: usize, count: u16) -> FormationId {
    let capital = world.defs().scenario.countries[country].capital;
    let kind = [IRONWORKS, COAL_MINE][design];
    let state = world.state();
    let building = state.buildings.node.ids().find(|id| {
        state.buildings.node[*id] == capital && state.buildings.building_type[*id] == kind
    });
    let mut designs = state.forces.designs.country.ids();
    let design = designs.find(|id| {
        let designs = &state.forces.designs;
        designs.country[*id] == country && designs.parts[*id] == [ship(), army()][design]
    });
    let units = WorldCommand::OrderUnits {
        country,
        building: building.expect("both capitals have yards"),
        design: design.expect("both countries saved their designs"),
        count,
    };
    let before = state.forces.formations.node.len();
    order(world, units);
    let formations = &world.state().forces.formations;
    assert_eq!(formations.node.len(), before + 1);
    formations.node.ids().last().expect("it was just finished")
}

fn demands(list: &[Demand]) -> Demands {
    Demands::new(list).expect("they are few")
}

/// A call for help, answered with a demand or without.
fn join(country: CountryId, with: CountryId, demand: Option<Demand>) -> WorldCommand {
    WorldCommand::JoinSide {
        country,
        war: WAR,
        with,
        demand,
    }
}

/// Britain demands `list` of France, and goes to war at once.
fn war_for(world: &mut World, list: &[Demand]) {
    let country = BRITAIN;
    order(
        world,
        WorldCommand::StartPlay {
            country,
            target: FRANCE,
            demands: demands(list),
        },
    );
    order(world, WorldCommand::DeclareWar { country, war: WAR });
    assert!(at_war(world));
}

fn at_war(world: &World) -> bool {
    let phase = world.state().diplomacy.wars[WAR].phase;
    matches!(phase, WarPhase::Fought { .. })
}

/// The open front with this node at one end.
fn front_at(world: &World, node: NodeId) -> FrontId {
    let fronts = &world.state().diplomacy.fronts;
    let mut ids = fronts.ids();
    let found = ids.find(|id| fronts[*id].open && fronts[*id].ends.contains(&node));
    found.expect("there is a front")
}

fn assign(country: CountryId, formation: FormationId, mission: Mission) -> WorldCommand {
    WorldCommand::SetMission {
        country,
        formation,
        mission: Some(mission),
    }
}

fn send(country: CountryId, formation: FormationId, node: NodeId) -> WorldCommand {
    WorldCommand::MoveFormation {
        country,
        formation,
        node,
    }
}

/// Offer a pact and have it signed.
fn sign(world: &mut World, country: CountryId, partner: CountryId, pact: Pact) -> TreatyId {
    order(
        world,
        WorldCommand::ProposePact {
            country,
            partner,
            pact,
        },
    );
    let treaty = world.state().diplomacy.treaties.ids().last();
    let treaty = treaty.expect("it was just proposed");
    let answer = WorldCommand::AnswerPact {
        country: partner,
        treaty,
        accept: true,
    };
    order(world, answer);
    assert!(world.state().diplomacy.treaties[treaty].is_in_force());
    treaty
}

fn building_of(world: &World, node: NodeId, kind: defs::BuildingTypeId) -> BuildingId {
    let buildings = &world.state().buildings;
    let mut ids = buildings.node.ids();
    let found = ids.find(|id| buildings.node[*id] == node && buildings.building_type[*id] == kind);
    found.expect("the building stands there")
}
