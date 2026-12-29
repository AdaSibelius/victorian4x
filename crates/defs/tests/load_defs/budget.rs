//! Taxes, bonds, and banks: their built-in rules, and numbers that cannot be meant.

use defs::{load_defs, BudgetDef, CountryId, DefsError, Rate};

use crate::fixture::{copy_of_valid, load_with};

const FILE: &str = "budget.ron";
/// The start of the entry of France, which has no rates of its own in the fixture.
const FRANCE: &str = "treasury: 50000.0,";

#[test]
fn a_directory_without_a_budget_gets_the_built_in_one() {
    let dir = copy_of_valid("no_budget");
    std::fs::remove_file(dir.join(FILE)).expect("the copy has one");
    let defs = load_defs(&dir).expect("the file is optional");
    assert_eq!(defs.budget, BudgetDef::standard());
}

#[test]
fn numbers_outside_their_range_are_rejected() {
    let cases = [
        // Rates: above the most, and below the least.
        ("income_tax: (start: 0.1", "income_tax: (start: 1.1"),
        ("price_goal: (start: 0.0", "price_goal: (start: -0.02"),
        ("speed: 0.1", "speed: 1.0"),
        // A step beyond what the rate allows.
        ("most: 0.6, step", "most: 5.5, step"),
        ("most: 0.25, step: 0.01", "most: 0.01, step: 0.01"),
        ("(rate: LandTax", "(rate: IncomeTax"),
        ("usual_relief: 0.0", "usual_relief: 0.6"),
        ("weeks: 13.0", "weeks: -1.0"),
        ("average_weeks: 26.0", "average_weeks: 0.5"),
        ("borrow_below: 0.5", "borrow_below: 1.5"),
        ("repay_above: 1.5", "repay_above: 0.9"),
        ("interest: 0.03", "interest: NaN"),
        // Below what a state without debt pays.
        ("most_interest: 0.12", "most_interest: 0.02"),
        ("lending_share: 0.0", "lending_share: 1.0"),
        ("patience_months: 6", "patience_months: 0"),
        ("kept_after_bankruptcy: 0.5", "kept_after_bankruptcy: 1.0"),
        ("learning: 0.5", "learning: -0.5"),
        ("normal_prices: 0.8", "normal_prices: 0.0"),
        ("price_level_speed: 0.0", "price_level_speed: 1.0"),
        ("most_notes: 0.0", "most_notes: 1.0"),
        ("most_change: 0.01", "most_change: inf"),
    ];
    for (number, (from, to)) in cases.into_iter().enumerate() {
        let error = load_with(&format!("budget_{number}"), FILE, from, to);
        let error = error.expect_err(to).to_string();
        assert!(error.contains(FILE), "{to}: {error}");
    }
}

#[test]
fn a_country_starts_with_its_own_rates_if_every_government_could_set_them() {
    let with_rates = |name: &str, rates: &str| {
        let to = format!("{FRANCE} rates: [{rates}],");
        load_with(name, "scenario.ron", FRANCE, &to)
    };
    let defs = with_rates("own_rates", "(LandTax, 0.06), (PriceGoal, -0.01)");
    let defs = defs.expect("both are within their bounds");
    let own = &defs.scenario.countries[CountryId(1)].rates;
    assert_eq!(*own, [(Rate::LandTax, 0.06), (Rate::PriceGoal, -0.01)]);

    let twice = with_rates("rate_twice", "(LandTax, 0.06), (LandTax, 0.05)");
    assert!(
        matches!(&twice, Err(DefsError::RepeatedReference { field, .. }) if *field == "rates"),
        "{twice:?}"
    );
    let too_much = with_rates("rate_too_high", "(PriceGoal, 0.04)");
    assert!(
        matches!(&too_much, Err(DefsError::BadNumber { field, .. }) if *field == "rates"),
        "{too_much:?}"
    );
}
