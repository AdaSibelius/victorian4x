//! Debts from before the first day (issue #86, ADR-092).

use defs::Cause;

use super::bonds::lenders;
use super::*;
use crate::conservation::money;

const HOME: f64 = 3000.0;
const ABROAD: f64 = 2000.0;

/// Britain, which earns 100 pounds a week, owes some to its own clerks and some to those of Paris.
fn indebted() -> World {
    lenders(|defs| {
        defs.scenario.countries[BRITAIN].debts = vec![(BRITAIN, HOME), (FRANCE, ABROAD)];
    })
}

/// To the first of February, when interest is paid.
fn a_month(mut world: World) -> World {
    run(&mut world, 31);
    world
}

#[test]
fn debts_of_the_first_day_are_owed_without_any_money_changing_hands() {
    let (world, debtless) = (indebted(), lenders(|_| {}));
    let bonds = |lender| world.explain_bonds(BRITAIN, lender, None);
    assert_eq!([BRITAIN, FRANCE].map(bonds), [HOME, ABROAD]);
    assert_eq!(world.explain_debt(FRANCE, None), 0.0);
    assert_eq!(money(world.state()), money(debtless.state()));
    assert_eq!(
        world.state().countries.treasury,
        debtless.state().countries.treasury
    );
    assert_eq!(world.state().pops, debtless.state().pops);
    // What lenders ask of a state that owes 5,000 pounds and takes in 5,200 a year.
    for lender in [BRITAIN, FRANCE] {
        let interest = world.explain_bond_interest(BRITAIN, lender, None);
        assert_close(interest, 0.03 + 0.0025 * 5000.0 / 5200.0);
    }
}

#[test]
fn interest_on_them_goes_from_the_treasury_to_the_owners_of_each_lender() {
    let (world, debtless) = (a_month(indebted()), a_month(lenders(|_| {})));
    let monthly = (0.03 + 0.0025 * 5000.0 / 5200.0) / 12.0;
    assert_close(
        posted(&world, Posting::Interest),
        -(HOME + ABROAD) * monthly,
    );
    let mut terms = Vec::new();
    world.explain_posting(BRITAIN, Posting::Interest, Some(&mut terms));
    let paid: Vec<_> = terms.iter().map(|term| (term.cause, term.amount)).collect();
    assert_eq!(paid.len(), 2);
    for ((cause, pounds), (lender, owed)) in
        paid.into_iter().zip([(BRITAIN, HOME), (FRANCE, ABROAD)])
    {
        assert_eq!(cause, Cause::LentBy(lender));
        assert_close(pounds, -owed * monthly);
    }
    // Nobody taxes it here.
    let paris = world.state().pops.node.ids().last().expect("its clerks");
    for (pop, owed) in [(LONDON_CLERKS, HOME), (paris, ABROAD)] {
        let wealth = |world: &World| world.state().pops.wealth[pop];
        assert_close(wealth(&world) - wealth(&debtless), owed * monthly);
    }
    assert_close(money(world.state()), money(debtless.state()));
}
