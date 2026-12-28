//! Yards, and the rules of ships, armies, and their supply.

use std::fs;
use std::path::Path;

use defs::{load_defs, Arm, BuildingTypeId, DefsError, GoodId};

use crate::fixture::{copy_of_valid, load_with, valid_dir};

const FILE: &str = "military.ron";

#[test]
fn yards_and_supplies_refer_to_the_other_files() {
    let military = load_defs(&valid_dir())
        .expect("the fixture is valid")
        .military;
    let yards: Vec<_> = military
        .yards
        .iter()
        .map(|yard| (yard.building, yard.builds))
        .collect();
    let expected = [
        (BuildingTypeId(1), Arm::Ships),
        (BuildingTypeId(0), Arm::Armies),
    ];
    assert_eq!(yards, expected);
    assert_eq!(military.ships.fuel, Some(GoodId(1)));
    assert_eq!(military.ships.supplies[0].good, GoodId(2));
    assert_eq!(military.armies.supplies[0].good, GoodId(0));
}

#[test]
fn an_unknown_reference_names_its_field_and_target() {
    let cases = [
        ("building: \"ironworks\"", "building", "buildings"),
        ("fuel: \"coal\"", "fuel", "goods"),
        ("good: \"iron\", amount: 2.0", "supplies", "goods"),
        ("good: \"grain\"", "supplies", "goods"),
    ];
    for (case, (from, expected, file)) in cases.into_iter().enumerate() {
        let to = from.replacen(": \"", ": \"no_such_", 1);
        let error = load_with(&format!("mil_unknown_{case}"), FILE, from, &to);
        assert!(
            matches!(&error, Err(DefsError::UnknownReference { site, field, target, .. })
                if site.file == FILE && *field == expected && target.contains(file)),
            "{to}: {error:?}"
        );
    }
}

#[test]
fn numbers_outside_their_range_are_rejected() {
    let cases = [
        ("work_per_level: 10.0", "0.0", "work_per_level"),
        ("hull_weight: 0.5", "0.0", "hull_weight"),
        (
            "admiralty_coefficient: 250.0",
            "-1.0",
            "admiralty_coefficient",
        ),
        ("endurance_days: 60.0", "inf", "endurance_days"),
        ("fuel_at_anchor: 0.1", "1.1", "fuel_at_anchor"),
        ("amount: 7.0", "0.0", "supplies"),
        ("stores_weeks: 2.0", "0.0", "stores_weeks"),
        ("starting_readiness: 0.6", "-0.1", "starting_readiness"),
        ("readiness_speed: 0.1", "NaN", "readiness_speed"),
    ];
    for (case, (from, value, expected)) in cases.into_iter().enumerate() {
        let (name, _) = from.split_once(": ").expect("a field and its value");
        let to = format!("{name}: {value}");
        let error = load_with(&format!("mil_number_{case}"), FILE, from, &to);
        assert!(
            matches!(&error, Err(DefsError::BadNumber { site, field, .. })
                if site.file == FILE && *field == expected),
            "{to}: {error:?}"
        );
    }
}

#[test]
fn nothing_is_stated_twice() {
    let cases = [
        // Whatever it builds, a building is one kind of yard.
        (
            "building: \"coal_mine\"",
            "building: \"ironworks\"",
            "building",
        ),
        ("good: \"grain\"", "good: \"iron\"", "supplies"),
    ];
    for (from, to, expected) in cases {
        let error = load_with(&format!("mil_twice_{expected}"), FILE, from, to);
        assert!(
            matches!(&error, Err(DefsError::RepeatedReference { field, .. }) if *field == expected),
            "{expected}: {error:?}"
        );
    }
}

#[test]
fn a_directory_without_military_rules_uses_the_built_in_ones() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let defs = load_defs(&data).expect("data/ is valid");
    let yards: Vec<_> = defs
        .military
        .yards
        .iter()
        .map(|yard| (defs.buildings[yard.building].key.as_str(), yard.builds))
        .collect();
    assert_eq!(yards, [("shipyard", Arm::Ships), ("arsenal", Arm::Armies)]);
    let fuel = defs.military.ships.fuel.expect("engines burn something");
    assert_eq!(defs.goods[fuel].key, "coal");

    // Like the built-in economy, they ask for the buildings of the real data directory.
    let dir = copy_of_valid("missing_military");
    fs::remove_file(dir.join(FILE)).expect("copied fixture exists");
    let missing = load_defs(&dir);
    assert!(
        matches!(&missing, Err(DefsError::UnknownReference { key, .. }) if key == "shipyard"),
        "the fixture has no shipyards: {missing:?}"
    );

    let broken = load_with("broken_military", FILE, "ships:", "chips:");
    assert!(matches!(broken, Err(DefsError::Parse { .. })), "{broken:?}");
}
