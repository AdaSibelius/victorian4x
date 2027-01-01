//! What countries owe on the first day.

use defs::{CountryId, Defs, DefsError};

use crate::fixture::load_with;

/// The start of the entry of France, which owes nothing in the fixture.
const FRANCE: &str = "treasury: 50000.0,";

fn owing(name: &str, debts: &str) -> Result<Defs, DefsError> {
    let to = format!("{FRANCE} debts: [{debts}],");
    load_with(name, "scenario.ron", FRANCE, &to)
}

#[test]
fn a_country_may_owe_money_to_its_own_people_and_to_those_of_others() {
    let defs = owing("debts", r#"("france", 900.0), ("britain", 100.0)"#);
    let countries = defs.expect("both lenders exist").scenario.countries;
    let (britain, france) = (CountryId(0), CountryId(1));
    assert_eq!(countries[france].debts, [(france, 900.0), (britain, 100.0)]);
    assert!(countries[britain].debts.is_empty());
}

#[test]
fn a_debt_to_nobody_twice_to_the_same_or_of_nothing_is_rejected() {
    let cases = [
        r#"("atlantis", 900.0)"#,
        r#"("britain", 900.0), ("britain", 100.0)"#,
        r#"("britain", 0.0)"#,
        r#"("britain", -5.0)"#,
        r#"("britain", inf)"#,
    ];
    for (number, debts) in cases.into_iter().enumerate() {
        let error = owing(&format!("bad_debts_{number}"), debts);
        let error = error.expect_err(debts).to_string();
        assert!(
            error.contains("france") && error.contains("debts"),
            "{error}"
        );
    }
}
