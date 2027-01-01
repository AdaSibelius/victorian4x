//! Starting budgets, subsidies, and charters of rivals in saves (issue #89, save version 16).

use std::sync::Arc;

use defs::{AiDef, CompanyId, IndustryId, WeeklyBudget};
use sim::World;

use crate::campaign::FRANCE;
use crate::common::{run, BRITAIN};
use crate::companies::incorporated_defs;

/// `favoring_campaign()`, written when saves were at version 16. Never regenerate it.
const SAVE_V16: &[u8] = include_bytes!("../fixtures/save_v16.bin");
const SAVE_V15: &[u8] = include_bytes!("../fixtures/save_v15.bin");

const MINERS: CompanyId = CompanyId(2);
const MINING: IndustryId = IndustryId(0);

/// Five months in which Britain, a rival here, pays more and more of what companies build, and sells its
/// miners a charter, because it wants to hold far more than it has.
pub fn favoring_campaign() -> World {
    let mut defs = incorporated_defs();
    defs.ai.enabled = true;
    defs.scenario.player = Some(FRANCE);
    defs.scenario.countries[BRITAIN].weekly = Some(BUDGET);
    defs.ai.companies.subsidy.step = 0.02;
    defs.ai.companies.charters.sell_at_reserve = 1000.0;
    let mut world = World::new(Arc::new(defs), 42);
    run(&mut world, 150);
    world
}

const BUDGET: WeeklyBudget = WeeklyBudget {
    revenue: 2000.0,
    regular_spending: 1000.0,
};
#[test]
fn a_version_16_save_loads_with_its_starting_budget_its_subsidy_and_its_charter() {
    let world = World::load(SAVE_V16).expect("version 16 saves stay readable");
    let state = world.state();
    assert_eq!((state.days_elapsed, state.seed), (150, 42));
    let countries = &world.defs().scenario.countries;
    assert_eq!(countries[BRITAIN].weekly, Some(BUDGET));
    assert_eq!(countries[FRANCE].weekly, None);
    let plans = &world.defs().ai.companies;
    assert_eq!(plans.subsidy.step, 0.02);
    assert_eq!(plans.charters.sell_at_reserve, 1000.0);
    // Four steps, on the first of February to May.
    assert_eq!(state.countries.rates[BRITAIN].subsidy, 0.08);
    // Sold on the day they were founded, 31 days after the start, for ten years.
    let charter = state.companies.charters[&(BRITAIN, MINING)];
    assert_eq!((charter.company, charter.until), (MINERS, 31 + 3650));
    assert_eq!(world, favoring_campaign());
}

#[test]
fn rivals_of_a_version_15_save_do_for_companies_what_the_built_in_rules_say() {
    let world = World::load(SAVE_V15).expect("version 15 saves stay readable");
    assert_eq!(world.defs().ai.companies, AiDef::standard().companies);
    let mut countries = world.defs().scenario.countries.iter();
    assert!(countries.all(|country| country.weekly.is_none()));
    // What they earn and spend by now is their own, and not guessed again.
    let averages = &world.state().countries.averages;
    let again = World::load(&world.save()).expect("it is a version 16 save now");
    assert_eq!(&again.state().countries.averages, averages);
    assert_eq!(again, world);
}
