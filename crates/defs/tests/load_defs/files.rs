//! Unreadable files, and how problems read to the data author.

use std::fs;
use std::path::Path;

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
fn a_directory_without_an_economy_uses_the_built_in_one() {
    // The built-in economy names professions of the real data directory.
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let defs = load_defs(&data).expect("data/ is valid");
    // Locked by ADR-006.
    assert_eq!(defs.economy.market.price_swing, 0.75);
    assert_eq!(defs.economy.market.price_speed, 0.5);
    assert_eq!(defs.economy.industry.wear_per_month, 0.02);
    assert_eq!(defs.economy.freight.free_load, 0.9);
    assert_eq!(defs.economy.freight.full_surcharge, 2.0);

    let dir = copy_of_valid("missing_economy");
    fs::remove_file(dir.join("economy.ron")).expect("copied fixture exists");
    let missing = load_defs(&dir);
    assert!(
        matches!(&missing, Err(DefsError::UnknownReference { key, .. }) if key == "capitalists"),
        "the fixture has no capitalists: {missing:?}"
    );
}

#[test]
fn a_directorys_own_economy_replaces_the_built_in_one() {
    let (from, to) = ("price_swing: 0.75", "price_swing: 0.6");
    let own = load_with("own_economy", "economy.ron", from, to).expect("0.6 is allowed");
    assert_eq!(own.economy.market.price_swing, 0.6);
    // A mistake in it is reported, not papered over with the built-in numbers.
    let broken = load_with("broken_economy", "economy.ron", "market:", "markets:");
    assert!(matches!(broken, Err(DefsError::Parse { .. })), "{broken:?}");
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
