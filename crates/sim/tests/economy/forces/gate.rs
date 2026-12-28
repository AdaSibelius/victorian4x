//! Gate #5, part 2, in the real scenario: research unlocks a component, and the ship that uses it
//! is built from iron and machinery that came by freight.

use defs::{CountryId, DesignStat, GoodId};
use sim::{explain_design, CommandRejection};

use super::*;

const FRANCE: CountryId = CountryId(1);

/// The real scenario, in which steam turbines are cheap and France lacks nothing else for them.
/// Without `trade`, no link can carry anything.
fn french_defs(trade: bool) -> (Defs, TechId) {
    let mut defs = scenario_defs();
    let turbines = defs
        .techs
        .ids()
        .find(|id| defs.techs[*id].key == "steam_turbines");
    let turbines = turbines.expect("turbines are in techs.ron");
    let needed = defs.techs[turbines].requires.clone();
    let known = &mut defs.scenario.countries[FRANCE].techs;
    known.extend(needed);
    known.sort_unstable();
    known.dedup();
    defs.techs[turbines].cost = 3.0;
    if !trade {
        for mode in defs.link_modes.iter_mut() {
            mode.capacity_per_level = 1e-9;
        }
    }
    (defs, turbines)
}

/// Research turbines, design a ship around one, and order it at Le Havre.
fn order_turbine_ship(trade: bool, seed: u64) -> (World, Parts, BuildingId) {
    let (defs, turbines) = french_defs(trade);
    let mut world = World::new(defs.into(), seed);
    let defs = world.defs().clone();
    let country = FRANCE;
    let component = |key: &str| {
        let mut ids = defs.components.ids();
        ids.find(|id| defs.components[*id].key == key)
            .expect("the component is in components.ron")
    };
    let ship = parts(&[
        (component("wooden_frigate_hull"), 1),
        (component("steam_turbine"), 1),
        (component("small_coal_bunker"), 2),
        (component("long_32_pounder"), 10),
    ]);
    let save = WorldCommand::SaveDesign {
        country,
        parts: ship,
    };
    let locked = Err(CommandRejection::MissingTech(turbines));
    assert_eq!(world.submit(save), locked);
    let study = WorldCommand::SetResearch {
        country,
        tech: turbines,
    };
    submit(&mut world, study);
    let mut waited = 0;
    while world.submit(save) == locked {
        run(&mut world, 7);
        waited += 1;
        assert!(waited < 10, "France never learned to make turbines");
    }
    assert!(waited > 0, "turbines took no research");
    run(&mut world, 1);

    let state = world.state();
    let yard = state.buildings.node.ids().find(|id| {
        let key = &defs.buildings[state.buildings.building_type[*id]].key;
        key == "shipyard" && state.nodes.owner[state.buildings.node[*id]] == Some(country)
    });
    let yard = yard.expect("France has a shipyard at Le Havre");
    let build = WorldCommand::OrderUnits {
        country,
        building: yard,
        design: DesignId(0),
        count: 1,
    };
    submit(&mut world, build);
    (world, ship, yard)
}

/// Units of a good that shipments brought to a node today.
fn landed_today(world: &World, node: NodeId, good: GoodId) -> f64 {
    let state = world.state();
    let shipments = state.shipments.iter();
    let landed = shipments.filter(|s| s.to == node && s.good == good);
    landed
        .filter(|s| s.arrives == state.days_elapsed)
        .map(|s| s.amount())
        .sum()
}

#[test]
fn a_researched_turbine_goes_into_a_ship_built_from_goods_that_came_by_freight() {
    for seed in 0..20 {
        let (mut world, ship, yard) = order_turbine_ship(true, seed);
        let defs = world.defs().clone();
        let good = |key: &str| {
            let mut ids = defs.goods.ids();
            ids.find(|id| defs.goods[*id].key == key)
                .expect("the good is in goods.ron")
        };
        let metals = [good("iron"), good("machinery")];
        let le_havre = world.state().buildings.node[yard];
        // Nobody at Le Havre makes either, so every unit has to arrive.
        let buildings = &world.state().buildings;
        for building in buildings
            .node
            .ids()
            .filter(|b| buildings.node[*b] == le_havre)
        {
            let outputs = &defs.methods[buildings.method[building]].outputs;
            assert!(outputs.iter().all(|output| !metals.contains(&output.good)));
        }
        let (mut landed, mut at_yard) = ([0.0; 2], [0.0; 2]);
        let mut days = 0;
        while world.state().forces.formations.node.is_empty() {
            world.tick_day();
            days += 1;
            assert!(days < 1500, "seed {seed}: the ship was never finished");
            for (at, metal) in metals.into_iter().enumerate() {
                landed[at] += landed_today(&world, le_havre, metal);
                let queue = &world.state().forces.yards[&yard];
                if let Some(order) = queue.first() {
                    at_yard[at] = order.delivered[metal];
                }
            }
        }
        for (at, metal) in metals.into_iter().enumerate() {
            let cost = explain_design(&defs, &ship, DesignStat::Cost(metal), None);
            assert!(cost >= 32.0, "the ship is made of iron and machinery");
            assert_close(at_yard[at], cost);
            assert!(landed[at] >= cost, "seed {seed}: {} landed", landed[at]);
        }
        let formations = &world.state().forces.formations;
        assert_eq!(formations.country[FIRST], FRANCE);
        assert_eq!(formations.node[FIRST], le_havre);
    }
}

#[test]
fn without_freight_the_same_ship_is_never_built() {
    let (mut world, _, yard) = order_turbine_ship(false, 42);
    run(&mut world, 1500);
    let order = &world.state().forces.yards[&yard][0];
    assert_eq!(order.work, 0.0);
    assert!(world.state().forces.formations.node.is_empty());
}
