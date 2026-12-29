//! What people live on besides the jobs of buildings, and who plays.

use std::fs;

use defs::{load_defs, CountryId, DefsError, LivelihoodDef, ProfessionId};

use crate::fixture::{copy_of_valid, load_with, valid_dir};

const FILE: &str = "livelihoods.ron";
const STANDARD: &str = include_str!("../../src/content/livelihoods.ron");

/// Load the fixture with a `livelihoods.ron` that names professions which the fixture has.
fn load_file(name: &str, text: &str) -> Result<LivelihoodDef, DefsError> {
    let dir = copy_of_valid(name);
    let text = text
        .replace("\"officers\", \"laborers\", \"farmers\"", "\"laborers\"")
        .replace("\"machinists\", \"artisans\", \"farmers\"", "")
        .replace("[\"farmers\"]", "[]")
        .replace("[\"landowners\"]", "[]");
    fs::write(dir.join(FILE), text).expect("the copy is writable");
    load_defs(&dir).map(|defs| defs.livelihoods)
}

#[test]
fn livelihoods_name_professions_and_old_saves_leave_out_those_they_do_not_have() {
    let own = load_file("livelihoods_own", STANDARD).expect("the file is valid");
    let (laborers, clerks) = (ProfessionId(0), ProfessionId(1));
    assert_eq!(own.officials.professions, [clerks]);
    assert_eq!(own.soldiers.professions, [laborers]);
    assert_eq!(own.building.professions, [laborers]);
    let fixture = load_defs(&valid_dir()).expect("the fixture is valid");
    // What saves from before there were any get. The fixture has no officers and no farmers.
    assert_eq!(LivelihoodDef::standard(&fixture.professions), own);
}

#[test]
fn numbers_outside_their_range_are_rejected() {
    let cases = [
        ("share_of_needs", "1.5"),
        ("spending", "-0.1"),
        ("per_thousand", "-3.0"),
        ("garrison_per_thousand", "NaN"),
        ("pay", "-0.8"),
        ("share_per_month", "2.0"),
        ("spare", "-0.05"),
        ("keep", "1.5"),
        ("rescue_below_weeks", "-1.0"),
        // Less than what a business has before anyone helps it.
        ("rescue_to_weeks", "0.4"),
        ("rescue_share", "1.1"),
        ("investment_share", "1.1"),
        ("payback_weeks", "0.0"),
    ];
    for (field, wrong) in cases {
        let start = format!("        {field}: ");
        let line = STANDARD.lines().find(|line| line.starts_with(&start));
        let line = line.unwrap_or_else(|| panic!("{field} is in the built-in file"));
        let text = STANDARD.replace(line, &format!("{start}{wrong},"));
        let error = load_file(&format!("livelihoods_{field}"), &text);
        let error = error.expect_err(field).to_string();
        assert!(error.contains(FILE) && error.contains(field), "{error}");
    }
}

#[test]
fn an_unknown_profession_is_named() {
    let text = STANDARD.replace("[\"clerks\"]", "[\"monks\"]");
    let error = load_file("livelihoods_monks", &text).expect_err("there are no monks");
    let error = error.to_string();
    assert!(
        error.contains("officials") && error.contains("monks"),
        "{error}"
    );
}

#[test]
fn a_scenario_says_who_plays_and_anyone_else_can_be_chosen_instead() {
    let mut defs = load_defs(&valid_dir()).expect("the fixture is valid");
    let scenario = &mut defs.scenario;
    assert_eq!(scenario.player, Some(CountryId(0)));
    assert_eq!(scenario.choose_player("france"), Ok(()));
    assert_eq!(scenario.player, Some(CountryId(1)));
    assert_eq!(scenario.choose_player("nobody"), Ok(()));
    assert_eq!(scenario.player, None);
    // The choice stays, and the message lists what there is.
    let error = scenario.choose_player("spain").expect_err("not here");
    let error = error.to_string();
    for part in ["spain", "britain, france"] {
        assert!(error.contains(part), "{error}");
    }
    assert_eq!(scenario.player, None);

    let unknown = load_with(
        "player_spain",
        "scenario.ron",
        "player: \"britain\"",
        "player: \"spain\"",
    );
    let error = unknown.expect_err("there is no such country").to_string();
    assert!(
        error.contains("player") && error.contains("spain"),
        "{error}"
    );
    let nobody = load_with("player_nobody", "scenario.ron", "player: \"britain\",", "");
    assert_eq!(nobody.expect("it may be left out").scenario.player, None);
}
