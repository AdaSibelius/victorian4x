//! The terms on which people live off the land, and what those do who find no plot at home
//! (ADR-058 and ADR-059).
//!
//! A family of five laborers with one worker needs 0.3 pounds of grain a week.

use defs::{Cause, Defs, LawId, Livelihood, NodeId, PopId};
use sim::World;

use crate::common::{run, BRITAIN};
use crate::conservation::money;
use crate::explain::assert_explained;
use crate::setup::*;

const CAPE: NodeId = NodeId(3);
const LONDON_CLERKS: PopId = PopId(0);
const CAPE_LABORERS: PopId = PopId(3);
// Positions in governance.ron.
const TENANCY: LawId = LawId(7);
const SERFDOM: LawId = LawId(8);

/// Britain under a land law, with plots for 1,000 of the 5,000 workers at Wigan that yield 80% of
/// what they need. Prices, births, and deaths stand still.
fn plots(law: LawId, change: impl FnOnce(&mut Defs)) -> World {
    world(|defs| {
        defs.scenario.countries[BRITAIN].laws = vec![law];
        defs.scenario.nodes[WIGAN].plots = 1000;
        defs.livelihoods.land.share_of_needs = 0.8;
        defs.livelihoods.land.landlords = vec![CLERKS];
        defs.economy.market.price_swing = 0.0;
        // The ironworks finds no clerks, but asks for laborers.
        defs.scenario.buildings.remove(1);
        let rules = &mut defs.economy.population;
        rules.births_per_year = 0.0;
        rules.deaths_per_year = 0.0;
        rules.hunger_deaths_per_year = 0.0;
        change(defs);
    })
}

fn a_week(world: &mut World) {
    let before = money(world.state());
    weeks(world, 1);
    assert_close(money(world.state()), before);
}

#[test]
fn tenants_owe_a_share_of_the_harvest_to_the_landlords_of_the_country() {
    let mut world = plots(TENANCY, |_| {});
    a_week(&mut world);
    let pops = &world.state().pops;
    assert_close(pops.livings[WIGAN_LABORERS].land, 1000.0);
    // A quarter of 80% of 0.3 pounds. No clerks live at Wigan, but some do in London.
    let rent = 1000.0 * 0.25 * 0.8 * 0.3;
    assert_close(pops.savings[WIGAN_LABORERS].rent, -rent);
    assert_close(pops.savings[LONDON_CLERKS].rent, rent);
    for pop in [WIGAN_LABORERS, LONDON_CLERKS] {
        assert_explained(pops.wealth[pop], |out| world.explain_wealth(pop, out));
    }
    let share = |living| world.explain_living(BRITAIN, living, None);
    assert_close(share(Livelihood::Rented), 1.0 / 13.0);
    assert_close(share(Livelihood::Land), 0.0);
}

#[test]
fn landlords_on_the_spot_receive_all_of_its_rent() {
    // Clerks live at Wigan, too.
    let mut world = plots(TENANCY, staff_the_ironworks);
    a_week(&mut world);
    let savings = &world.state().pops.savings;
    let wigan_clerks = PopId(4);
    let tenants = [WIGAN_LABORERS, wigan_clerks].map(|pop| savings[pop].rent);
    assert!(tenants[0] < 0.0);
    // What clerks pay on plots of their own comes back to them.
    assert_close(tenants[0] + tenants[1], 0.0);
    assert_close(savings[LONDON_CLERKS].rent, 0.0);
}

#[test]
fn nobody_pays_rent_beyond_their_savings_or_without_a_landlord() {
    let mut poor = plots(TENANCY, |defs| {
        defs.scenario.buildings.clear();
        defs.economy.population.savings_weeks = 0.0;
    });
    a_week(&mut poor);
    assert_close(poor.state().pops.wealth[WIGAN_LABORERS], 0.0);
    let mut free = plots(TENANCY, |defs| {
        defs.livelihoods.land.landlords.clear();
    });
    a_week(&mut free);
    assert_close(free.state().pops.savings[WIGAN_LABORERS].rent, 0.0);
}

#[test]
fn whoever_lives_off_the_land_takes_a_plot_before_anyone_offers_other_work() {
    let served = |professions: Vec<_>| {
        let mut world = plots(TENANCY, |defs| {
            defs.livelihoods.land.professions = professions;
            defs.scenario.nodes[WIGAN].plots = 3000;
            defs.livelihoods.soldiers.garrison_per_thousand = 100.0;
            defs.livelihoods.soldiers.professions = vec![LABORERS];
        });
        a_week(&mut world);
        world.state().pops.livings[WIGAN_LABORERS].army
    };
    // 3,000 workers have no job, and the army wants 2,500 of them.
    assert_close(served(Vec::new()), 2500.0);
    assert_close(served(vec![LABORERS]), 0.0);
}

#[test]
fn serfs_stay_on_their_plots_whatever_else_is_offered() {
    // The mine hires 2,000 workers, and the others take plots. Then it doubles.
    let hired = |law| {
        let mut world = plots(law, |defs| {
            defs.scenario.nodes[WIGAN].plots = 5000;
            defs.buildings[COAL_MINE].construction_cost.clear();
            defs.buildings[COAL_MINE].construction_days = 1;
            // More than any number of mines here can dig up.
            defs.professions[LABORERS].basic_needs = vec![amount(COAL, 20.0)];
        });
        a_week(&mut world);
        let employed = |world: &World| world.state().pops.employed[WIGAN_LABORERS];
        assert_close(employed(&world), 2000.0);
        for _ in 0..4 {
            assert_eq!(world.submit(build(WIGAN, COAL_MINE)), Ok(()));
        }
        run(&mut world, 14);
        assert_eq!(world.state().buildings.level[WIGAN_MINE], 8);
        (employed(&world), world)
    };
    assert!(hired(TENANCY).0 > 2000.0);
    let (employed, world) = hired(SERFDOM);
    assert_close(employed, 2000.0);
    assert_close(world.state().pops.livings[WIGAN_LABORERS].land, 3000.0);
    assert_explained(0.0, |out| world.explain_unemployment(WIGAN_LABORERS, out));
    let serfs = world.explain_living(BRITAIN, Livelihood::Serfdom, None);
    assert_close(serfs, 3000.0 / 13_000.0);
    // Half of what would turn everyone against the government, for the share of people it holds.
    let mut terms = Vec::new();
    world.explain_unrest(BRITAIN, Some(&mut terms));
    let cause = Cause::Living(Livelihood::Serfdom);
    let unrest = terms.iter().find(|term| term.cause == cause);
    assert_close(unrest.expect("they are listed").amount, 0.5 * serfs);
}

#[test]
fn serfs_do_not_move_away_and_tenants_do() {
    // London has work for laborers and better wages; Wigan has neither.
    let left = |law| {
        let mut world = plots(law, |defs| {
            defs.scenario.nodes[WIGAN].plots = 5000;
            defs.scenario.buildings[0].node = LONDON;
            defs.scenario.pops[0].profession = LABORERS;
            defs.scenario.pops[0].size = 1000;
            defs.professions[LABORERS].basic_needs = vec![amount(COAL, 1.0)];
            defs.economy.population.savings_weeks = 0.5;
        });
        run(&mut world, 60);
        25_000.0 - world.state().pops.size[WIGAN_LABORERS]
    };
    assert!(left(TENANCY) > 0.0);
    assert_close(left(SERFDOM), 0.0);
}

#[test]
fn serfs_leave_no_plot_to_build() {
    let builders = |law| {
        let mut world = plots(law, |defs| {
            defs.scenario.nodes[WIGAN].plots = 5000;
            // More than the mine can dig up, so that it keeps its people.
            defs.professions[LABORERS].basic_needs = vec![amount(COAL, 20.0)];
            defs.livelihoods.building.crew = 100;
            defs.livelihoods.building.professions = vec![LABORERS];
            defs.buildings[COAL_MINE].construction_cost.clear();
        });
        // Everyone whom the mine did not hire takes a plot before anything is built.
        a_week(&mut world);
        assert_eq!(world.submit(build(WIGAN, COAL_MINE)), Ok(()));
        a_week(&mut world);
        world.state().pops.livings[WIGAN_LABORERS].building
    };
    assert!(builders(TENANCY) > 0.0);
    assert_close(builders(SERFDOM), 0.0);
}

#[test]
fn serfs_learn_no_other_trade_and_tenants_do() {
    let learned = |law| {
        let mut world = plots(law, |defs| {
            look_for_clerks(defs);
            defs.scenario.nodes[WIGAN].plots = 5000;
            defs.economy.population.migration_per_month = 0.0;
        });
        run(&mut world, 31);
        -world.state().pops.census[WIGAN_LABORERS].retrained
    };
    assert!(learned(TENANCY) > 0.0);
    assert_close(learned(SERFDOM), 0.0);
}

#[test]
fn nobody_leaves_for_a_place_where_newcomers_from_its_own_country_want_a_plot() {
    // The laborers of Paris look for plots in London, and so do those of Wigan, who can go there
    // in the same month.
    let arrived = |migration_per_month| {
        let mut world = plots(TENANCY, |defs| {
            defs.scenario.buildings[0].node = LONDON;
            defs.scenario.nodes[LONDON].plots = 9000;
            defs.scenario.nodes[WIGAN].plots = 0;
            defs.scenario.pops[0].profession = LABORERS;
            defs.livelihoods.emigration.share_per_month = 0.1;
            defs.livelihoods.land.landlords.clear();
            defs.economy.population.migration_per_month = migration_per_month;
            defs.economy.population.savings_weeks = 0.5;
        });
        run(&mut world, 31);
        let census = &world.state().pops.census[LONDON_CLERKS];
        (census.moved, census.emigrated)
    };
    let (moved, emigrated) = arrived(0.0);
    assert_close(moved, 0.0);
    assert!(emigrated > 0.0);
    let (moved, emigrated) = arrived(0.5);
    assert!(moved > 0.0);
    assert_close(emigrated, 0.0);
}

#[test]
fn some_without_a_living_leave_for_plots_abroad_with_their_savings() {
    let settled = |plots_at_the_cape: u32| {
        let mut world = plots(TENANCY, |defs| {
            defs.livelihoods.emigration.share_per_month = 0.1;
            defs.economy.population.migration_per_month = 0.0;
            // The mine is a berth for ships as well.
            defs.scenario.buildings[0].node = LONDON;
            defs.scenario.buildings[0].level = 1;
            let mut mine = defs.scenario.buildings[0].clone();
            mine.node = CAPE;
            defs.scenario.buildings.push(mine);
            defs.scenario.nodes[CAPE].plots = plots_at_the_cape;
            defs.scenario.pops[0].profession = LABORERS;
            defs.livelihoods.land.landlords.clear();
        });
        run(&mut world, 30);
        let before = money(world.state());
        let without = world.explain_unemployment(LONDON_CLERKS, None);
        run(&mut world, 1);
        assert_close(money(world.state()), before);
        (world, without)
    };
    let (world, without) = settled(5000);
    let pops = &world.state().pops;
    let left = 0.1 * without * 40_000.0;
    assert_close(pops.census[LONDON_CLERKS].emigrated, -left);
    assert_close(pops.census[CAPE_LABORERS].emigrated, left);
    assert!(pops.savings[CAPE_LABORERS].moved > 0.0);
    for pop in [LONDON_CLERKS, CAPE_LABORERS] {
        assert_explained(pops.size[pop], |out| world.explain_pop_size(pop, out));
        assert_explained(pops.wealth[pop], |out| world.explain_wealth(pop, out));
    }
    // Nobody leaves for a place where others wait for a plot.
    let (world, _) = settled(10);
    assert_close(world.state().pops.census[LONDON_CLERKS].emigrated, 0.0);
}
