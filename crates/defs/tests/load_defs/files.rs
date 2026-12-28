//! Unreadable files, and how problems read to the data author.

use std::fs;

use defs::{load_defs, DefsError};

use crate::fixture::{copy_of_valid, load_with};

fn message(name: &str, file: &str, from: &str, to: &str) -> String {
    load_with(name, file, from, to).expect_err(name).to_string()
}

#[test]
fn unreadable_files_are_reported_with_their_path() {
    let dir = copy_of_valid("missing_file");
    fs::remove_file(dir.join("techs.ron")).expect("copied fixture exists");
    let missing = load_defs(&dir);
    assert!(
        matches!(&missing, Err(DefsError::Read { path, .. }) if path.ends_with("techs.ron")),
        "{missing:?}"
    );

    let cases = [
        ("misspelled field", "goods.ron", "base_price", "base_prise"),
        ("missing field", "goods.ron", "tons_per_unit: 1.0", ""),
        (
            "wrong type",
            "goods.ron",
            "base_price: 20.0",
            "base_price: \"20\"",
        ),
        (
            "impossible date",
            "scenario.ron",
            "(1836, 1, 1)",
            "(1837, 2, 29)",
        ),
    ];
    for (name, file, from, to) in cases {
        let error = load_with(name, file, from, to);
        assert!(
            matches!(&error, Err(DefsError::Parse { path, .. }) if path.ends_with(file)),
            "{name}: {error:?}"
        );
    }
}

#[test]
fn errors_read_as_instructions_to_the_data_author() {
    assert_eq!(
        message(
            "message_unknown",
            "scenario.ron",
            "mode: \"road\"",
            "mode: \"rail\""
        ),
        "scenario.ron, `link 1`: `rail` in `mode` is not defined in link_modes.ron"
    );
    assert_eq!(
        message(
            "message_number",
            "goods.ron",
            "base_price: 20.0",
            "base_price: -2.0"
        ),
        "goods.ron, `grain`: `base_price` is -2, but must be a finite number above 0"
    );
}
