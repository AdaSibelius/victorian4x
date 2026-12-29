//! Laws set what a government may do, and take effect the next day.

use defs::WorldCommand;
use sim::CommandRejection;

use super::*;
use crate::common::run;
use crate::setup::*;

fn tariff(permille: u16) -> WorldCommand {
    WorldCommand::SetTariff {
        country: BRITAIN,
        partner: FRANCE,
        good: COAL,
        permille,
    }
}

fn tax(permille: u16) -> WorldCommand {
    let country = BRITAIN;
    WorldCommand::SetIncomeTax { country, permille }
}

#[test]
fn a_new_law_moves_forbidden_rates_to_the_nearest_one_it_allows() {
    let mut world = world(|_| ());
    order(&mut world, tariff(5000));
    run(&mut world, 1);
    enact(&mut world, CLOSED_PORTS);
    // The law allows 50% to 1000%. Coal is taxed at 500%, everything else at 10%.
    let state = world.state();
    assert_eq!(*state.countries.tariffs[BRITAIN][FRANCE], [0.1, 5.0, 0.1]);
    assert_eq!(state.countries.laws[BRITAIN].trade, OPEN_PORTS);
    run(&mut world, 1);
    let state = world.state();
    assert_eq!(*state.countries.tariffs[BRITAIN][FRANCE], [0.5, 5.0, 0.5]);
    assert_eq!(state.countries.laws[BRITAIN].trade, CLOSED_PORTS);
    assert_eq!(*state.countries.tariffs[FRANCE][BRITAIN], [0.1, 0.1, 0.1]);
    assert_eq!(state.countries.laws[FRANCE].trade, OPEN_PORTS);
    // Its limits are gone with it, but not what they did.
    enact(&mut world, OPEN_PORTS);
    run(&mut world, 1);
    let state = world.state();
    assert_eq!(*state.countries.tariffs[BRITAIN][FRANCE], [0.5, 5.0, 0.5]);
}

#[test]
fn a_new_taxation_law_lowers_a_tax_that_is_too_high_for_it() {
    let mut world = world(|defs| defs.governance.laws[LOW_TAX].unlocked_by = None);
    enact(&mut world, LOW_TAX);
    run(&mut world, 1);
    // From 10% to the 5% that the law allows. France has its own laws.
    let rates = &world.state().countries.rates;
    let taxes = [BRITAIN, FRANCE].map(|country| rates[country].income_tax);
    assert_eq!(taxes, [0.05, 0.1]);
}

#[test]
fn a_rate_against_the_law_is_refused() {
    let refused = Err(CommandRejection::AgainstTheLaw);
    let mut world = world(|defs| defs.governance.laws[LOW_TAX].unlocked_by = None);
    enact(&mut world, CLOSED_PORTS);
    enact(&mut world, LOW_TAX);
    // Orders of the same day pass, since the laws are not in force yet, but have to obey them.
    order(&mut world, tariff(0));
    order(&mut world, tax(400));
    run(&mut world, 1);
    let countries = &world.state().countries;
    assert_eq!(countries.tariffs[BRITAIN][FRANCE][COAL], 0.5);
    assert_eq!(countries.rates[BRITAIN].income_tax, 0.05);

    assert_eq!(world.submit(tariff(499)), refused);
    assert_eq!(world.submit(tariff(500)), Ok(()));
    assert_eq!(world.submit(tax(51)), refused);
    assert_eq!(world.submit(tax(50)), Ok(()));
}

#[test]
fn a_law_needs_its_tech_and_can_be_enacted_once() {
    let mut world = world(|_| ());
    let before = world.state_hash();
    let cases = [
        (
            BRITAIN,
            LOW_TAX,
            CommandRejection::MissingTech(super::HOT_BLAST),
        ),
        (BRITAIN, OPEN_PORTS, CommandRejection::LawInForce),
        (BRITAIN, SERFDOM, CommandRejection::BringsBackBondage),
        (BRITAIN, SLAVERY, CommandRejection::BringsBackBondage),
        (BRITAIN, LawId(11), CommandRejection::UnknownLaw),
        (CountryId(2), CLOSED_PORTS, CommandRejection::UnknownCountry),
    ];
    for (country, law, rejection) in cases {
        let command = WorldCommand::EnactLaw { country, law };
        assert_eq!(world.submit(command), Err(rejection));
    }
    assert_eq!(world.state_hash(), before);
}
