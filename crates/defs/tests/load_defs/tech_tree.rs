//! Tech tree era validation, DAG reachability, and unlock pairing for 1836–1914 (#18).

use std::collections::BTreeSet;
use std::path::Path;

use defs::{load_defs, Defs, DefsError, TechBranch, TechId};

use super::fixture::load_with;

#[test]
fn tech_era_out_of_range_is_rejected() {
    let error = load_with(
        "tech_era_too_high",
        "techs.ron",
        "cost: 200.0",
        "era: 5, cost: 200.0",
    );
    assert!(
        matches!(&error, Err(DefsError::BadNumber { field, .. }) if *field == "era"),
        "expected era BadNumber, got {error:?}"
    );
}

#[test]
fn tech_requiring_later_era_is_rejected() {
    // hot_blast requires puddling in the fixture; marking puddling era 2 while hot_blast stays era 1 fails.
    let error = load_with(
        "tech_era_order",
        "techs.ron",
        "(key: \"puddling\", name: \"Puddling\", branch: Industry, cost: 100.0, requires: [])",
        "(key: \"puddling\", name: \"Puddling\", branch: Industry, era: 2, cost: 100.0, requires: [])",
    );
    assert!(
        matches!(
            &error,
            Err(DefsError::TechEraOrder {
                era: 1,
                req_era: 2,
                ..
            })
        ),
        "expected TechEraOrder, got {error:?}"
    );
}

fn paired_techs(defs: &Defs) -> BTreeSet<TechId> {
    let mut paired = BTreeSet::new();
    paired.extend(defs.methods.iter().filter_map(|m| m.unlocked_by));
    paired.extend(defs.components.iter().filter_map(|c| c.unlocked_by));
    paired.extend(defs.link_modes.iter().filter_map(|l| l.unlocked_by));
    paired.extend(defs.governance.laws.iter().filter_map(|l| l.unlocked_by));
    paired.extend(
        defs.governance
            .administration
            .tech_bonuses
            .iter()
            .map(|b| b.tech),
    );
    paired.extend(
        defs.governance
            .colonization
            .tech_bonuses
            .iter()
            .map(|b| b.tech),
    );
    paired.extend(
        defs.companies
            .carriers
            .modes
            .iter()
            .filter_map(|m| m.widened_with),
    );
    paired
}

fn assert_full_era_tree(label: &str, defs: &Defs) {
    let paired = paired_techs(defs);
    for id in defs.techs.ids() {
        let tech = &defs.techs[id];
        assert!(
            paired.contains(&id),
            "{label}: tech `{}` (era {}, {:?}) has no paired method, law, modifier, or component",
            tech.key,
            tech.era,
            tech.branch
        );
    }
    for branch in TechBranch::ALL {
        for era in 1..=4_u8 {
            let count = defs
                .techs
                .iter()
                .filter(|t| t.branch == branch && t.era == era)
                .count();
            assert!(
                count >= 2,
                "{label}: {branch:?} era {era} has only {count} techs (expected >= 2)"
            );
        }
    }
}

#[test]
fn every_shipped_tech_spans_four_eras_and_has_a_concrete_unlock() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let earth = load_defs(&root.join("data")).expect("data/ is valid");
    assert_full_era_tree("data/", &earth);
    let _slice =
        load_defs(&root.join("data/north_atlantic")).expect("data/north_atlantic/ is valid");
    let era_slice_dir = root.join("crates/sim/tests/fixtures/era_slice");
    let era_slice = load_defs(&era_slice_dir).expect("era_slice is valid");
    assert_full_era_tree("era_slice", &era_slice);
    for file in ["techs.ron", "governance.ron"] {
        let a = std::fs::read_to_string(root.join("data").join(file)).expect("read data");
        let b = std::fs::read_to_string(era_slice_dir.join(file)).expect("read era_slice");
        assert_eq!(a, b, "era_slice/{file} drifted from data/{file}");
    }
}
