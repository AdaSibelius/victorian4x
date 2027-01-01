//! Industrial eras on technologies in saves (issue #18, save version 13).

use std::sync::Arc;

use defs::TechId;
use sim::World;

use crate::common::{fixture_defs, run};

/// `era_campaign()`, written when saves were at version 13. Never regenerate it.
const SAVE_V13: &[u8] = include_bytes!("../fixtures/save_v13.bin");
const SAVE_V12: &[u8] = include_bytes!("../fixtures/save_v12.bin");

/// A short campaign whose tech tree spans multiple eras.
pub fn era_campaign() -> World {
    let mut defs = (*fixture_defs()).clone();
    // Mark the second tech as Era 2 so the fixture proves non-default eras round-trip.
    if defs.techs.len() > 1 {
        defs.techs[TechId(1)].era = 2;
    }
    // Built-in numbers of that time.
    defs.ai.statecraft.peace_years = 5.0;
    defs.diplomacy.pacts.trade.relations = 10.0;
    defs.budget.bank.normal_prices = 0.8;
    // Every store was empty on the first day, as without a reserve today (ADR-091).
    defs.economy.freight.stock_weeks = 1.0;
    let mut world = World::new(Arc::new(defs), 42);
    run(&mut world, 30);
    world
}

#[test]
fn a_version_12_save_defaults_every_tech_to_era_one() {
    let world = World::load(SAVE_V12).expect("version 12 saves stay readable");
    assert!(
        world.defs().techs.iter().all(|tech| tech.era == 1),
        "pre-era saves must default all techs to era 1"
    );
}

#[test]
fn a_version_13_save_loads_with_its_tech_eras() {
    let world = World::load(SAVE_V13).expect("version 13 saves stay readable");
    assert_eq!(world.state().days_elapsed, 30);
    assert_eq!(world.defs().techs[TechId(0)].era, 1);
    assert_eq!(world.defs().techs[TechId(1)].era, 2);
    let rerun = era_campaign();
    // Until version 16, the first week counted as one without revenue and spending.
    let mut state = rerun.state().clone();
    state.countries.averages = world.state().countries.averages.clone();
    assert_eq!(state, *world.state());
    let mut defs = (**rerun.defs()).clone();
    defs.economy.freight.stock_weeks = world.defs().economy.freight.stock_weeks;
    assert_eq!(defs, **world.defs());
}
