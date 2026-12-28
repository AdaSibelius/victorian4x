//! Values that parse, but make no sense alone or together.

use defs::DefsError;

use crate::fixture::load_with;

#[test]
fn numbers_outside_their_range_are_rejected() {
    let cases = [
        (
            "goods.ron",
            "base_price: 20.0",
            "base_price: 0.0",
            "base_price",
        ),
        (
            "goods.ron",
            "base_price: 20.0",
            "base_price: NaN",
            "base_price",
        ),
        (
            "goods.ron",
            "tons_per_unit: 1.0",
            "tons_per_unit: inf",
            "tons_per_unit",
        ),
        (
            "buildings.ron",
            "construction_days: 90",
            "construction_days: 0",
            "construction_days",
        ),
        ("methods.ron", "amount: 30.0", "amount: -30.0", "outputs"),
        ("methods.ron", "workers: 500", "workers: 0", "workforce"),
        ("techs.ron", "cost: 200.0", "cost: -1.0", "cost"),
        ("components.ron", "tons: 150.0", "tons: 0.0", "tons"),
        (
            "components.ron",
            "horsepower: 320.0",
            "horsepower: 0.0",
            "horsepower",
        ),
        ("components.ron", "rating: 4.0", "rating: 0.0", "rating"),
        (
            "components.ron",
            "firepower: 2.0",
            "firepower: 0.0",
            "firepower",
        ),
        (
            "components.ron",
            "coal_tons: 200.0",
            "coal_tons: 0.0",
            "coal_tons",
        ),
        (
            "components.ron",
            "soldiers: 1000",
            "soldiers: 0",
            "soldiers",
        ),
        (
            "components.ron",
            "firepower: 3.0",
            "firepower: 0.0",
            "firepower",
        ),
        (
            "link_modes.ron",
            "capacity_per_level: 100.0",
            "capacity_per_level: 0.0",
            "capacity_per_level",
        ),
        (
            "link_modes.ron",
            "cost_per_ton_km: 0.02",
            "cost_per_ton_km: 0.0",
            "cost_per_ton_km",
        ),
        (
            "components.ron",
            "capacity: 900.0",
            "capacity: 0.0",
            "capacity",
        ),
        (
            "components.ron",
            "coal_tons_per_day: 25.0",
            "coal_tons_per_day: -1.0",
            "coal_tons_per_day",
        ),
        (
            "link_modes.ron",
            "km_per_day: 30.0",
            "km_per_day: 0.0",
            "km_per_day",
        ),
        (
            "interest_groups.ron",
            "weight: 1.0",
            "weight: 0.0",
            "support",
        ),
        (
            "scenario.ron",
            "treasury: 1000000.0",
            "treasury: inf",
            "treasury",
        ),
        (
            "scenario.ron",
            "position: (0.0, 0.0)",
            "position: (0.0, NaN)",
            "position",
        ),
        (
            "scenario.ron",
            "distance_km: 320.0",
            "distance_km: 0.0",
            "distance_km",
        ),
        ("scenario.ron", "level: 2", "level: 0", "level"),
        ("scenario.ron", "size: 40000", "size: 0", "size"),
    ];
    for (case, (file, from, to, expected)) in cases.into_iter().enumerate() {
        let error = load_with(&format!("number_{case}"), file, from, to);
        assert!(
            matches!(&error, Err(DefsError::BadNumber { site, field, .. })
                if site.file == file && *field == expected),
            "{to}: {error:?}"
        );
    }
}

#[test]
fn definitions_that_contradict_each_other_are_rejected() {
    let cycle = load_with(
        "tech_cycle",
        "techs.ron",
        "cost: 100.0, requires: []",
        "cost: 100.0, requires: [\"hot_blast\"]",
    );
    assert!(
        matches!(cycle, Err(DefsError::TechCycle { .. })),
        "{cycle:?}"
    );

    let prerequisite = load_with(
        "prerequisite",
        "scenario.ron",
        "[\"puddling\"]",
        "[\"hot_blast\"]",
    );
    assert!(
        matches!(&prerequisite, Err(DefsError::MissingPrerequisite { missing, .. }) if missing == "puddling"),
        "{prerequisite:?}"
    );

    let capital = load_with(
        "capital",
        "scenario.ron",
        "capital: \"london\"",
        "capital: \"paris\"",
    );
    assert!(
        matches!(capital, Err(DefsError::CapitalNotControlled { .. })),
        "{capital:?}"
    );

    let method = load_with(
        "method",
        "scenario.ron",
        "building: \"coal_mine\", method: \"hand_mining\"",
        "building: \"coal_mine\", method: \"coke_smelting\"",
    );
    assert!(
        matches!(method, Err(DefsError::MethodNotOffered { .. })),
        "{method:?}"
    );

    let link = load_with(
        "self_link",
        "scenario.ron",
        "to: \"wigan\"",
        "to: \"london\"",
    );
    assert!(
        matches!(link, Err(DefsError::LinkToSelf { .. })),
        "{link:?}"
    );

    let no_methods = load_with("no_methods", "buildings.ron", "[\"hand_mining\"]", "[]");
    assert!(
        matches!(
            no_methods,
            Err(DefsError::Empty {
                field: "methods",
                ..
            })
        ),
        "{no_methods:?}"
    );
}

#[test]
fn more_entries_than_an_id_can_number_are_rejected() {
    // IgId is a u8, so 256 groups fit and the 257th does not.
    let groups = |count: usize| {
        let entries: Vec<_> = (0..count)
            .map(|i| format!("(key: \"group_{i}\", name: \"Group\", support: [])"))
            .collect();
        entries.join(",") + ", // "
    };
    let from = "(key: \"workingmen\"";
    assert!(load_with("ig_256", "interest_groups.ron", from, &groups(256)).is_ok());
    let error = load_with("ig_257", "interest_groups.ron", from, &groups(257));
    assert!(
        matches!(
            error,
            Err(DefsError::TooMany {
                file: "interest_groups.ron"
            })
        ),
        "{error:?}"
    );
}
