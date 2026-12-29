//! Each country sets its own income tax.

use defs::{CountryId, Posting, Rate, WorldCommand};
use sim::{CommandRejection, World};

use crate::common::BRITAIN;
use crate::setup::*;

const FRANCE: CountryId = CountryId(1);

fn set_tax(country: CountryId, permille: u16) -> WorldCommand {
    WorldCommand::SetIncomeTax { country, permille }
}

/// Pounds of income and of tax on it in the last week, of all pops of a country.
fn income_and_tax(world: &World, country: CountryId) -> (f64, f64) {
    let state = world.state();
    let ours = state
        .pops
        .node
        .ids()
        .filter(|pop| state.nodes.owner[state.pops.node[*pop]] == Some(country));
    ours.map(|pop| &state.pops.savings[pop])
        .fold((0.0, 0.0), |(income, tax), s| {
            (income + s.wages + s.dividends + s.freight, tax - s.tax)
        })
}

#[test]
fn a_tax_takes_its_share_of_all_income_in_its_own_country_only() {
    let mut world = world(staff_the_ironworks);
    assert_eq!(world.submit(set_tax(BRITAIN, 400)), Ok(()));
    weeks(&mut world, 2);
    // The fixture's budget.ron starts every country at its own rate.
    let start = world.defs().budget.rates.income_tax.start;
    assert!(start < 0.4);
    for (country, rate) in [(BRITAIN, 0.4), (FRANCE, start)] {
        let (income, tax) = income_and_tax(&world, country);
        assert!(income > 0.0);
        assert_close(tax, income * rate);
        let posted = world.explain_posting(country, Posting::IncomeTax, None);
        assert_close(posted, tax);
        assert_close(world.explain_rate(country, Rate::IncomeTax, None), rate);
    }
}

#[test]
fn a_tax_above_all_income_is_refused() {
    let mut world = world(|_| {});
    let refused = world.submit(set_tax(BRITAIN, 1001));
    assert_eq!(refused, Err(CommandRejection::TaxAboveIncome));
    let refused = world.submit(set_tax(CountryId(2), 100));
    assert_eq!(refused, Err(CommandRejection::UnknownCountry));
    assert_eq!(world.submit(set_tax(BRITAIN, 1000)), Ok(()));
}
