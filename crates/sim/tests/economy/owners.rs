//! What owners do with their money besides spending it on themselves (ADR-055), and people who learn
//! another trade. The fixture's owners are its clerks: 40,000 of them in London, with four weeks of
//! 80 grain at 20 in savings, 6,400 pounds.

use defs::{Cause, Defs, PopId, Posting, WorldCommand};
use sim::World;

use crate::common::{run, BRITAIN};
use crate::conservation::money;
use crate::explain::assert_explained;
use crate::setup::*;

const LONDON_CLERKS: PopId = PopId(0);
const SAVINGS: f64 = 6400.0;

/// Weeks until something is true, with no money made or lost on the way.
fn until(world: &mut World, most: u32, reached: impl Fn(&World) -> bool) {
    let before = money(world.state());
    for _ in 0..most {
        if reached(world) {
            return;
        }
        weeks(world, 1);
        assert_close(money(world.state()), before);
    }
    panic!("not in {most} weeks");
}

/// Owners at home may invest, and nobody else builds. Everyone in London wants coal, of which there
/// is none, and has a laborer to dig for it. Iron is free, so that only working capital costs money.
fn a_market_for_coal(defs: &mut Defs) {
    let owners = &mut defs.livelihoods.owners;
    (owners.investment_share, owners.projects) = (0.5, 1);
    defs.professions[LABORERS].basic_needs = vec![amount(COAL, 5.0)];
    defs.scenario.buildings.remove(1);
    defs.scenario.pops[0].profession = LABORERS;
    defs.scenario.pops[1].profession = LABORERS;
    staff_the_ironworks(defs);
    for building in defs.buildings.iter_mut() {
        building.construction_cost.clear();
    }
}

#[test]
fn owners_keep_a_business_without_money_going() {
    let mut world = world(|defs| {
        let owners = &mut defs.livelihoods.owners;
        (owners.rescue_below_weeks, owners.rescue_to_weeks) = (0.5, 4.0);
        owners.rescue_share = 0.5;
        // Nobody buys the coal of Wigan, and its mine starts with nothing.
        defs.economy.industry.working_capital_weeks = 0.0;
        defs.professions[LABORERS].luxury_needs.clear();
        defs.scenario.buildings.truncate(1);
    });
    let before = money(world.state());
    weeks(&mut world, 1);
    let state = world.state();
    // Four weeks of wages for the 2,000 whom its four levels employ, from its only owners.
    let given = 4.0 * 2000.0 * state.pops.wage[WIGAN_LABORERS];
    assert!(given < 0.5 * SAVINGS, "{given}");
    assert_close(state.buildings.cash[WIGAN_MINE], given);
    assert_close(state.pops.wealth[LONDON_CLERKS], SAVINGS - given);
    assert_explained(SAVINGS - given, |out| {
        world.explain_wealth(LONDON_CLERKS, out)
    });
    assert_close(money(state), before);
}

#[test]
fn owners_do_not_risk_more_than_a_share_of_their_savings_in_a_week() {
    let mut world = world(|defs| {
        let owners = &mut defs.livelihoods.owners;
        (owners.rescue_below_weeks, owners.rescue_to_weeks) = (0.5, 4.0);
        owners.rescue_share = 0.01;
        defs.economy.industry.working_capital_weeks = 0.0;
        defs.professions[LABORERS].luxury_needs.clear();
        defs.scenario.buildings.truncate(1);
    });
    weeks(&mut world, 1);
    assert_close(world.state().buildings.cash[WIGAN_MINE], 0.01 * SAVINGS);
}

#[test]
fn owners_build_with_their_own_money_in_a_country_that_somebody_plays() {
    let mut world = world(a_market_for_coal);
    let sites = |world: &World| world.state().nodes.projects.iter().flatten().count();
    until(&mut world, 20, |world| sites(world) > 0);
    let state = world.state();
    let treasury = state.countries.treasury[BRITAIN];
    let project = state.nodes.projects.iter().flatten().next();
    let purse = project.and_then(|project| project.purse);
    assert!(purse.is_some_and(|purse| purse > 0.0), "{purse:?}");
    // The state paid nothing for it, neither now nor when it opens.
    let levels = |world: &World| world.state().buildings.level.iter().sum::<u32>();
    let before = levels(&world);
    until(&mut world, 30, |world| levels(world) > before);
    assert_eq!(world.state().commands.len(), 0);
    let ledger = |world: &World, posting: Posting| {
        world.state().countries.ledger[BRITAIN].posted[posting as usize]
    };
    assert_close(ledger(&world, Posting::StartupCapital), 0.0);
    assert_close(ledger(&world, Posting::ConstructionMaterials), 0.0);
    assert!(world.state().countries.treasury[BRITAIN] >= treasury);
}

#[test]
fn owners_add_to_a_project_that_became_dearer() {
    // Building a mine takes 10 iron. There is none, so its price rises after the start.
    let campaign = |rescue_share: f64| {
        world(|defs| {
            a_market_for_coal(defs);
            defs.livelihoods.owners.rescue_share = rescue_share;
            // Owners set aside only what the iron costs at first.
            defs.economy.industry.working_capital_weeks = 0.0;
            defs.scenario.pops[4].size = 20_000;
            defs.buildings[COAL_MINE].construction_cost = vec![amount(IRON, 10.0)];
            defs.buildings[COAL_MINE].construction_days = 14;
            defs.livelihoods.building.crew = 100;
            defs.livelihoods.building.professions = vec![LABORERS];
        })
    };
    let site = |world: &World| {
        let state = world.state();
        let first = |node| state.nodes.projects[node].first()?.purse.map(|p| (node, p));
        state.nodes.projects.ids().find_map(first)
    };
    let mut alone = campaign(0.0);
    until(&mut alone, 20, |world| site(world).is_some());
    let mut helped = campaign(0.25);
    until(&mut helped, 20, |world| site(world).is_some());
    for world in [&mut alone, &mut helped] {
        weeks(world, 8);
    }
    // The iron, and a crew of 100 for two weeks. No work was done without iron.
    let needed = |world: &World, node| {
        let state = world.state();
        let mut pops = state.pops.node.ids();
        let laborers = pops
            .find(|pop| state.pops.node[*pop] == node && state.pops.profession[*pop] == LABORERS);
        let wage = state.pops.wage[laborers.expect("somebody can build")];
        10.0 * state.nodes.market[node].price[IRON] + 2.0 * 100.0 * wage
    };
    let (node, purse) = site(&alone).expect("no iron, no mine");
    assert!(purse < needed(&alone, node), "{purse} is enough");
    let (node, purse) = site(&helped).expect("no iron, no mine");
    assert!(purse >= needed(&helped, node) - 0.01, "{purse} is short");
}

#[test]
fn owners_get_back_what_a_cancelled_project_did_not_spend() {
    let mut world = world(a_market_for_coal);
    let first = |world: &World| {
        world
            .state()
            .nodes
            .projects
            .iter()
            .flatten()
            .next()
            .cloned()
    };
    until(&mut world, 20, |world| first(world).is_some());
    let project = first(&world).expect("they build").id;
    let (country, before) = (BRITAIN, money(world.state()));
    let cancel = WorldCommand::CancelProject { country, project };
    assert_eq!(world.submit(cancel), Ok(()));
    let clerks = |world: &World| world.state().pops.wealth.iter().sum::<f64>();
    let poor = clerks(&world);
    run(&mut world, 1);
    assert_eq!(first(&world), None);
    assert!(clerks(&world) > poor);
    assert_close(money(world.state()), before);
}

#[test]
fn people_on_a_plot_learn_the_trade_that_their_node_is_short_of() {
    let mut world = world(|defs| {
        defs.economy.population.owners.clear();
        defs.livelihoods.retraining.share_per_month = 0.05;
        // The ironworks asks at once for everyone it can use.
        defs.economy.industry.hiring_speed = 1.0;
        defs.scenario.nodes[WIGAN].plots = 5000;
        // Ten clerks, of whom two work, and jobs for 40 in the two levels of the ironworks.
        staff_the_ironworks(defs);
        defs.scenario.pops[4].size = 10;
        // Nobody is born, dies, or moves.
        let population = &mut defs.economy.population;
        population.births_per_year = 0.0;
        population.deaths_per_year = 0.0;
        population.hunger_deaths_per_year = 0.0;
        population.migration_per_month = 0.0;
    });
    let (clerks, before) = (PopId(4), money(world.state()));
    // The first month begins on 1 February, day 31.
    run(&mut world, 31);
    let state = world.state();
    // Two of the ten work, and so does a fifth of everyone who joins them. Far more laborers would
    // go than are needed.
    let jobs = state.pops.jobs[clerks];
    assert!((38.0..=40.0).contains(&jobs), "{jobs}");
    let moved = 5.0 * (jobs - 2.0);
    assert_close(state.pops.size[clerks], 10.0 + moved);
    assert_close(state.pops.size[WIGAN_LABORERS], 25_000.0 - moved);
    assert_close(money(state), before);
    let mut terms = Vec::new();
    world.explain_pop_size(clerks, Some(&mut terms));
    let learned = terms.iter().find(|term| term.cause == Cause::Retraining);
    assert_close(learned.expect("it is listed").amount, moved);
    for pop in [clerks, WIGAN_LABORERS] {
        assert_explained(state.pops.size[pop], |out| world.explain_pop_size(pop, out));
        assert_explained(state.pops.wealth[pop], |out| world.explain_wealth(pop, out));
    }
}
