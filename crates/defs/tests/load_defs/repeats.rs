//! The same thing stated twice, which would leave it unclear which statement counts.

use defs::DefsError;

use crate::fixture::load_with;

#[test]
fn a_key_defined_twice_is_rejected_in_every_file() {
    let cases = [
        ("goods.ron", "key: \"coal\"", "key: \"grain\""),
        ("buildings.ron", "key: \"ironworks\"", "key: \"coal_mine\""),
        (
            "methods.ron",
            "key: \"coke_smelting\"",
            "key: \"hand_mining\"",
        ),
        ("techs.ron", "key: \"drill\"", "key: \"puddling\""),
        (
            "components.ron",
            "key: \"iron_belt\"",
            "key: \"wooden_hull\"",
        ),
        ("link_modes.ron", "key: \"sea_lane\"", "key: \"road\""),
        ("professions.ron", "key: \"clerks\"", "key: \"laborers\""),
        (
            "interest_groups.ron",
            "[",
            "[(key: \"workingmen\", name: \"Workingmen\", support: []),",
        ),
        ("scenario.ron", "key: \"france\"", "key: \"britain\""),
        ("scenario.ron", "key: \"paris\"", "key: \"london\""),
    ];
    for (case, (file, from, to)) in cases.into_iter().enumerate() {
        let error = load_with(&format!("dup_key_{case}"), file, from, to);
        assert!(
            matches!(&error, Err(DefsError::Duplicate { site }) if site.file == file),
            "{file}: {error:?}"
        );
    }
}

#[test]
fn a_repeated_link_building_or_pop_is_rejected() {
    let cases = [
        (
            "node: \"paris\", profession",
            "node: \"wigan\", profession",
            "pop 3",
        ),
        (
            "node: \"paris\", building",
            "node: \"wigan\", building",
            "building 3",
        ),
        // The same lane written in the other direction.
        (
            "from: \"cape\", to: \"london\"",
            "from: \"paris\", to: \"london\"",
            "link 3",
        ),
    ];
    for (from, to, entry) in cases {
        let error = load_with(&format!("dup {entry}"), "scenario.ron", from, to);
        assert!(
            matches!(&error, Err(DefsError::Duplicate { site }) if site.entry == entry),
            "{entry}: {error:?}"
        );
    }
}

#[test]
fn a_reference_repeated_within_one_list_is_rejected() {
    // Each case repeats the only item of a list: file, item, field.
    let cases = [
        (
            "professions.ron",
            "(good: \"grain\", amount: 3.0)",
            "basic_needs",
        ),
        ("economy.ron", "\"clerks\"", "owners"),
        ("economy.ron", "\"grain\"", "crops"),
        (
            "economy.ron",
            "(building: \"coal_mine\", tons_per_level: 500.0)",
            "berths",
        ),
        ("buildings.ron", "\"hand_mining\"", "methods"),
        ("techs.ron", "\"puddling\"", "requires"),
        ("scenario.ron", "\"puddling\"", "techs"),
        (
            "methods.ron",
            "(profession: \"laborers\", workers: 500)",
            "workforce",
        ),
        (
            "interest_groups.ron",
            "(profession: \"laborers\", weight: 1.0)",
            "support",
        ),
    ];
    for (file, item, expected) in cases {
        let twice = format!("{item}, {item}");
        let error = load_with(&format!("repeated {expected}"), file, item, &twice);
        assert!(
            matches!(&error, Err(DefsError::RepeatedReference { site, field })
                if site.file == file && *field == expected),
            "{file}, {expected}: {error:?}"
        );
    }
}
