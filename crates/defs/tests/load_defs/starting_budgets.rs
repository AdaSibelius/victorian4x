//! What countries take in and spend at the start.

use defs::{CountryId, Defs, DefsError, WeeklyBudget};

use crate::fixture::load_with;

/// The start of the entry of France, which has none in the fixture.
const FRANCE: &str = "treasury: 50000.0,";

fn budgeting(name: &str, weekly: &str) -> Result<Defs, DefsError> {
    let to = format!("{FRANCE} weekly: ({weekly}),");
    load_with(name, "scenario.ron", FRANCE, &to)
}

#[test]
fn a_country_may_start_with_a_budget_of_its_own() {
    let defs = budgeting("budget_start", "revenue: 900.0, regular_spending: 1000.0");
    let countries = defs.expect("it is valid").scenario.countries;
    let budget = WeeklyBudget {
        revenue: 900.0,
        regular_spending: 1000.0,
    };
    assert_eq!(countries[CountryId(1)].weekly, Some(budget));
    assert_eq!(countries[CountryId(0)].weekly, None);
}

#[test]
fn a_budget_without_revenue_or_spending_is_rejected() {
    let cases = [
        ("revenue", "revenue: 0.0, regular_spending: 1000.0"),
        ("revenue", "revenue: inf, regular_spending: 1000.0"),
        ("regular_spending", "revenue: 900.0, regular_spending: -1.0"),
    ];
    for (number, (field, weekly)) in cases.into_iter().enumerate() {
        let error = budgeting(&format!("bad_budget_{number}"), weekly);
        let error = error.expect_err(weekly).to_string();
        assert!(error.contains(field), "{error}");
    }
}
