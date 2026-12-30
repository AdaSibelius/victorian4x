//! Who may run what: the built-in rules, and rules that cannot be meant.

use std::path::Path;

use defs::{load_defs, CompaniesDef, DefsError, LinkModeId};

use crate::fixture::{copy_of_valid, load_with};

const FILE: &str = "companies.ron";

#[test]
fn a_directory_without_companies_gets_the_built_in_ones_that_it_has_buildings_for() {
    let dir = copy_of_valid("no_companies");
    std::fs::remove_file(dir.join(FILE)).expect("the copy has one");
    let defs = load_defs(&dir).expect("the file is optional");
    let standard =
        CompaniesDef::standard(&defs.goods, &defs.buildings, &defs.link_modes, &defs.techs);
    assert_eq!(defs.companies, standard);
    // The fixture has a coal mine and an ironworks, and sea lanes but no canals.
    let industries: Vec<_> = standard.industries.iter().map(|i| &i.key).collect();
    assert_eq!(industries, ["mining", "iron"]);
    assert!(standard.carried(LinkModeId(0)).is_none());
    assert!(standard.carried(LinkModeId(1)).is_some());
}

#[test]
fn every_private_business_of_the_earth_but_farms_and_forests_has_an_industry() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let defs = load_defs(&data).expect("data/ is valid");
    let local: Vec<_> = defs
        .buildings
        .ids()
        .filter(|id| defs.companies.industry_of(*id).is_none())
        .filter(|id| {
            let mut methods = defs.buildings[*id].methods.iter();
            methods.any(|method| !defs.methods[*method].outputs.is_empty())
        })
        .map(|id| defs.buildings[id].key.as_str())
        .collect();
    let expected = [
        "grain_farm",
        "logging_camp",
        "rice_paddy",
        "livestock_ranch",
        "fishery",
        "vineyard_distillery",
        "flax_hemp_farm",
    ];
    assert_eq!(local, expected);
}

#[test]
fn numbers_outside_their_range_are_rejected() {
    let cases = [
        ("owners_per_company: 500.0", "owners_per_company: 0.0"),
        ("payback_weeks: 104.0", "payback_weeks: -1.0"),
        ("premium_weeks: 50.0", "premium_weeks: -1.0"),
        ("reserve_weeks: 1.0", "reserve_weeks: NaN"),
        ("bonus_per_site: 0.02", "bonus_per_site: -0.02"),
        ("average_weeks: 4.0", "average_weeks: 0.5"),
        ("losing_weeks: 8", "losing_weeks: 0"),
        ("free_share: 0.6", "free_share: 1.6"),
        ("held_per_share: 0.375", "held_per_share: -0.1"),
        ("most_held: 0.12", "most_held: 1.0"),
        ("crew_share: 0.8", "crew_share: 1.2"),
        ("widen_at: 0.9", "widen_at: 0.0"),
        ("condition_speed: 0.25", "condition_speed: 0.0"),
        ("least_condition: 0.5", "least_condition: 0.0"),
        ("years: 10", "years: 0"),
        ("fee_share: 0.05", "fee_share: 1.0"),
    ];
    for (number, (from, to)) in cases.into_iter().enumerate() {
        let error = load_with(&format!("companies_{number}"), FILE, from, to);
        let error = error.expect_err(to).to_string();
        assert!(error.contains(FILE), "{to}: {error}");
    }
}

#[test]
fn no_business_belongs_to_two_industries() {
    let twice = load_with(
        "companies_twice",
        FILE,
        "buildings: [\"ironworks\"]",
        "buildings: [\"ironworks\", \"coal_mine\"]",
    );
    assert!(
        matches!(&twice, Err(DefsError::RepeatedReference { field, .. }) if *field == "buildings"),
        "{twice:?}"
    );
}
