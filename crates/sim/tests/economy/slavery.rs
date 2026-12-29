//! People held in slavery: what they are given, who takes the wages of their work, and how they
//! become free (ADR-059).
//!
//! 5,000 free workers live at Wigan, where the mine offers 2,000 jobs in the first week. A family
//! with one worker needs 0.3 pounds of grain a week, and is given half of it when enslaved.

use defs::{Cause, Defs, IgId, LawId, Livelihood, PopId, StartPop, WorldCommand};
use sim::World;

use crate::common::{run, BRITAIN};
use crate::conservation::money;
use crate::explain::assert_explained;
use crate::setup::*;

const LONDON_CLERKS: PopId = PopId(0);
const ENSLAVED: PopId = PopId(4);
// Positions in governance.ron.
const SLAVERY: LawId = LawId(10);
const FREE_LABOR: LawId = LawId(9);
const KEEP: f64 = 0.5 * 0.3;

/// Britain with slavery, and `size` enslaved laborers at Wigan.
fn slavery(size: u32, change: impl FnOnce(&mut Defs)) -> World {
    world(|defs| {
        defs.scenario.countries[BRITAIN].laws = vec![SLAVERY];
        defs.scenario.pops.push(StartPop {
            node: WIGAN,
            profession: LABORERS,
            size,
            enslaved: true,
        });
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
fn enslaved_people_work_first_for_their_keep_and_the_wages_due_are_shown() {
    let mut world = slavery(5000, |_| {});
    a_week(&mut world);
    let pops = &world.state().pops;
    // 1,000 of them can work, and leave 1,000 jobs to the free.
    assert_close(pops.employed[ENSLAVED], 1000.0);
    assert_close(pops.employed[WIGAN_LABORERS], 1000.0);
    let wage = pops.wage[WIGAN_LABORERS];
    assert_close(pops.wage[ENSLAVED], wage);
    let savings = &pops.savings[ENSLAVED];
    // Keep is no income, so nobody taxes it.
    assert_close(savings.keep, 1000.0 * KEEP);
    assert_close(savings.wages, 0.0);
    assert_close(savings.tax, 0.0);
    assert_explained(1000.0 * (wage - KEEP), |out| {
        world.explain_unpaid_work(ENSLAVED, out)
    });
    let mut terms = Vec::new();
    world.explain_unpaid_work(ENSLAVED, Some(&mut terms));
    assert_eq!(terms[0].cause, Cause::WagesDue);
    assert_close(terms[0].amount, 1000.0 * wage);
    assert_close(world.explain_unpaid_work(WIGAN_LABORERS, None), 0.0);
    for pop in [ENSLAVED, WIGAN_LABORERS] {
        assert_explained(pops.wealth[pop], |out| world.explain_wealth(pop, out));
    }
    assert_explained(0.0, |out| world.explain_unemployment(ENSLAVED, out));
    assert_explained(0.8, |out| world.explain_unemployment(WIGAN_LABORERS, out));
    // Of 14,000 workers in Britain.
    let share = |living| world.explain_living(BRITAIN, living, None);
    assert_close(share(Livelihood::Slavery), 1.0 / 14.0);
    assert_close(share(Livelihood::Job), 1.0 / 14.0);
    let all: f64 = Livelihood::ALL.into_iter().map(share).sum();
    let without = world.explain_national_unemployment(BRITAIN, None);
    assert_close(all + without, 1.0);
}

#[test]
fn owners_keep_those_for_whom_there_is_no_work() {
    let mut world = slavery(20_000, |_| {});
    a_week(&mut world);
    let pops = &world.state().pops;
    // The mine takes 2,000 of 4,000. All owners live in London.
    assert_close(pops.employed[ENSLAVED], 2000.0);
    assert_close(pops.savings[ENSLAVED].keep, 4000.0 * KEEP);
    assert_close(pops.savings[LONDON_CLERKS].keep, -2000.0 * KEEP);
    let wealth = pops.wealth[LONDON_CLERKS];
    assert_explained(wealth, |out| world.explain_wealth(LONDON_CLERKS, out));
    // Whom nobody hired does no work that is owed a wage.
    let wage = pops.wage[ENSLAVED];
    let unpaid = world.explain_unpaid_work(ENSLAVED, None);
    assert_close(unpaid, 2000.0 * (wage - KEEP));
}

#[test]
fn enslaved_people_cannot_leave_serve_carry_or_speak_and_their_lot_causes_unrest() {
    let mut world = slavery(20_000, |defs| {
        defs.scenario.pops[1].size = 5000;
        defs.scenario.nodes[WIGAN].plots = 5000;
        defs.livelihoods.soldiers.garrison_per_thousand = 100.0;
        defs.livelihoods.soldiers.professions = vec![LABORERS];
        defs.livelihoods.transport.professions = vec![LABORERS];
        defs.livelihoods.emigration.share_per_month = 0.5;
        defs.livelihoods.retraining.share_per_month = 0.5;
        defs.economy.population.migration_per_month = 0.5;
        // Free people who move away found a pop in London, where there is work for them.
        defs.scenario.buildings[1].node = LONDON;
    });
    weeks(&mut world, 9);
    let pops = &world.state().pops;
    assert_close(pops.size[ENSLAVED], 20_000.0);
    assert_close(pops.livings[ENSLAVED].land, 0.0);
    assert_close(pops.livings[ENSLAVED].army, 0.0);
    assert_close(pops.livings[ENSLAVED].transport, 0.0);
    assert_close(world.explain_support(ENSLAVED, IgId(0), None), 0.0);
    let mut terms = Vec::new();
    world.explain_unrest(BRITAIN, Some(&mut terms));
    let cause = Cause::Living(Livelihood::Slavery);
    let unrest = terms.iter().find(|term| term.cause == cause);
    // Half of 20,000 among 65,000 people.
    let expected = 0.5 * 20.0 / 65.0;
    assert_close(unrest.expect("they are listed").amount, expected);
    let sum: f64 = terms.iter().map(|term| term.amount).sum();
    assert_explained(sum, |out| world.explain_unrest(BRITAIN, out));
}

#[test]
fn enslaved_people_learn_no_trade_and_hold_no_office() {
    // The ironworks looks for clerks, and most laborers of Wigan have no job.
    let mut world = slavery(20_000, |defs| {
        look_for_clerks(defs);
        defs.economy.population.migration_per_month = 0.0;
        defs.scenario.pops.push(StartPop {
            node: LONDON,
            profession: CLERKS,
            size: 10_000,
            enslaved: true,
        });
    });
    run(&mut world, 31);
    let pops = &world.state().pops;
    assert!(pops.census[WIGAN_LABORERS].retrained < 0.0);
    assert_close(pops.census[ENSLAVED].retrained, 0.0);
    assert_close(pops.size[ENSLAVED], 20_000.0);
    // Clerks run the administration and do research, but not these.
    let enslaved_clerks = pops.enslaved.ids().last().expect("they are the last pop");
    assert!(pops.enslaved[enslaved_clerks] && enslaved_clerks != ENSLAVED);
    let [mut administration, mut research] = [Vec::new(), Vec::new()];
    world.explain_bureaucracy(BRITAIN, Some(&mut administration));
    world.explain_research_points(BRITAIN, Some(&mut research));
    for terms in [administration, research] {
        let provides = |pop| terms.iter().any(|term| term.cause == Cause::Pop(pop));
        assert!(provides(LONDON_CLERKS));
        assert!(!provides(enslaved_clerks));
    }
}

#[test]
fn a_law_against_slavery_frees_everyone_within_a_week_with_what_they_have() {
    // With and without free people of their trade beside them.
    for free in [25_000, 0] {
        let mut world = slavery(5000, |defs| {
            if free == 0 {
                defs.scenario.pops[1].node = LONDON;
            }
        });
        a_week(&mut world);
        let (country, law) = (BRITAIN, FREE_LABOR);
        let abolish = WorldCommand::EnactLaw { country, law };
        assert_eq!(world.submit(abolish), Ok(()));
        let before = &world.state().pops;
        let people: f64 = before.size.iter().sum();
        assert!(before.wealth[ENSLAVED] > 0.0);
        a_week(&mut world);
        let pops = &world.state().pops;
        assert_eq!((pops.size[ENSLAVED], pops.wealth[ENSLAVED]), (0.0, 0.0));
        assert_close(pops.size.iter().sum(), people);
        let freed = if free == 0 { PopId(5) } else { WIGAN_LABORERS };
        assert_eq!((pops.node[freed], pops.enslaved[freed]), (WIGAN, false));
        assert_close(pops.size[freed], f64::from(free) + 5000.0);
        assert_close(pops.census[freed].freed, 5000.0);
        for pop in [freed, ENSLAVED] {
            assert_explained(pops.size[pop], |out| world.explain_pop_size(pop, out));
            assert_explained(pops.wealth[pop], |out| world.explain_wealth(pop, out));
        }
        assert_close(world.explain_unpaid_work(ENSLAVED, None), 0.0);
        // They are paid like everyone from now on.
        assert!(pops.savings[freed].wages > 0.0);
        let back = WorldCommand::EnactLaw {
            country,
            law: SLAVERY,
        };
        let refused = Err(sim::CommandRejection::BringsBackBondage);
        assert_eq!(world.submit(back), refused);
    }
}
