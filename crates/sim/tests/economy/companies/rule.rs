//! What states can do to companies: laws, taxes, subsidies, and charters.

use defs::{Cause, Rate, WorldCommand};
use sim::CommandRejection;

use super::*;
use crate::explain::assert_explained;

fn enact(world: &mut World, law: LawId) {
    let country = BRITAIN;
    assert_eq!(
        world.submit(WorldCommand::EnactLaw { country, law }),
        Ok(())
    );
}

fn set(world: &mut World, rate: Rate, thousandths: i16) {
    let order = WorldCommand::SetRate {
        country: BRITAIN,
        rate,
        thousandths,
    };
    assert_eq!(world.submit(order), Ok(()));
}

/// The only mine of a country, run by a company that does not grow. People want far more than the 30
/// units that it can make.
fn monopoly() -> World {
    let mut world = mining(|defs| {
        defs.companies.growth.payback_weeks = 0.0;
        defs.scenario.buildings[0].level = 1;
        defs.economy.population.savings_weeks = 500.0;
    });
    until(&mut world, 20, is_founded);
    world
}

#[test]
fn a_company_that_rules_a_market_holds_back_output_unless_the_law_forbids_it() {
    let mut free = monopoly();
    let mut regulated = free.clone();
    enact(&mut regulated, REGULATED);
    weeks(&mut free, 12);
    weeks(&mut regulated, 12);
    assert_explained(1.0, |out| free.explain_market_share(MINERS, COAL, out));
    // 0.375 * (1 - 0.6) = 0.15, but no more than 0.12.
    assert_explained(0.12, |out| free.explain_held_back(MINERS, COAL, out));
    assert_explained(0.0, |out| regulated.explain_held_back(MINERS, COAL, out));
    let [less, all] = [&free, &regulated].map(|w| w.explain_output(WIGAN_MINE, COAL, None));
    assert!((all - 30.0).abs() < 0.01, "{all}");
    assert!((less - 0.88 * 30.0).abs() < 0.1, "{less}");
    let price = |world: &World| world.state().nodes.market[WIGAN].price[COAL];
    assert!(price(&free) >= price(&regulated));
}

#[test]
fn a_tax_on_profits_takes_its_share_of_what_a_business_passes_on() {
    let mut untaxed = monopoly();
    let mut world = untaxed.clone();
    set(&mut world, Rate::ProfitTax, 200);
    weeks(&mut world, 1);
    weeks(&mut untaxed, 1);
    let state = world.state();
    let passed_on = state.companies.accounts[MINERS].passed_on;
    assert!(passed_on > 0.0);
    assert_close(
        passed_on,
        untaxed.state().companies.accounts[MINERS].passed_on,
    );
    assert_explained(0.2 * passed_on, |out| {
        world.explain_company_tax(MINERS, out)
    });
    assert_explained(0.2 * passed_on, |out| {
        world.explain_posting(BRITAIN, Posting::ProfitTax, out)
    });
    let dividends = |world: &World| -world.state().companies.accounts[MINERS].dividends;
    assert!(dividends(&world) < dividends(&untaxed));
}

#[test]
fn a_business_of_local_owners_pays_the_tax_too() {
    let mut world = mining(|defs| defs.companies.founding.rivals = 0);
    weeks(&mut world, 6);
    set(&mut world, Rate::ProfitTax, 250);
    weeks(&mut world, 1);
    let state = world.state();
    let dividends: f64 = state.pops.savings.iter().map(|s| s.dividends).sum();
    let tax = posted(&world, Posting::ProfitTax);
    // The owners got the other three quarters.
    assert!(tax > 0.0);
    assert_close(tax, dividends / 3.0);
}

#[test]
fn a_subsidy_pays_its_share_of_what_a_company_builds() {
    let mut world = mining(|_| {});
    until(&mut world, 20, is_founded);
    set(&mut world, Rate::Subsidy, 400);
    let spent = |world: &World| -world.state().companies.accounts[MINERS].expansion;
    until_the_day(&mut world, 60, |world| spent(world) > 0.0);
    let subsidies = -posted(&world, Posting::Subsidies);
    assert_close(subsidies, spent(&world) * 0.4 / 0.6);
}

#[test]
fn the_law_limits_how_many_places_a_partnership_has() {
    let grown = |law: Option<LawId>| {
        let mut world = mining(|defs| {
            defs.governance.laws[LawId(11)].effect = defs::LawEffect::Business {
                sites: Some(1),
                holds_back: true,
                state_share: 0.0,
            };
        });
        if let Some(law) = law {
            enact(&mut world, law);
        }
        weeks(&mut world, 60);
        places(&world).len()
    };
    assert_eq!(grown(None), 1);
    assert_eq!(grown(Some(STOCK)), 2);
}

#[test]
fn a_state_with_a_share_in_companies_gets_its_part_of_the_dividends() {
    let mut world = monopoly();
    enact(&mut world, HALF_STATE);
    weeks(&mut world, 3);
    let dividends = -world.state().companies.accounts[MINERS].dividends;
    assert!(dividends > 0.0);
    assert_explained(0.5 * dividends, |out| {
        world.explain_posting(BRITAIN, Posting::StateDividends, out)
    });
}

#[test]
fn a_charter_costs_a_share_of_the_company_and_keeps_everyone_else_out() {
    let mut world = monopoly();
    let grant = |company| WorldCommand::GrantCharter {
        country: BRITAIN,
        company,
    };
    let unknown = Err(CommandRejection::UnknownCompany);
    assert_eq!(world.submit(grant(CompanyId(0))), unknown, "a carrier");
    assert_eq!(world.submit(grant(CompanyId(9))), unknown);
    let abroad = WorldCommand::GrantCharter {
        country: FRANCE,
        company: MINERS,
    };
    assert_eq!(world.submit(abroad), unknown);

    let before = money(world.state());
    let worth = world.explain_company_worth(MINERS, None);
    // The fixture asks for 5% of what the company is worth.
    assert_explained(0.05 * worth, |out| world.explain_charter_fee(MINERS, out));
    assert_eq!(world.submit(build(LONDON, COAL_MINE)), Ok(()));
    assert_eq!(world.submit(grant(MINERS)), Ok(()));
    run(&mut world, 1);
    assert_close(posted(&world, Posting::CharterFees), 0.05 * worth);
    assert_close(money(world.state()), before);
    assert_explained(10.0 * 365.0, |out| world.explain_charter_days(MINERS, out));

    let taken = Err(CommandRejection::Chartered);
    assert_eq!(world.submit(grant(MINERS)), taken);
    assert_eq!(world.submit(build(LONDON, COAL_MINE)), taken);
    // Another level of a place that is there opens nothing.
    assert_eq!(world.submit(build(WIGAN, COAL_MINE)), Ok(()));
}

#[test]
fn the_worth_of_a_company_is_what_it_and_its_places_have() {
    let world = monopoly();
    let mut terms = Vec::new();
    let worth = world.explain_company_worth(MINERS, Some(&mut terms));
    let state = world.state();
    let cash = state.companies.cash[MINERS] + state.buildings.cash[WIGAN_MINE];
    // A mine has no equipment.
    assert_close(worth, cash);
    assert!(terms.iter().any(|term| term.cause == Cause::Businesses));
}
