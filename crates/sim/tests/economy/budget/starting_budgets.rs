//! What states count as their usual revenue and spending from the first day on (issue #89).

use defs::WeeklyBudget;

use super::bonds::lenders;
use super::*;

/// Britain has 1,300 pounds and owes 5,200. It is said to take in 50 pounds a week and to spend 80.
fn measured(change: impl FnOnce(&mut Defs)) -> World {
    lenders(|defs| {
        let britain = &mut defs.scenario.countries[BRITAIN];
        britain.debts = vec![(BRITAIN, 5200.0)];
        britain.weekly = Some(WeeklyBudget {
            revenue: 50.0,
            regular_spending: 80.0,
        });
        change(defs);
    })
}

#[test]
fn the_budget_of_the_scenario_says_what_a_debt_is_worth_and_how_much_to_keep() {
    let world = measured(|_| {});
    // 52 weeks of 50 pounds are 2,600, and 13 of 80 are 1,040.
    assert_close(world.explain_debt_years(BRITAIN, None), 2.0);
    assert_close(world.explain_reserve(BRITAIN, None), 1040.0);
    let interest = world.explain_bond_interest(BRITAIN, BRITAIN, None);
    assert_close(interest, 0.03 + 0.0025 * 2.0);
    // Nobody measured France: 1,300 pounds count as 13 weeks of what it takes in and spends.
    assert_close(world.explain_reserve(FRANCE, None), 1300.0);
}

#[test]
fn the_first_week_in_which_nobody_is_paid_does_not_count_and_every_later_one_does() {
    // 2,500 laborers at Wigan are officials, at 0.325 pounds a week.
    let mut world = measured(|defs| {
        defs.livelihoods.officials.per_thousand = 100.0;
        defs.livelihoods.officials.professions = vec![LABORERS];
    });
    let averages = |world: &World| {
        let averages = world.state().countries.averages[BRITAIN];
        [averages.revenue, averages.regular_spending]
    };
    weeks(&mut world, 1);
    assert_eq!(averages(&world), [50.0, 80.0]);
    weeks(&mut world, 1);
    let [revenue, spending] = averages(&world);
    assert_close(revenue, 50.0 - 50.0 / 26.0);
    assert_close(spending, 80.0 + (812.5 - 80.0) / 26.0);
}
