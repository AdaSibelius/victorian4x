//! How companies start, spread over a country, and pay for it.

use defs::{Cause, Corporate, WorldCommand};

use super::*;
use crate::explain::assert_explained;

#[test]
fn owners_make_their_business_a_company_where_enough_of_them_live() {
    // Britain has 41,000 clerks, so one company in 40,000 is possible and one in 50,000 is not.
    for (owners_per_company, expected) in [(40_000.0, true), (50_000.0, false)] {
        let mut world = mining(|defs| {
            defs.companies.founding.owners_per_company = owners_per_company;
        });
        let before = money(world.state());
        weeks(&mut world, 9);
        assert_eq!(is_founded(&world), expected);
        assert_close(money(world.state()), before);
        if expected {
            let companies = &world.state().companies;
            assert_eq!(companies.home[MINERS], WIGAN);
            let holders: Vec<_> = companies.shares[MINERS].keys().collect();
            assert_eq!(holders, [&WIGAN], "those who had the mine have the shares");
        }
    }
}

#[test]
fn a_company_opens_another_place_without_public_money_and_works_better_for_it() {
    let mut world = mining(|_| {});
    let treasury = world.state().countries.treasury[BRITAIN];
    until(&mut world, 60, |world| places(world).len() == 2);
    assert_eq!(places(&world), [WIGAN, LONDON]);
    assert_eq!(world.state().commands.len(), 0);
    assert!(world.state().countries.treasury[BRITAIN] >= treasury);
    weeks(&mut world, 2);
    // The fixture adds 2% for each place after the first.
    let mine = sites(&world)[0];
    let mut terms = Vec::new();
    let output = world.explain_output(mine, COAL, Some(&mut terms));
    let experience = terms
        .iter()
        .find(|t| t.cause == Cause::Corporate(Corporate::Specialization));
    let experience = experience.expect("it has two places").amount;
    assert_close(experience, 0.02 * (output - experience));
    assert_explained(2.0, |out| world.explain_sites(MINERS, out));
}

#[test]
fn a_company_buys_a_business_and_its_owners_get_the_price() {
    // A new mine never pays for its iron, so that buying one is the only way to grow.
    let mut world = mining(|defs| {
        another_mine(defs);
        defs.buildings[COAL_MINE].construction_cost = vec![amount(IRON, 10_000.0)];
        defs.companies.growth.premium_weeks = 1.0;
        defs.livelihoods.owners.investment_share = 0.9;
    });
    let paid = |world: &World| -world.state().companies.accounts[MINERS].takeovers;
    until_the_day(&mut world, 60, |world| {
        is_founded(world) && paid(world) > 0.0
    });
    let state = world.state();
    assert_eq!(places(&world).len(), 2);
    // Whoever sold it also bought new shares, and the rest is what they gained by that.
    let gained = state.pops.savings.iter().map(|savings| savings.backing);
    let sold = state.companies.accounts[MINERS].shares_sold;
    assert_close(gained.sum::<f64>(), paid(&world) - sold);
    assert_explained(state.companies.cash[MINERS], |out| {
        world.explain_company_cash(MINERS, out)
    });
}

#[test]
fn a_place_that_loses_money_for_long_shrinks() {
    let mut world = mining(|defs| {
        defs.companies.growth.payback_weeks = 0.0;
        defs.buildings[COAL_MINE].construction_days = 1;
    });
    until(&mut world, 20, is_founded);
    let mine = sites(&world)[0];
    // The state adds far more levels to the mine than anyone needs.
    for _ in 0..40 {
        let order = WorldCommand::Build {
            country: BRITAIN,
            node: WIGAN,
            building: COAL_MINE,
        };
        assert_eq!(world.submit(order), Ok(()));
    }
    let level = |world: &World| world.state().buildings.level[mine];
    weeks(&mut world, 1);
    until(&mut world, 60, |world| {
        world.state().nodes.projects[WIGAN].is_empty()
    });
    let most = level(&world);
    // The fixture gives a place 8 weeks of losses for each level.
    weeks(&mut world, 7);
    assert!(level(&world) >= most - 1);
    until(&mut world, 60, |world| level(world) < most - 1);
    assert_eq!(sites(&world), [mine]);
}

#[test]
fn the_last_level_of_a_place_that_loses_money_goes_to_local_owners() {
    let mut world = mining(another_mine);
    until(&mut world, 60, |world| sites(world).len() == 2);
    // Together the mines make more than people can pay for in the long run.
    until(&mut world, 200, |world| sites(world).len() == 1);
    let state = world.state();
    let left = [WIGAN_MINE, WIGAN_IRONWORKS].into_iter();
    let left = left.filter(|mine| !state.companies.sites.contains_key(mine));
    let levels: Vec<_> = left.map(|mine| state.buildings.level[mine]).collect();
    assert_eq!(levels, [1]);
}

#[test]
fn a_company_without_a_place_closes_and_leaves_room_for_the_next() {
    let mut world = mining(|defs| {
        defs.companies.growth.payback_weeks = 0.0;
        defs.scenario.buildings[0].level = 1;
        // One bad week is enough to give up.
        defs.companies.growth.average_weeks = 1.0;
        defs.companies.growth.losing_weeks = 1;
    });
    until(&mut world, 20, is_founded);
    let is_open = |world: &World| world.state().companies.is_open(MINERS);
    until(&mut world, 200, |world| !is_open(world));
    assert!(sites(&world).is_empty());
    assert_close(world.state().companies.cash[MINERS], 0.0);
    until(&mut world, 200, is_open);
    // The two carriers and the miners, whose place in the list was free.
    assert_eq!(world.state().companies.home.len(), 3);
    assert_eq!(sites(&world), [WIGAN_MINE]);
}

#[test]
fn a_company_shares_out_what_it_can_spare_where_its_owners_live() {
    let mut world = mining(|defs| defs.companies.growth.payback_weeks = 0.0);
    until(&mut world, 20, is_founded);
    weeks(&mut world, 4);
    let state = world.state();
    let accounts = state.companies.accounts[MINERS];
    assert!(accounts.passed_on > 0.0);
    assert_explained(accounts.passed_on, |out| {
        world.explain_company_profit(MINERS, out)
    });
    // The fixture keeps one week of costs: wages for the 500 workers of four levels. Of the rest, a
    // company pays out half, like any business.
    let wages = 2000.0 * state.pops.wage[WIGAN_LABORERS];
    let spare = accounts.opening + accounts.passed_on - wages;
    assert_close(-accounts.dividends, 0.5 * spare);
    let clerks = state
        .pops
        .node
        .ids()
        .find(|pop| state.pops.node[*pop] == WIGAN && state.pops.profession[*pop] == CLERKS);
    let clerks = clerks.expect("they own the mine");
    assert_close(state.pops.savings[clerks].dividends, -accounts.dividends);
}

#[test]
fn a_company_fills_the_till_of_its_place_before_any_owner_has_to() {
    let mut world = mining(|defs| {
        defs.companies.growth.payback_weeks = 0.0;
        // Businesses keep four weeks of costs and are helped below five.
        let owners = &mut defs.livelihoods.owners;
        (owners.rescue_below_weeks, owners.rescue_to_weeks) = (5.0, 5.0);
        owners.rescue_share = 0.5;
    });
    until(&mut world, 20, is_founded);
    weeks(&mut world, 4);
    let state = world.state();
    assert!(state.companies.accounts[MINERS].rescues < 0.0);
    let given = state.pops.savings.iter().map(|savings| savings.backing);
    assert_close(given.sum(), 0.0);
}
