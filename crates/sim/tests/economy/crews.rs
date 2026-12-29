//! Who moves goods and builds, and what they earn (ADR-058).
//!
//! 5,000 of the 25,000 laborers at Wigan work, and its mine hires 2,000 of them.

use defs::{Cause, Defs, LawId, Livelihood, PopId, Posting, StartPop};
use sim::World;

use crate::common::{run, BRITAIN};
use crate::conservation::money;
use crate::explain::assert_explained;
use crate::setup::*;

const LONDON_CLERKS: PopId = PopId(0);
// Position in governance.ron.
const SLAVERY: LawId = LawId(10);
const DAYS: u32 = 21;

fn a_week(world: &mut World) {
    let before = money(world.state());
    weeks(world, 1);
    assert_close(money(world.state()), before);
}

/// Coal goes to London, for laborers to carry.
fn carried(laborers: u32) -> World {
    let mut world = coal_for_london(1.0, |defs| {
        defs.livelihoods.transport.professions = vec![LABORERS];
        defs.scenario.pops[1].size = laborers;
    });
    a_week(&mut world);
    world
}

#[test]
fn a_link_pays_a_crew_its_usual_wage_from_what_it_earns() {
    let world = carried(25_000);
    let pops = &world.state().pops;
    let earned = pops.savings[WIGAN_LABORERS].freight;
    assert!(earned > 0.0);
    // Nobody else gets any, although clerks live at the other end.
    assert_close(pops.savings[LONDON_CLERKS].freight, 0.0);
    let crew = pops.livings[WIGAN_LABORERS].transport;
    assert_close(crew * pops.wage[WIGAN_LABORERS], earned);
    assert_explained(pops.wealth[WIGAN_LABORERS], |out| {
        world.explain_wealth(WIGAN_LABORERS, out)
    });
    assert_explained(1.0 - (2000.0 + crew) / 5000.0, |out| {
        world.explain_unemployment(WIGAN_LABORERS, out)
    });
    let share = world.explain_living(BRITAIN, Livelihood::Transport, None);
    // Of 13,000 workers in Britain.
    assert_close(share, crew / 13_000.0);
}

#[test]
fn a_crew_that_is_too_small_shares_all_the_money() {
    let plenty = carried(25_000);
    let few = carried(10_050);
    let earned = |world: &World| world.state().pops.savings[WIGAN_LABORERS].freight;
    // The mine leaves 10 of 2,010 workers.
    assert_close(few.state().pops.livings[WIGAN_LABORERS].transport, 10.0);
    assert_close(earned(&few), earned(&plenty));
}

#[test]
fn without_anyone_free_everyone_at_both_ends_shares_the_money() {
    let world = carried(10_000);
    let pops = &world.state().pops;
    assert_close(pops.livings[WIGAN_LABORERS].transport, 0.0);
    let [wigan, london] = [WIGAN_LABORERS, LONDON_CLERKS].map(|pop| pops.savings[pop].freight);
    assert!(wigan > 0.0);
    // 10,000 people at Wigan, and 40,000 in London.
    assert_close(london, 4.0 * wigan);
}

#[test]
fn enslaved_people_get_no_share_of_the_money_that_no_crew_earned() {
    // They live at the end of the road where the mine hires every free laborer.
    let mut world = coal_for_london(1.0, |defs| {
        defs.livelihoods.transport.professions = vec![LABORERS];
        defs.scenario.countries[BRITAIN].laws = vec![SLAVERY];
        defs.scenario.pops[1].size = 5000;
        defs.scenario.pops.push(StartPop {
            node: WIGAN,
            profession: LABORERS,
            size: 5000,
            enslaved: true,
        });
    });
    a_week(&mut world);
    let pops = &world.state().pops;
    let enslaved = PopId(4);
    assert!(pops.enslaved[enslaved]);
    let [wigan, london] = [WIGAN_LABORERS, LONDON_CLERKS].map(|pop| pops.savings[pop].freight);
    assert!(wigan > 0.0);
    assert_close(london, 8.0 * wigan);
    assert_close(pops.savings[enslaved].freight, 0.0);
}

/// Britain builds a mine at Wigan that takes three weeks and no materials.
fn site(change: impl FnOnce(&mut Defs)) -> World {
    let mut world = world(|defs| {
        defs.livelihoods.building.crew = 100;
        defs.livelihoods.building.professions = vec![LABORERS];
        defs.buildings[COAL_MINE].construction_cost.clear();
        defs.buildings[COAL_MINE].construction_days = DAYS;
        // The ironworks finds no clerks, but asks for laborers.
        defs.scenario.buildings.remove(1);
        change(defs);
    });
    assert_eq!(world.submit(build(WIGAN, COAL_MINE)), Ok(()));
    a_week(&mut world);
    world
}

fn days_worked(world: &World) -> Option<u32> {
    let project = world.state().nodes.projects[WIGAN].first();
    project.map(|project| project.days_worked)
}

#[test]
fn a_site_hires_its_crew_a_week_ahead_and_the_state_pays_it() {
    let mut world = site(|_| {});
    let state = world.state();
    assert_close(state.pops.livings[WIGAN_LABORERS].building, 100.0);
    let bill = 100.0 * state.pops.wage[WIGAN_LABORERS];
    assert_close(state.pops.savings[WIGAN_LABORERS].building, bill);
    assert_explained(-bill, |out| {
        world.explain_posting(BRITAIN, Posting::BuilderPay, out)
    });
    let mut terms = Vec::new();
    world.explain_wealth(WIGAN_LABORERS, Some(&mut terms));
    let earned = terms.iter().find(|t| t.cause == Cause::BuildingEarnings);
    assert_close(earned.expect("they built").amount, bill);
    // The crew was hired on day 7, for the seven days from the 8th on.
    assert_eq!(days_worked(&world), Some(0));
    a_week(&mut world);
    assert_eq!(days_worked(&world), Some(7));
    a_week(&mut world);
    assert_eq!(days_worked(&world), Some(14));
    a_week(&mut world);
    assert_eq!(world.state().buildings.level[WIGAN_MINE], 5);
    // Nobody is hired for days that nobody needs.
    assert_close(world.state().pops.livings[WIGAN_LABORERS].building, 0.0);
}

#[test]
fn a_site_stands_still_without_builders_and_slows_down_with_too_few() {
    // The mine hires all of 2,000 workers, or leaves 50 of 2,050.
    let mut nobody = site(|defs| defs.scenario.pops[1].size = 10_000);
    let mut half = site(|defs| defs.scenario.pops[1].size = 10_250);
    for world in [&mut nobody, &mut half] {
        run(world, 6);
    }
    assert_eq!(days_worked(&nobody), Some(0));
    assert_eq!(days_worked(&half), Some(3));
}

#[test]
fn a_state_without_money_hires_nobody_and_never_on_credit() {
    let mut world = site(|defs| {
        defs.scenario.countries[BRITAIN].treasury = 0.0;
        defs.economy.state.income_tax = 0.0;
    });
    a_week(&mut world);
    assert_eq!(days_worked(&world), Some(0));
    assert_close(world.state().countries.treasury[BRITAIN], 0.0);
}
