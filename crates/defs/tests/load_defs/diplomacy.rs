//! The rules of relations, pacts, war, and peace.

use std::fs;

use defs::{load_defs, DefsError, Demand, Demands, DiplomacyDef, NodeId, Pact};

use crate::fixture::{copy_of_valid, valid_dir};

const FILE: &str = "diplomacy.ron";
const STANDARD: &str = include_str!("../../src/content/diplomacy.ron");

/// Load the fixture with a `diplomacy.ron` of its own.
fn load_file(name: &str, text: &str) -> Result<DiplomacyDef, DefsError> {
    let dir = copy_of_valid(name);
    fs::write(dir.join(FILE), text).expect("the copy is writable");
    load_defs(&dir).map(|defs| defs.diplomacy)
}

#[test]
fn a_data_directory_may_bring_its_own_rules_and_falls_back_to_the_built_in_ones() {
    let built_in = load_defs(&valid_dir()).expect("the fixture is valid");
    assert_eq!(built_in.diplomacy, DiplomacyDef::standard());
    let text = STANDARD.replacen("tariff_cut: 0.5", "tariff_cut: 1.0", 1);
    let own = load_file("diplomacy_own", &text).expect("the file is valid");
    assert_eq!(own.pacts.tariff_cut, 1.0);
}

#[test]
fn numbers_outside_their_range_are_rejected() {
    let cases = [
        ("tariffs: 40.0", "tariffs: -1.0", "tariffs"),
        (
            "fading_per_month: 0.02",
            "fading_per_month: 1.5",
            "fading_per_month",
        ),
        ("proposal_days: 60", "proposal_days: 0", "proposal_days"),
        ("appeal: -40.0", "appeal: inf", "appeal"),
        ("tariff_cut: 0.5", "tariff_cut: 1.1", "tariff_cut"),
        ("truce_days: 1825", "truce_days: 0", "truce_days"),
        ("withdraws_at: 0.2", "withdraws_at: 1.0", "withdraws_at"),
        (
            "power_per_1000_km: 100.0",
            "power_per_1000_km: 0.0",
            "power_per_1000_km",
        ),
        (
            "fuel_on_patrol: 0.5",
            "fuel_on_patrol: 2.0",
            "fuel_on_patrol",
        ),
        (
            "refit_per_week: 0.1",
            "refit_per_week: -0.1",
            "refit_per_week",
        ),
        ("dictated_at: 75.0", "dictated_at: 0.0", "dictated_at"),
        (
            "reparations_share: 0.1",
            "reparations_share: 1.1",
            "reparations_share",
        ),
        ("cession: 100.0", "cession: NaN", "cession"),
        (
            "client_tariff_cut: 0.4",
            "client_tariff_cut: 1.5",
            "client_tariff_cut",
        ),
    ];
    for (case, (from, to, field)) in cases.into_iter().enumerate() {
        assert_eq!(STANDARD.matches(from).count(), 1, "{from}");
        let error = load_file(&format!("diplomacy_{case}"), &STANDARD.replace(from, to));
        let error = error.expect_err(to).to_string();
        assert!(
            error.contains(FILE) && error.contains(field),
            "{to}: {error}"
        );
    }
}

#[test]
fn every_pact_has_terms_of_its_own() {
    let rules = DiplomacyDef::standard();
    let bonds = Pact::ALL.map(|pact| rules.terms(pact).relations);
    assert_eq!(bonds, [10.0, 5.0, 20.0, 35.0, 10.0, 10.0, 5.0]);
}

#[test]
fn at_most_four_things_can_be_demanded_at_once() {
    let list: Vec<Demand> = (0..5).map(|node| Demand::Cession(NodeId(node))).collect();
    let four = Demands::new(&list[..4]).expect("four fit");
    assert!(four.iter().eq(list[..4].iter().copied()));
    assert_eq!(Demands::new(&list), None);
}
