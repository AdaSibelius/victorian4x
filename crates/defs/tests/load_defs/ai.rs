//! The numbers behind the decisions of countries that nobody plays.

use std::fs;

use defs::{load_defs, AiDef, DefsError};

use crate::fixture::{copy_of_valid, valid_dir};

const FILE: &str = "ai.ron";
const STANDARD: &str = include_str!("../../src/content/ai.ron");

/// Load the fixture with an `ai.ron` of its own.
fn load_file(name: &str, text: &str) -> Result<AiDef, DefsError> {
    let dir = copy_of_valid(name);
    fs::write(dir.join(FILE), text).expect("the copy is writable");
    load_defs(&dir).map(|defs| defs.ai)
}

#[test]
fn a_data_directory_may_change_how_rivals_decide_or_switch_them_off() {
    let built_in = load_defs(&valid_dir()).expect("the fixture is valid");
    assert!(built_in.ai == AiDef::standard() && built_in.ai.enabled);
    let text = STANDARD.replacen("enabled: true", "enabled: false", 1);
    let own = load_file("ai_own", &text).expect("the file is valid");
    assert!(!own.enabled);
}

#[test]
fn numbers_outside_their_range_are_rejected() {
    let cases = [
        ("reserve_weeks", "-1.0"),
        ("payback_weeks", "0.0"),
        ("link_load", "1.5"),
        ("proposal_months", "0"),
        ("risk_of_war", "-60.0"),
        ("peace_years", "NaN"),
        ("infantry", "0"),
        ("soldiers_per_thousand", "-1.0"),
        // Fewer in war than in peace.
        ("wartime", "0.5"),
        ("attack_margin", "0.0"),
        ("fit_to_fight", "1.1"),
        ("abolition_per_point", "-0.02"),
        ("step", "0.0"),
        ("most", "1.1"),
        // Below where it is cut, which could not stay.
        ("raise_at_reserve", "0.5"),
        ("cut_at_debt", "0.5"),
        ("cut_at_reserve", "-1.0"),
        ("raise_at_debt", "-1.0"),
        ("sell_at_reserve", "-1.0"),
    ];
    for (field, wrong) in cases {
        let line = STANDARD
            .lines()
            .find(|line| line.contains(&format!("{field}: ")));
        let line = line.unwrap_or_else(|| panic!("{field} is in the built-in file"));
        let text = STANDARD.replace(line, &format!("{field}: {wrong},"));
        let error = load_file(&format!("ai_{field}"), &text);
        let error = error.expect_err(field).to_string();
        assert!(error.contains(FILE) && error.contains(field), "{error}");
    }
}
