//! Terms of work and crews in saves, and what saves from before them gain.

use std::sync::Arc;

use defs::{Livelihood, LivelihoodDef, NodeId, PopId, ProfessionId, StartPop, WorldCommand};
use sim::World;

use crate::campaign::FRANCE;
use crate::common::{fixture_defs, run, BRITAIN};

/// `bound_campaign()`, written when saves were at version 10. Never regenerate it.
const SAVE_V10: &[u8] = include_bytes!("../fixtures/save_v10.bin");
const SAVE_V9: &[u8] = include_bytes!("../fixtures/save_v9.bin");

const WIGAN: NodeId = NodeId(1);
const PARIS: NodeId = NodeId(2);
const LABORERS: ProfessionId = ProfessionId(0);
const WIGAN_LABORERS: PopId = PopId(1);
const PARIS_LABORERS: PopId = PopId(2);
const ENSLAVED_AT_WIGAN: PopId = PopId(4);
const ENSLAVED_IN_PARIS: PopId = PopId(5);

fn law(defs: &defs::Defs, key: &str) -> defs::LawId {
    let laws = &defs.governance.laws;
    let found = laws.ids().find(|id| laws[*id].key == key);
    found.expect("it is in governance.ron")
}

/// 60 days in which Britain, a land of tenants, freed its enslaved people and pays a crew to build a
/// mine. France has serfs and enslaved people.
pub fn bound_campaign() -> World {
    let mut defs = (*fixture_defs()).clone();
    defs.livelihoods = LivelihoodDef::standard(&defs.professions);
    defs.scenario.nodes[WIGAN].plots = 1000;
    defs.scenario.nodes[PARIS].plots = 9000;
    let [tenancy, serfdom, slavery, free_labor] =
        ["tenancy", "serfdom", "slavery", "free_labor"].map(|key| law(&defs, key));
    defs.scenario.countries[BRITAIN].laws = vec![tenancy, slavery];
    defs.scenario.countries[FRANCE].laws = vec![serfdom, slavery];
    for node in [WIGAN, PARIS] {
        defs.scenario.pops.push(StartPop {
            node,
            profession: LABORERS,
            size: 4000,
            enslaved: true,
        });
    }
    // Nobody makes the iron that a mine takes.
    defs.buildings[defs::BuildingTypeId(0)]
        .construction_cost
        .clear();
    let mut world = World::new(Arc::new(defs), 42);
    let (country, law) = (BRITAIN, free_labor);
    let build = WorldCommand::Build {
        country,
        node: WIGAN,
        building: defs::BuildingTypeId(0),
    };
    for command in [WorldCommand::EnactLaw { country, law }, build] {
        assert_eq!(world.submit(command), Ok(()));
    }
    run(&mut world, 60);
    world
}

#[test]
fn a_version_10_save_loads_with_its_serfs_its_enslaved_people_and_its_crews() {
    let mut world = World::load(SAVE_V10).expect("version 10 saves stay readable");
    let state = world.state();
    assert_eq!((state.days_elapsed, state.seed), (60, 42));
    let pops = &state.pops;
    // Britain freed its own in the first week, and France keeps its.
    assert_eq!(pops.size[ENSLAVED_AT_WIGAN], 0.0);
    assert!(pops.enslaved[ENSLAVED_IN_PARIS] && pops.size[ENSLAVED_IN_PARIS] > 0.0);
    let unpaid = &pops.unpaid[ENSLAVED_IN_PARIS];
    assert!(unpaid.wages_due > 0.0 && unpaid.keep > 0.0);
    let share = |country, living| world.explain_living(country, living, None);
    assert!(share(FRANCE, Livelihood::Serfdom) > 0.0);
    assert!(share(FRANCE, Livelihood::Slavery) > 0.0);
    assert!(share(BRITAIN, Livelihood::Rented) > 0.0);
    assert!(pops.livings[WIGAN_LABORERS].building > 0.0);
    let project = &state.nodes.projects[WIGAN][0];
    assert!(project.days_worked > 0 && project.days_paid > 0.0);
    // The mine opens, and serfs stay where they are.
    let bound = pops.livings[PARIS_LABORERS].land;
    run(&mut world, 60);
    let state = world.state();
    assert_eq!(state.buildings.level[defs::BuildingId(0)], 5);
    assert!(state.pops.livings[PARIS_LABORERS].land >= bound);
}

#[test]
fn a_version_9_save_gains_free_people_on_land_of_their_own_and_crews_from_now_on() {
    let mut world = World::load(SAVE_V9).expect("version 9 saves stay readable");
    let defs = Arc::clone(world.defs());
    let standard = LivelihoodDef::standard(&defs.professions);
    assert_eq!(defs.livelihoods, standard);
    let state = world.state();
    assert!(state.pops.enslaved.iter().all(|enslaved| !enslaved));
    for country in [BRITAIN, FRANCE] {
        let laws = state.countries.laws[country];
        assert_eq!(laws.land, defs.governance.starting_laws.land);
        assert_eq!(laws.labor, defs.governance.starting_laws.labor);
        let bondage = laws
            .each()
            .map(|law| defs.governance.laws[law].effect.is_bondage());
        assert!(!bondage.contains(&true));
    }
    let builders = |world: &World| {
        let livings = world.state().pops.livings.iter();
        livings.map(|livings| livings.building).sum::<f64>()
    };
    // The site of the owners in London worked without anybody.
    assert_eq!(builders(&world), 0.0);
    run(&mut world, 14);
    assert!(builders(&world) > 0.0);
}
