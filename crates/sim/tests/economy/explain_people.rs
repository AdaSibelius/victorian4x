//! ADR-005 for pops, countries, and treasuries.

use std::sync::Arc;

use defs::{Cause, IgId, Posting};
use sim::World;

use crate::common::{run, BRITAIN};
use crate::explain::assert_explained;
use crate::setup::*;

#[test]
fn every_number_about_people_is_explained_by_its_terms() {
    for defs in [scenario_defs(), one_market_defs()].map(Arc::new) {
        let mut world = World::new(defs.clone(), 42);
        // Before anything happened, after a market, after a month, and in the second year.
        for days in [0, 7, 24, 3, 366] {
            run(&mut world, days);
            let (state, share) = (world.state(), defs.economy.labor.workforce_share);
            for pop in state.pops.node.ids() {
                assert_explained(state.pops.size[pop], |out| world.explain_pop_size(pop, out));
                assert_explained(state.pops.wealth[pop], |out| world.explain_wealth(pop, out));
                let (workforce, employed) =
                    (state.pops.size[pop] * share, state.pops.employed[pop]);
                let livings = &state.pops.livings[pop];
                let others = livings.office
                    + livings.army
                    + livings.service
                    + livings.land
                    + livings.transport
                    + livings.building;
                let at_work = employed + others;
                let owners = &defs.economy.population.owners;
                let idle = if owners.contains(&state.pops.profession[pop]) {
                    0.0
                } else {
                    1.0 - at_work / workforce.max(at_work)
                };
                assert_explained(idle, |out| world.explain_unemployment(pop, out));
                let groups = defs.interest_groups.ids();
                let split: f64 = groups.map(|ig| world.explain_support(pop, ig, None)).sum();
                assert!((split - 1.0).abs() < 1e-9, "{split}");
            }
            for country in state.countries.treasury.ids() {
                let ours = || {
                    let pops = state.pops.node.ids();
                    pops.filter(|pop| state.nodes.owner[state.pops.node[*pop]] == Some(country))
                };
                let size = |pop| state.pops.size[pop];
                let people: f64 = ours().map(size).sum();
                assert_explained(people, |out| world.explain_population(country, out));
                // Averages over nobody are 0.
                let people = people.max(1.0);
                let life = |pop| world.explain_standard_of_living(pop, None);
                let points: f64 = ours().map(|pop| size(pop) * life(pop)).sum();
                assert_explained(points / people, |out| {
                    world.explain_average_standard_of_living(country, out)
                });
                let idle = |pop| size(pop) * world.explain_unemployment(pop, None);
                let idle: f64 = ours().map(idle).sum();
                assert_explained(idle / people, |out| {
                    world.explain_national_unemployment(country, out)
                });
            }
        }
    }
}

#[test]
fn every_line_of_the_treasury_is_explained_by_who_paid_it() {
    let mut defs = scenario_defs();
    // Poor enough to run into debt during the test.
    defs.scenario.countries[BRITAIN].treasury = 1000.0;
    let defs = Arc::new(defs);
    let mut world = World::new(defs.clone(), 42);
    let site = &defs.scenario.buildings[0];
    world
        .submit(build(site.node, site.building))
        .expect("Britain owns its first building");
    let mut in_debt = 0;
    for days in [0, 6, 1, 3, 32, 7, 300, 700] {
        run(&mut world, days);
        let state = world.state();
        for country in state.countries.treasury.ids() {
            let (treasury, ledger) = (
                state.countries.treasury[country],
                &state.countries.ledger[country],
            );
            assert_explained(treasury - ledger.opening, |out| {
                world.explain_week_net(country, out)
            });
            for posting in Posting::ALL {
                let posted = ledger.posted[posting as usize];
                assert_explained(posted, |out| world.explain_posting(country, posting, out));
                let mut terms = Vec::new();
                world.explain_posting(country, posting, Some(&mut terms));
                assert!(terms.iter().all(|term| term.cause != Cause::Unrecorded));
            }
            let debt = (-treasury).max(0.0);
            assert_explained(debt, |out| world.explain_debt(country, out));
            let limit = defs.economy.state.credit_limit;
            assert_explained(limit - debt, |out| world.explain_credit_left(country, out));
            in_debt += u32::from(debt > 0.0);
        }
    }
    assert!(in_debt > 0, "nobody was ever in debt");
}

#[test]
fn unemployment_names_the_buildings_that_hired() {
    // Four levels of hand mining give 2,000 of the 60,000 people at Wigan a job, of whom a
    // fifth can work.
    let mut world = world(|_| {});
    weeks(&mut world, 1);
    let mut terms = Vec::new();
    let idle = world.explain_unemployment(WIGAN_LABORERS, Some(&mut terms));
    assert_eq!((terms[0].cause, terms[0].amount), (Cause::Whole, 1.0));
    assert_eq!(terms[1].cause, Cause::Building(WIGAN_MINE));
    assert_close(
        idle,
        1.0 - 2000.0 / (world.state().pops.size[WIGAN_LABORERS] * 0.2),
    );
}

#[test]
fn support_follows_the_weights_of_the_interest_groups() {
    let defs = scenario_defs();
    let world = World::new(Arc::new(defs.clone()), 42);
    let laborers = world
        .state()
        .pops
        .profession
        .ids()
        .find(|pop| defs.professions[world.state().pops.profession[*pop]].key == "laborers");
    let laborers = laborers.expect("somebody labors");
    // data/interest_groups.ron: laborers weigh 1.0 with the first group, 0.2 with the second.
    let share = |group| world.explain_support(laborers, IgId(group), None);
    assert_close(share(0) / share(1), 5.0);
}
