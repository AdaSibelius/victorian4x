//! Projection and balance checks for designs, yard queues, and fleets/armies.

use std::path::Path;
use std::sync::Arc;

use defs::{
    load_defs, BuildingId, ComponentId, CountryId, Defs, DesignId, DesignStat, FormationId,
    Measure, Part, Parts, TickSpeed, WorldCommand,
};
use runner::Projector;
use sim::World;

const BRITAIN: CountryId = CountryId(0);
const FRANCE: CountryId = CountryId(1);
const PRUSSIA: CountryId = CountryId(2);

/// Every country gets its orders from the tests.
fn scenario() -> Arc<Defs> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/north_atlantic");
    let mut defs = load_defs(&dir).expect("data/ is valid");
    defs.ai.enabled = false;
    Arc::new(defs)
}

fn component(defs: &Defs, key: &str) -> ComponentId {
    defs.components
        .ids()
        .find(|id| defs.components[*id].key == key)
        .unwrap_or_else(|| panic!("component {key} exists"))
}

fn building_at(world: &World, node_key: &str, building_key: &str) -> BuildingId {
    let (state, defs) = (world.state(), world.defs());
    state
        .buildings
        .node
        .ids()
        .find(|id| {
            defs.scenario.nodes[state.buildings.node[*id]].key == node_key
                && defs.buildings[state.buildings.building_type[*id]].key == building_key
        })
        .unwrap_or_else(|| panic!("{building_key} at {node_key}"))
}

fn sailing_frigate(defs: &Defs) -> Parts {
    Parts::new(&[
        Part {
            component: component(defs, "wooden_frigate_hull"),
            count: 1,
        },
        Part {
            component: component(defs, "full_sail_rig"),
            count: 1,
        },
        Part {
            component: component(defs, "oak_bulwarks"),
            count: 1,
        },
        Part {
            component: component(defs, "long_32_pounder"),
            count: 8,
        },
    ])
    .expect("valid parts")
}

fn line_army(defs: &Defs) -> Parts {
    Parts::new(&[
        Part {
            component: component(defs, "line_infantry"),
            count: 2,
        },
        Part {
            component: component(defs, "field_battery"),
            count: 1,
        },
    ])
    .expect("valid parts")
}

#[test]
fn snapshot_projects_designs_unlocked_components_yard_orders_and_formations() {
    let defs = scenario();
    let mut world = World::new(defs.clone(), 42);
    let mut projector = Projector::default();

    let snap0 = projector.snapshot(&world, TickSpeed::Pause, None);
    assert!(snap0.unlocked_components[BRITAIN].contains(&component(&defs, "wooden_frigate_hull")));
    assert!(snap0.unlocked_components[BRITAIN].contains(&component(&defs, "side_lever_engine")));
    assert!(!snap0.unlocked_components[BRITAIN].contains(&component(&defs, "steam_turbine")));
    assert!(!snap0
        .figures
        .value(Measure::NationalReadiness(BRITAIN))
        .is_some());

    let frigate = sailing_frigate(&defs);
    world
        .submit(WorldCommand::SaveDesign {
            country: BRITAIN,
            parts: frigate,
        })
        .unwrap();
    world.tick_day();
    projector.day_passed(&world);

    let liverpool_yard = building_at(&world, "liverpool", "shipyard");
    world
        .submit(WorldCommand::OrderUnits {
            country: BRITAIN,
            building: liverpool_yard,
            design: DesignId(0),
            count: 1,
        })
        .unwrap();
    world.tick_day();
    projector.day_passed(&world);

    let snap_queued = projector.snapshot(&world, TickSpeed::Pause, None);
    assert_eq!(snap_queued.designs.len(), 1);
    assert_eq!(snap_queued.yard_orders.len(), 1);
    let order = snap_queued.yard_orders[0];
    assert_eq!(order.building, liverpool_yard);
    assert!(snap_queued
        .figures
        .value(Measure::Progress(order.id))
        .is_some());
    assert!(snap_queued
        .figures
        .value(Measure::Materials(order.id))
        .is_some());
    assert!(snap_queued
        .figures
        .value(Measure::YardWork(liverpool_yard))
        .is_some());
    assert!(snap_queued
        .figures
        .value(Measure::DesignStat(DesignId(0), DesignStat::Displacement))
        .is_some());

    // Run until the frigate commissions (or fail if it stalls).
    let mut days = 0;
    while world.state().forces.formations.node.is_empty() {
        world.tick_day();
        projector.day_passed(&world);
        days += 1;
        assert!(
            days < 900,
            "Liverpool sailing frigate did not finish in 900 days"
        );
    }
    for _ in 0..14 {
        world.tick_day();
        projector.day_passed(&world);
    }
    let snap_done = projector.snapshot(&world, TickSpeed::Pause, None);
    assert_eq!(snap_done.formations.len(), 1);
    let fleet = FormationId(0);
    assert!(snap_done.figures.value(Measure::Readiness(fleet)).is_some());
    assert!(snap_done.figures.value(Measure::Range(fleet)).is_some());
    assert!(snap_done
        .figures
        .value(Measure::NationalReadiness(BRITAIN))
        .is_some());

    // Every military figure sums to its terms within 0.01.
    for (measure, figure) in snap_done.figures.iter() {
        let sum: f64 = figure.terms.iter().map(|t| t.amount).sum();
        assert!((sum - figure.value).abs() < 0.01, "{measure:?}: {figure:?}");
    }
}

#[test]
fn london_builds_a_sailing_ship_and_forces_stay_ready_for_five_years() {
    let defs = scenario();
    let frigate = sailing_frigate(&defs);
    let army = line_army(&defs);
    let mut world = World::new(defs.clone(), 42);

    for country in [BRITAIN, FRANCE, PRUSSIA] {
        world
            .submit(WorldCommand::SaveDesign {
                country,
                parts: frigate,
            })
            .unwrap();
        world
            .submit(WorldCommand::SaveDesign {
                country,
                parts: army,
            })
            .unwrap();
    }
    world.tick_day();

    // Queue a sailing ship at every shipyard (including London!) and an army at every arsenal.
    let orders = [
        (BRITAIN, "london", "shipyard", DesignId(0)),
        (BRITAIN, "liverpool", "shipyard", DesignId(0)),
        (BRITAIN, "london", "arsenal", DesignId(1)),
        (FRANCE, "le_havre", "shipyard", DesignId(2)),
        (FRANCE, "paris", "arsenal", DesignId(3)),
        (PRUSSIA, "hamburg", "shipyard", DesignId(4)),
        (PRUSSIA, "berlin", "arsenal", DesignId(5)),
    ];
    for (country, node, btype, design) in orders {
        let building = building_at(&world, node, btype);
        world
            .submit(WorldCommand::OrderUnits {
                country,
                building,
                design,
                count: 1,
            })
            .unwrap();
    }

    for _ in 0..(365 * 5) {
        world.tick_day();
    }

    let forces = &world.state().forces;
    assert_eq!(
        forces.formations.node.len(),
        orders.len(),
        "all 7 fleets/armies (including London's sailing ship) should finish within 5 years; \
         remaining yard orders: {:?}",
        forces
            .yards
            .iter()
            .filter(|(_, q)| !q.is_empty())
            .map(|(b, q)| {
                let order = &q[0];
                let parts = &forces.designs.parts[order.design];
                let missing: Vec<_> = defs
                    .goods
                    .ids()
                    .filter_map(|g| {
                        let need = sim::explain_design(&defs, parts, DesignStat::Cost(g), None)
                            * f64::from(order.count);
                        let have = order.delivered[g];
                        (need > have + 1e-6).then(|| (defs.goods[g].key.as_str(), have, need))
                    })
                    .collect();
                (
                    &defs.scenario.nodes[world.state().buildings.node[*b]].key,
                    &defs.buildings[world.state().buildings.building_type[*b]].key,
                    order.work,
                    missing,
                )
            })
            .collect::<Vec<_>>()
    );

    let arms_good = defs
        .goods
        .ids()
        .find(|g| defs.goods[*g].key == "arms_munitions")
        .expect("arms_munitions exists");
    for id in forces.formations.node.ids() {
        let node = &defs.scenario.nodes[forces.formations.node[id]].key;
        let readiness = world.explain_readiness(id, None);
        let arms = world.explain_stores(id, arms_good, None);
        assert!(
            arms >= 0.70,
            "formation {id:?} at {node} ran short of arms: {arms:.3}"
        );
        assert!(
            readiness >= 0.50,
            "formation {id:?} at {node} fell to readiness {readiness:.3}"
        );
        // Fleets at Le Havre and Hamburg previously fell to 0 readiness by year 5.
        if matches!(node.as_str(), "le_havre" | "hamburg" | "liverpool") {
            assert!(
                readiness >= 0.70,
                "fleet {id:?} at {node} fell to readiness {readiness:.3}"
            );
        }
    }
}
