//! Keys, and the references between definitions.

use defs::DefsError;

use crate::fixture::load_with;

#[test]
fn malformed_keys_are_rejected() {
    for (case, bad) in ["", "Grain", "2grain", "raw cotton", "grain-1", "blé"]
        .iter()
        .enumerate()
    {
        let to = format!("key: \"{bad}\"");
        let error = load_with(
            &format!("malformed_{case}"),
            "goods.ron",
            "key: \"grain\"",
            &to,
        );
        assert!(
            matches!(&error, Err(DefsError::MalformedKey { file: "goods.ron", key }) if key == bad),
            "`{bad}` gave {error:?}"
        );
    }
}

#[test]
fn an_unknown_reference_names_the_file_entry_and_field() {
    // Every field that refers to another definition: file, text to break, field, target file.
    let cases = [
        (
            "buildings.ron",
            "good: \"iron\"",
            "construction_cost",
            "goods.ron",
        ),
        ("buildings.ron", "\"hand_mining\"", "methods", "methods.ron"),
        ("methods.ron", "good: \"coal\"", "outputs", "goods.ron"),
        (
            "methods.ron",
            "good: \"coal\", amount: 20",
            "inputs",
            "goods.ron",
        ),
        (
            "methods.ron",
            "good: \"iron\", amount: 5",
            "equipment",
            "goods.ron",
        ),
        (
            "methods.ron",
            "profession: \"laborers\"",
            "workforce",
            "professions.ron",
        ),
        (
            "methods.ron",
            "unlocked_by: \"puddling\"",
            "unlocked_by",
            "techs.ron",
        ),
        ("techs.ron", "[\"puddling\"]", "requires", "techs.ron"),
        ("components.ron", "good: \"iron\"", "cost", "goods.ron"),
        (
            "components.ron",
            "unlocked_by: \"hot_blast\"",
            "unlocked_by",
            "techs.ron",
        ),
        (
            "link_modes.ron",
            "good: \"iron\"",
            "upgrade_cost",
            "goods.ron",
        ),
        (
            "professions.ron",
            "good: \"grain\"",
            "basic_needs",
            "goods.ron",
        ),
        (
            "professions.ron",
            "good: \"coal\"",
            "luxury_needs",
            "goods.ron",
        ),
        (
            "interest_groups.ron",
            "\"laborers\"",
            "support",
            "professions.ron",
        ),
        (
            "scenario.ron",
            "capital: \"london\"",
            "capital",
            "scenario.ron",
        ),
        (
            "scenario.ron",
            "techs: [\"puddling\"]",
            "techs",
            "techs.ron",
        ),
        (
            "scenario.ron",
            "Country(\"france\")",
            "control",
            "scenario.ron",
        ),
        ("scenario.ron", "from: \"london\"", "from", "scenario.ron"),
        ("scenario.ron", "to: \"wigan\"", "to", "scenario.ron"),
        ("scenario.ron", "mode: \"road\"", "mode", "link_modes.ron"),
        ("scenario.ron", "node: \"wigan\"", "node", "scenario.ron"),
        (
            "scenario.ron",
            "building: \"coal_mine\"",
            "building",
            "buildings.ron",
        ),
        (
            "scenario.ron",
            "method: \"hand_mining\"",
            "method",
            "methods.ron",
        ),
        (
            "scenario.ron",
            "node: \"london\", profession",
            "node",
            "scenario.ron",
        ),
        (
            "scenario.ron",
            "profession: \"clerks\"",
            "profession",
            "professions.ron",
        ),
    ];
    for (case, (file, from, expected_field, expected_target)) in cases.into_iter().enumerate() {
        // Misspell the last key in `from`, which is the first quoted word.
        let to = from.replacen("\"", "\"no_such_", 1);
        let error = load_with(&format!("unknown_{case}"), file, from, &to);
        let Err(DefsError::UnknownReference {
            site,
            field,
            key,
            target,
        }) = &error
        else {
            panic!("{file}, {from}: {error:?}");
        };
        assert_eq!(
            (site.file, *field, *target),
            (file, expected_field, expected_target)
        );
        assert!(key.starts_with("no_such_"), "{key}");
    }
}

#[test]
fn duplicates_are_rejected_wherever_they_would_be_ambiguous() {
    let entry = |name: &str, file, from: &str, to| {
        let error = load_with(name, file, from, to);
        assert!(
            matches!(error, Err(DefsError::Duplicate { .. })),
            "{name}: {error:?}"
        );
    };
    entry("dup_key", "goods.ron", "key: \"coal\"", "key: \"grain\"");
    entry(
        "dup_country",
        "scenario.ron",
        "key: \"france\"",
        "key: \"britain\"",
    );
    entry(
        "dup_pop",
        "scenario.ron",
        "\"paris\", profession: \"laborers\"",
        "\"wigan\", profession: \"laborers\"",
    );
    entry(
        "dup_building",
        "scenario.ron",
        "node: \"paris\", building",
        "node: \"wigan\", building",
    );
    // The same lane written in the other direction.
    entry(
        "dup_link",
        "scenario.ron",
        "from: \"cape\", to: \"london\"",
        "from: \"paris\", to: \"london\"",
    );

    let repeated = load_with(
        "dup_reference",
        "professions.ron",
        "[(good: \"grain\", amount: 3.0)]",
        "[(good: \"grain\", amount: 3.0), (good: \"grain\", amount: 1.0)]",
    );
    assert!(matches!(
        repeated,
        Err(DefsError::RepeatedReference {
            field: "basic_needs",
            ..
        })
    ));
}
