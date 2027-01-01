//! Who lends to states, on what terms, and what happens to one that does not pay.

use defs::{Cause, Interrupt};
use sim::CommandRejection;

use super::*;
use crate::conservation::money;

/// Britain has 1,300 pounds, so it starts as if it spent and earned 100 a week. The 40,000 clerks
/// of London have 6,400 pounds, and the 20,000 in Paris half of that.
pub fn lenders(change: impl FnOnce(&mut Defs)) -> World {
    still(|defs| {
        defs.budget.bonds.lending_share = 0.2;
        defs.scenario.buildings.clear();
        for country in defs.scenario.countries.iter_mut() {
            country.treasury = 1300.0;
        }
        defs.scenario.pops.push(StartPop {
            node: PARIS,
            profession: CLERKS,
            size: 20_000,
            enslaved: false,
        });
        change(defs);
    })
}

fn borrow(world: &mut World, pounds: u32) {
    let country = BRITAIN;
    order(world, WorldCommand::Borrow { country, pounds });
    run(world, 1);
}

fn owed(world: &World) -> [f64; 2] {
    [BRITAIN, FRANCE].map(|lender| world.explain_bonds(BRITAIN, lender, None))
}

#[test]
fn owners_at_home_lend_first_and_those_abroad_the_rest() {
    let mut world = lenders(|_| {});
    let before = money(world.state());
    borrow(&mut world, 1500);
    // A fifth of 6,400, and what is missing.
    let [home, abroad] = owed(&world);
    assert_close(home, 1280.0);
    assert_close(abroad, 220.0);
    let state = world.state();
    assert_close(state.pops.wealth[LONDON_CLERKS], 6400.0 - 1280.0);
    assert_close(state.pops.savings[LONDON_CLERKS].lent, -1280.0);
    assert_close(state.countries.treasury[BRITAIN], 1300.0 + 1500.0);
    assert_close(posted(&world, Posting::Borrowing), 1500.0);
    assert_close(money(state), before);
    assert_explained(1500.0, |out| world.explain_debt(BRITAIN, out));
    // Of 5,200 pounds of revenue.
    assert_explained(1500.0 / 5200.0, |out| {
        world.explain_debt_years(BRITAIN, out)
    });
}

#[test]
fn owners_lend_a_fifth_of_their_savings_a_week_however_often_they_are_asked() {
    let mut world = lenders(|defs| defs.budget.reserve.borrow_below = 0.0);
    borrow(&mut world, 1040);
    borrow(&mut world, 520);
    assert_close(owed(&world)[0], 1280.0);
    assert_close(owed(&world)[1], 280.0);
    // A week later they lend a fifth of what is left.
    run(&mut world, 7);
    let savings = world.state().pops.wealth[LONDON_CLERKS];
    let before = owed(&world)[0];
    borrow(&mut world, 5000);
    assert_close(owed(&world)[0] - before, savings / 5.0);
}

#[test]
fn owners_lend_a_fifth_of_their_savings_a_week_to_all_states_together() {
    let mut world = lenders(|_| {});
    let country = FRANCE;
    for country in [BRITAIN, country] {
        let pounds = 5000;
        order(&mut world, WorldCommand::Borrow { country, pounds });
    }
    run(&mut world, 1);
    let state = world.state();
    assert_close(state.pops.wealth[LONDON_CLERKS], 0.8 * 6400.0);
    let paris = state.pops.node.ids().last().expect("the clerks of Paris");
    assert_close(state.pops.wealth[paris], 0.8 * 3200.0);
}

#[test]
fn an_enemy_lends_nothing() {
    let mut world = lenders(|_| {});
    let demands = defs::Demands::new(&[defs::Demand::Reparations]).expect("it is one");
    let play = WorldCommand::StartPlay {
        country: BRITAIN,
        target: FRANCE,
        demands,
    };
    order(&mut world, play);
    run(&mut world, 1);
    let (country, war) = (BRITAIN, defs::WarId(0));
    order(&mut world, WorldCommand::DeclareWar { country, war });
    run(&mut world, 1);
    borrow(&mut world, 1500);
    assert_eq!(owed(&world), [1280.0, 0.0]);
}

#[test]
fn a_state_in_debt_pays_more_for_new_loans() {
    let mut world = lenders(|_| {});
    let asked = |world: &World| world.explain_interest_asked(BRITAIN, None);
    assert_close(asked(&world), 0.03);
    borrow(&mut world, 1040);
    // A fifth of a year of revenue, at a quarter of a point for each.
    assert_close(asked(&world), 0.03 + 0.0025 * 0.2);
    assert_explained(asked(&world), |out| {
        world.explain_interest_asked(BRITAIN, out)
    });
    // The loans of one lender are kept as one, at their mean.
    borrow(&mut world, 208);
    let mean = (1040.0 * 0.03 + 208.0 * 0.0305) / 1248.0;
    let paid = world.explain_bond_interest(BRITAIN, BRITAIN, None);
    assert_close(paid, mean);
}

#[test]
fn every_month_lenders_get_a_twelfth_of_their_interest_and_are_taxed_on_it() {
    let mut world = lenders(|_| {});
    borrow(&mut world, 1200);
    set_rate(&mut world, Rate::IncomeTax, 500);
    while world.state().date < defs::Date::new(1836, 2, 1).expect("a date") {
        run(&mut world, 1);
    }
    let due = owed(&world)[0] * 0.03 / 12.0;
    assert_close(posted(&world, Posting::Interest), -due);
    assert_close(posted(&world, Posting::IncomeTax), due / 2.0);
    let savings = &world.state().pops.savings[LONDON_CLERKS];
    assert_close(savings.tax, -due / 2.0);
}

#[test]
fn a_state_short_of_its_reserve_sells_bonds_to_fill_it() {
    // 2,500 laborers at Wigan are officials, at 0.325 pounds a week.
    let mut world = lenders(|defs| {
        defs.livelihoods.officials.per_thousand = 100.0;
        defs.livelihoods.officials.professions = vec![LABORERS];
    });
    weeks(&mut world, 1);
    assert_eq!(owed(&world), [0.0, 0.0]);
    assert_close(world.state().countries.treasury[BRITAIN], 487.5);
    weeks(&mut world, 1);
    // Spending averaged 100 * 25 / 26 after a week without any, and then 812.5 count for a 26th.
    let average = 100.0 * 25.0 / 26.0;
    let average = average + (812.5 - average) / 26.0;
    assert_close(world.explain_reserve(BRITAIN, None), 13.0 * average);
    let reserve = world.explain_reserve(BRITAIN, None);
    assert_explained(reserve, |out| world.explain_reserve(BRITAIN, out));
    assert_close(posted(&world, Posting::Borrowing), 13.0 * average - 487.5);
}

#[test]
fn a_state_with_more_than_it_wants_to_keep_buys_bonds_back() {
    let mut world = lenders(|_| {});
    borrow(&mut world, 1400);
    let before = owed(&world);
    run(&mut world, 6);
    // It has 2,700. Its reserve is now 13 weeks of 100 * 25 / 26, and it repays a 20th of the rest.
    let paid = 0.05 * (2700.0 - 1250.0);
    assert_close(posted(&world, Posting::Repayment), -paid);
    let after = owed(&world);
    for lender in [0, 1] {
        assert_close(after[lender], before[lender] * (1.0 - paid / 1400.0));
    }
    let country = BRITAIN;
    order(
        &mut world,
        WorldCommand::Repay {
            country,
            pounds: 5000,
        },
    );
    run(&mut world, 1);
    assert_eq!(world.explain_debt(BRITAIN, None), 0.0);
    assert!(world.state().countries.debt[BRITAIN].loans.is_empty());
    let again = world.submit(WorldCommand::Repay { country, pounds: 1 });
    assert_eq!(again, Err(CommandRejection::NoDebt));
}

/// Britain spends all it has on officials, and collects no taxes.
fn spendthrift() -> World {
    let mut world = lenders(|defs| {
        defs.livelihoods.officials.per_thousand = 100.0;
        defs.livelihoods.officials.professions = vec![LABORERS];
        // Owners at home are not enough.
        defs.scenario.pops[0].size = 10_000;
        defs.scenario.countries[FRANCE].treasury = 1e6;
    });
    borrow(&mut world, 1000);
    world
}

#[test]
fn a_state_that_pays_no_interest_for_six_months_is_bankrupt() {
    let mut world = spendthrift();
    let relations = |world: &World| world.explain_relations(BRITAIN, FRANCE, None);
    let approval = |world: &World| {
        let mut terms = Vec::new();
        world.explain_approval(BRITAIN, defs::IgId(0), Some(&mut terms));
        let ours = terms.iter().find(|term| term.cause == Cause::Bankruptcy);
        ours.map(|term| term.amount)
    };
    let mut before = world.clone();
    let bankrupt = |world: &World| world.state().countries.debt[BRITAIN].bankruptcies > 0;
    let mut missed = 0;
    while !bankrupt(&world) {
        assert!(world.state().days_elapsed < 3 * 365, "it still pays");
        before = world.clone();
        run(&mut world, 1);
        missed = before.state().countries.debt[BRITAIN].months_missed;
    }
    assert_eq!(missed, 5);
    let happened = world.state().log.last().map(|entry| entry.interrupt);
    assert_eq!(happened, Some(Interrupt::Bankrupt(BRITAIN)));
    // Half of it is written off.
    let debt = |world: &World| world.explain_debt(BRITAIN, None);
    assert!(debt(&before) > 1.0);
    assert_close(debt(&world), debt(&before) / 2.0);
    assert!((relations(&before) - relations(&world) - 20.0).abs() < 1.0);
    let country = BRITAIN;
    let refused = world.submit(WorldCommand::Borrow { country, pounds: 1 });
    assert_eq!(refused, Err(CommandRejection::NoCredit));

    let day = world.state().days_elapsed;
    assert_eq!(
        world.state().countries.debt[BRITAIN].shut_until,
        day + 5 * 365
    );
    // Workingmen are the creditors of this small world.
    assert_eq!(approval(&before), None);
    run(&mut world, 31);
    assert_eq!(approval(&world), Some(-2.5));
    // The next loan would cost two points more.
    let mut terms = Vec::new();
    world.explain_interest_asked(BRITAIN, Some(&mut terms));
    let past = terms
        .iter()
        .find(|term| term.cause == Cause::PastBankruptcies);
    assert_close(past.expect("it counts").amount, 0.02);
}

#[test]
fn a_state_without_debt_starts_over_with_the_months_it_missed() {
    let mut world = still(|defs| {
        defs.budget.bonds.lending_share = 0.2;
        defs.budget.reserve.borrow_below = 0.0;
        defs.budget.rates.schools.most = 1000.0;
        defs.livelihoods.officials.professions = vec![LABORERS];
        defs.scenario.countries[BRITAIN].treasury = 1000.0;
    });
    borrow(&mut world, 50);
    // Teachers get all that Britain has.
    set_rate(&mut world, Rate::Schools, i16::MAX);
    let missed = |world: &World| world.state().countries.debt[BRITAIN].months_missed;
    while missed(&world) == 0 {
        assert!(world.state().days_elapsed < 365, "it still pays");
        run(&mut world, 1);
    }
    // Within the same month, taxes pay for all of the debt.
    set_rate(&mut world, Rate::Schools, 0);
    set_rate(&mut world, Rate::IncomeTax, 1000);
    run(&mut world, 14);
    let (country, pounds) = (BRITAIN, 1000);
    order(&mut world, WorldCommand::Repay { country, pounds });
    run(&mut world, 1);
    assert_eq!(world.explain_debt(BRITAIN, None), 0.0);
    assert_eq!(missed(&world), 1);
    run(&mut world, 31);
    assert_eq!(missed(&world), 0);
}

#[test]
fn nobody_lends_more_than_twenty_years_of_revenue() {
    let mut world = lenders(|defs| defs.budget.bonds.most_years = 0.2);
    borrow(&mut world, 1040);
    let country = BRITAIN;
    let refused = world.submit(WorldCommand::Borrow { country, pounds: 1 });
    assert_eq!(refused, Err(CommandRejection::NoCredit));
}
