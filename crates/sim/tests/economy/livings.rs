//! What people live on besides the jobs of buildings (ADR-055). The fixture turns every such living
//! off, so each test turns on its own.
//!
//! A fifth of all people work: 8,000 of the 40,000 clerks in London, 5,000 of the 25,000 laborers
//! at Wigan, whose mine hires 2,000 of them, and 18,000 of the 90,000 laborers in Paris, whose mine hires 500.
//! Clerks are the owners of the fixture, who live off their property, unless a test makes them work.

use defs::{Cause, CountryId, Livelihood, NodeId, PopId, Posting, StartPop};
use sim::World;

use crate::common::BRITAIN;
use crate::conservation::money;
use crate::diplomacy::{raise, theater, ARMY};
use crate::explain::assert_explained;
use crate::setup::*;

const LONDON_CLERKS: PopId = PopId(0);
const FRANCE: CountryId = CountryId(1);
const PARIS: NodeId = NodeId(2);
/// 40 grain at 20 for 1,000 clerks, and 60 for laborers, spread over the 200 of them who work.
const CLERKS_WAGE: f64 = 0.2;

/// A week in which no money was made or lost.
fn a_week(world: &mut World) {
    let before = money(world.state());
    weeks(world, 1);
    assert_close(money(world.state()), before);
}

#[test]
fn a_state_pays_officials_for_the_people_it_governs_from_what_it_has() {
    let mut world = world(|defs| {
        defs.economy.population.owners.clear();
        defs.livelihoods.officials.per_thousand = 3.0;
        defs.livelihoods.officials.professions = vec![CLERKS];
        // France has debts from an old save, and clerks in Paris who would like the job.
        defs.scenario.countries[FRANCE].treasury = -50_000.0;
        defs.scenario.pops.push(StartPop {
            node: PARIS,
            profession: CLERKS,
            size: 1000,
            enslaved: false,
        });
    });
    let wealth = world.state().pops.wealth[LONDON_CLERKS];
    a_week(&mut world);
    let state = world.state();
    // 3 for every 1,000 of 40,000. Nobody at Wigan can read well enough.
    assert_close(state.pops.livings[LONDON_CLERKS].office, 120.0);
    assert_close(state.pops.livings[WIGAN_LABORERS].office, 0.0);
    assert_close(state.pops.livings[PopId(4)].office, 0.0);
    let bill = 120.0 * CLERKS_WAGE;
    assert_explained(-bill, |out| {
        world.explain_posting(BRITAIN, Posting::OfficialPay, out)
    });
    // Nobody sells grain, so all of it is saved but the tax of 10%.
    let saved = state.pops.wealth[LONDON_CLERKS] - wealth;
    assert_close(saved, 0.9 * bill);
    assert_explained(wealth + saved, |out| {
        world.explain_wealth(LONDON_CLERKS, out)
    });
    assert_close(state.countries.ledger[FRANCE].posted[6], 0.0);
}

#[test]
fn a_state_dismisses_the_staff_it_cannot_pay() {
    let mut world = world(|defs| {
        defs.economy.population.owners.clear();
        defs.livelihoods.officials.per_thousand = 3.0;
        defs.livelihoods.officials.professions = vec![CLERKS];
        // Half of the bill of 24 pounds. The income tax on wages comes in before.
        defs.scenario.countries[BRITAIN].treasury = 12.0;
        defs.budget.rates.income_tax.start = 0.0;
        defs.scenario.buildings.clear();
    });
    a_week(&mut world);
    let state = world.state();
    assert_close(state.pops.livings[LONDON_CLERKS].office, 60.0);
    assert_close(state.countries.treasury[BRITAIN], 0.0);
}

#[test]
fn guards_and_garrisons_come_from_those_without_a_job() {
    let mut world = world(|defs| {
        defs.livelihoods.soldiers.garrison_per_thousand = 100.0;
        defs.livelihoods.soldiers.professions = vec![LABORERS];
        defs.livelihoods.soldiers.pay = 0.5;
    });
    a_week(&mut world);
    let pops = &world.state().pops;
    // 100 for every 1,000 people at Wigan. London has no laborers, and sends nobody else.
    assert_close(pops.livings[WIGAN_LABORERS].army, 2500.0);
    assert_close(pops.livings[LONDON_CLERKS].army, 0.0);
    let bill = 2500.0 * 0.5 * pops.wage[WIGAN_LABORERS];
    assert_explained(-bill, |out| {
        world.explain_posting(BRITAIN, Posting::SoldierPay, out)
    });
}

#[test]
fn an_army_larger_than_the_garrison_is_paid_for_every_man_it_has() {
    let mut world = theater(|defs| {
        defs.livelihoods.soldiers.garrison_per_thousand = 1.0;
        defs.livelihoods.soldiers.professions = vec![LABORERS];
        defs.livelihoods.soldiers.pay = 0.5;
    });
    let serving = |world: &World| {
        let state = world.state();
        let british = |pop: &PopId| state.nodes.owner[state.pops.node[*pop]] == Some(BRITAIN);
        let pops = state.pops.node.ids().filter(british);
        pops.map(|pop| state.pops.livings[pop].army).sum::<f64>()
    };
    let pay = |world: &World| world.explain_posting(BRITAIN, Posting::SoldierPay, None);
    a_week(&mut world);
    // Britain rules 40,000 clerks and 20,000 laborers in London.
    assert_close(serving(&world), 60.0);
    let garrison = pay(&world);
    // Three armies of 1,000 men, for whom 4,000 laborers can be asked.
    raise(&mut world, BRITAIN, ARMY, 3);
    weeks(&mut world, 1);
    assert_close(serving(&world), 3000.0);
    let wage = |world: &World| {
        let pops = &world.state().pops;
        let mut ids = pops.node.ids();
        let laborers = ids.find(|id| pops.node[*id] == LONDON && pops.profession[*id] == LABORERS);
        pops.wage[laborers.expect("they live there")]
    };
    assert!(garrison < 0.0);
    assert_close(pay(&world), -3000.0 * 0.5 * wage(&world));
}

#[test]
fn whoever_has_money_to_spare_hires_neighbors_without_a_job() {
    let mut world = world(|defs| {
        defs.livelihoods.service.spending = 0.1;
        defs.economy.population.owners.clear();
        defs.budget.rates.income_tax.start = 0.0;
        // Everyone starts with the four weeks of needs that people like to keep, and keeps them:
        // nobody sells grain, and it gets no dearer. So whatever they earn is to spare.
        defs.economy.market.price_swing = 0.0;
        defs.professions[LABORERS].luxury_needs.clear();
        // 200 workers for whom there is no job at Wigan while its ironworks has no coal.
        staff_the_ironworks(defs);
        defs.scenario.buildings.truncate(1);
    });
    a_week(&mut world);
    let (pops, clerks) = (&world.state().pops, PopId(4));
    let earned = pops.savings[WIGAN_LABORERS].wages + pops.savings[WIGAN_LABORERS].dividends;
    let paid = -pops.savings[WIGAN_LABORERS].services_bought;
    assert!(earned > 0.0);
    assert_close(paid, 0.1 * earned);
    // The 3,000 laborers without a job and the 200 clerks have the same chance.
    let served = |pop: PopId| pops.livings[pop].service;
    assert_close(served(WIGAN_LABORERS) / 3000.0, served(clerks) / 200.0);
    let wages = [WIGAN_LABORERS, clerks].map(|pop| served(pop) * pops.wage[pop]);
    assert_close(wages[0] + wages[1], paid);
    // Nobody in London earns anything.
    assert_close(served(LONDON_CLERKS), 0.0);
    for pop in [WIGAN_LABORERS, clerks] {
        assert_explained(pops.wealth[pop], |out| world.explain_wealth(pop, out));
    }
}

#[test]
fn a_plot_feeds_its_family_and_there_are_only_so_many() {
    let mut world = world(|defs| {
        defs.livelihoods.land.share_of_needs = 0.8;
        defs.scenario.nodes[WIGAN].plots = 1000;
    });
    a_week(&mut world);
    assert_close(world.state().pops.livings[WIGAN_LABORERS].land, 1000.0);
    assert_close(world.state().pops.livings[LONDON_CLERKS].land, 0.0);
    a_week(&mut world);
    // A fifth of the families had a plot last week, which gave them 80% of the grain they need.
    // Nobody sells any.
    let own = 0.2 * 0.8;
    let state = world.state();
    assert_close(state.pops.basic[WIGAN_LABORERS][0], own);
    assert_close(state.pops.basic[LONDON_CLERKS][0], 0.0);
    // The market hears only of the rest of 3 grain for each of 25,000 people.
    let wanted = state.nodes.market[WIGAN].demand[GRAIN];
    assert_close(wanted, 75.0 * (1.0 - own));
}

#[test]
fn a_worker_without_a_living_is_what_no_other_living_explains() {
    let mut world = world(|defs| {
        defs.scenario.nodes[WIGAN].plots = 1000;
        defs.livelihoods.soldiers.garrison_per_thousand = 50.0;
        defs.livelihoods.soldiers.professions = vec![LABORERS];
    });
    a_week(&mut world);
    // Of 5,000 workers at Wigan, the mine hired 2,000, 1,250 are soldiers, and 1,000 have a plot.
    let mut terms = Vec::new();
    let without = world.explain_unemployment(WIGAN_LABORERS, Some(&mut terms));
    assert_close(without, 1.0 - 0.4 - 0.25 - 0.2);
    let term = |cause| terms.iter().find(|t| t.cause == cause).map(|t| t.amount);
    assert_eq!(term(Cause::Building(WIGAN_MINE)), Some(-0.4));
    assert_eq!(term(Cause::Living(Livelihood::Army)), Some(-0.25));
    assert_eq!(term(Cause::Living(Livelihood::Land)), Some(-0.2));
    // The clerks of London own what they live on.
    assert_close(world.explain_unemployment(LONDON_CLERKS, None), 0.0);
    // Of all 13,000 workers of Britain, by node.
    let share = |living| world.explain_living(BRITAIN, living, None);
    assert_close(share(Livelihood::Property), 8.0 / 13.0);
    assert_close(share(Livelihood::Army), 1.25 / 13.0);
    let all: f64 = Livelihood::ALL.into_iter().map(share).sum();
    assert_close(
        all + world.explain_national_unemployment(BRITAIN, None),
        1.0,
    );
}
