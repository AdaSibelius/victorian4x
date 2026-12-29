//! Relief for the poor, and schools.

use defs::ProfessionId;

use super::*;

/// Nobody at Wigan has any work, and Britain gives them a quarter of what they need.
fn workhouse(treasury: f64) -> World {
    let mut world = still(|defs| {
        defs.scenario.buildings.clear();
        defs.scenario.countries[BRITAIN].treasury = treasury;
    });
    set_rate(&mut world, Rate::PoorRelief, 250);
    weeks(&mut world, 1);
    world
}

#[test]
fn poor_relief_pays_a_share_of_the_needs_of_those_without_a_living() {
    let world = workhouse(10_000.0);
    // 25,000 people who need 3 grain at 20 for each 1,000. Clerks are owners, who need no help.
    let bill = 0.25 * 25.0 * 60.0;
    assert_close(posted(&world, Posting::PoorRelief), -bill);
    let savings = &world.state().pops.savings;
    assert_close(savings[WIGAN_LABORERS].relief, bill);
    assert_close(savings[LONDON_CLERKS].relief, 0.0);
    assert_close(savings[PARIS_LABORERS].relief, 0.0);
    let wealth = world.state().pops.wealth[WIGAN_LABORERS];
    assert_explained(wealth, |out| world.explain_wealth(WIGAN_LABORERS, out));
}

#[test]
fn a_state_gives_the_poor_no_more_than_it_has() {
    let world = workhouse(100.0);
    assert_close(posted(&world, Posting::PoorRelief), -100.0);
    assert_close(world.state().countries.treasury[BRITAIN], 0.0);
}

#[test]
fn teachers_cost_wages_and_people_learn_new_trades_faster() {
    let year = |teachers| {
        let mut world = world(|defs| {
            look_for_clerks(defs);
            defs.livelihoods.retraining.share_per_month = 0.01;
            defs.livelihoods.officials.professions = vec![LABORERS];
        });
        set_rate(&mut world, Rate::Schools, teachers);
        // The first month.
        run(&mut world, 28);
        let pay = posted(&world, Posting::Schools);
        run(&mut world, 3);
        (pay, clerks(&world))
    };
    let (nothing, before) = year(0);
    let (pay, after) = year(1000);
    assert_close(nothing, 0.0);
    assert!(pay < 0.0);
    // One teacher for every 1,000 people makes it half as fast again.
    let start = 50.0;
    assert!(before > start);
    let speed = (after - start) / (before - start);
    assert!((1.45..1.55).contains(&speed), "{speed}");
}

/// At Wigan.
fn clerks(world: &World) -> f64 {
    const CLERKS: ProfessionId = ProfessionId(1);
    let pops = &world.state().pops;
    let found = pops
        .node
        .ids()
        .find(|pop| pops.node[*pop] == WIGAN && pops.profession[*pop] == CLERKS);
    pops.size[found.expect("some clerks live there")]
}
