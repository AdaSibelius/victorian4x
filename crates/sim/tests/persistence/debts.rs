//! Debts of the first day and the chance of abolition in saves (issue #86, save version 15).

use std::sync::Arc;

use defs::BudgetDef;
use sim::World;

use crate::campaign::FRANCE;
use crate::common::{fixture_defs, run, BRITAIN};

/// `owing_campaign()`, written when saves were at version 15. Never regenerate it.
const SAVE_V15: &[u8] = include_bytes!("../fixtures/save_v15.bin");
const SAVE_V14: &[u8] = include_bytes!("../fixtures/save_v14.bin");

/// 40 days in which Britain paid interest once on debts that it had from the start, at home and in
/// France. Rivals would end bondage sooner than by the built-in rules.
pub fn owing_campaign() -> World {
    let mut defs = (*fixture_defs()).clone();
    defs.budget = BudgetDef::standard();
    defs.scenario.countries[BRITAIN].debts = vec![(BRITAIN, 3000.0), (FRANCE, 2000.0)];
    defs.ai.reforms.abolition_per_point = 0.05;
    let mut world = World::new(Arc::new(defs), 42);
    run(&mut world, 40);
    world
}

#[test]
fn a_version_15_save_loads_with_its_starting_debts_and_its_chance_of_abolition() {
    let world = World::load(SAVE_V15).expect("version 15 saves stay readable");
    assert_eq!((world.state().days_elapsed, world.state().seed), (40, 42));
    let countries = &world.defs().scenario.countries;
    let debts = [(BRITAIN, 3000.0), (FRANCE, 2000.0)];
    assert_eq!(countries[BRITAIN].debts, debts);
    assert!(countries[FRANCE].debts.is_empty());
    assert_eq!(world.defs().ai.reforms.abolition_per_point, 0.05);
    let loans = &world.state().countries.debt[BRITAIN].loans;
    assert!([BRITAIN, FRANCE]
        .iter()
        .all(|lender| loans[lender].owed > 0.0));
    let rerun = owing_campaign();
    assert_eq!(rerun.defs(), world.defs());
    // Until version 16, the first week counted as one without revenue and spending.
    let mut state = rerun.state().clone();
    state.countries.averages = world.state().countries.averages.clone();
    assert_eq!(state, *world.state());
}

#[test]
fn a_version_14_save_goes_on_with_the_debts_it_has_and_the_chance_of_its_time() {
    let mut world = World::load(SAVE_V14).expect("version 14 saves stay readable");
    let countries = world.defs().scenario.countries.iter();
    assert!(countries
        .into_iter()
        .all(|country| country.debts.is_empty()));
    // A constant in the code until then (ADR-091).
    assert_eq!(world.defs().ai.reforms.abolition_per_point, 0.02);
    let owed = |world: &World| world.explain_debt(BRITAIN, None);
    assert_eq!(owed(&world), 0.0);
    let again = World::load(&world.save()).expect("it is a version 16 save now");
    assert_eq!(again, world);
    run(&mut world, 30);
}
