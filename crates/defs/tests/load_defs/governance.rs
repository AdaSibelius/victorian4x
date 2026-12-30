//! Laws and the rules of politics, administration, research, and colonies.

use std::fs;
use std::path::Path;

use defs::{load_defs, DefsError, GoodId, IgId, LawEffect, LawId, MethodId, ProfessionId, TechId};

use crate::fixture::{copy_of_valid, load_with, valid_dir};

const FILE: &str = "governance.ron";

#[test]
fn laws_and_rules_refer_to_the_other_files() {
    let governance = load_defs(&valid_dir())
        .expect("the fixture is valid")
        .governance;
    let laws = governance.starting_laws;
    assert_eq!(laws.each(), [0, 2, 4, 6, 9, 11].map(LawId));
    let closed_ports = &governance.laws[LawId(1)];
    let (least, most) = (0.5, 10.0);
    assert_eq!(closed_ports.effect, LawEffect::Trade { least, most });
    assert_eq!(closed_ports.stances[0].group, IgId(0));
    assert_eq!(governance.laws[LawId(3)].unlocked_by, Some(TechId(0)));
    assert_eq!(governance.politics.tariff_interests[0].good, GoodId(1));
    let clerks = ProfessionId(1);
    assert_eq!(governance.administration.officials[0].profession, clerks);
    assert_eq!(governance.administration.tech_bonuses[0].tech, TechId(1));
    assert_eq!(governance.research.schools[0].method, MethodId(0));
    assert_eq!(governance.colonization.supplies[0].good, GoodId(2));
}

#[test]
fn an_unknown_reference_names_its_field_and_target() {
    let cases = [
        ("group: \"workingmen\", approval: -4", "stances", "groups"),
        ("unlocked_by: \"hot_blast\"", "unlocked_by", "techs"),
        ("trade: \"open_ports\"", "trade", "governance"),
        ("good: \"coal\"", "tariff_interests", "goods"),
        (
            "profession: \"clerks\", amount: 3",
            "officials",
            "professions",
        ),
        ("tech: \"puddling\"", "tech_bonuses", "techs"),
        ("method: \"hand_mining\"", "schools", "methods"),
        (
            "profession: \"clerks\", amount: 0.1",
            "scholars",
            "professions",
        ),
        ("good: \"iron\"", "supplies", "goods"),
    ];
    for (from, expected, file) in cases {
        let to = from.replacen(": \"", ": \"no_such_", 1);
        let error = load_with(&format!("gov_unknown_{expected}"), FILE, from, &to);
        assert!(
            matches!(&error, Err(DefsError::UnknownReference { site, field, target, .. })
                if site.file == FILE && *field == expected && target.contains(file)),
            "{expected}: {error:?}"
        );
    }
}

#[test]
fn numbers_outside_their_range_are_rejected() {
    let cases = [
        // The least a law allows is above the most.
        ("least: 0.5, most: 10.0", "least: 0.5, most: 0.4", "most"),
        ("least: 0.0, most: 1.0", "least: 0.0, most: 1.1", "most"),
        ("least: 0.0, most: 10.0", "least: -0.1, most: 10.0", "least"),
        ("growth: 1.0", "growth: -1.0", "growth"),
        ("bureaucracy: 2.0", "bureaucracy: 0.0", "bureaucracy"),
        ("rent: 0.25", "rent: 1.0", "rent"),
        ("sites: Some(2)", "sites: Some(0)", "sites"),
        ("state_share: 0.5", "state_share: 1.0", "state_share"),
        (
            "bondage_unrest: 0.5",
            "bondage_unrest: -0.5",
            "bondage_unrest",
        ),
        ("clout: 1.5", "clout: 0.0", "stances"),
        ("wealth_unit: 0.5", "wealth_unit: 0.0", "wealth_unit"),
        ("wage_weight: 8.0", "wage_weight: -8.0", "wage_weight"),
        ("unrest_at: 12.0", "unrest_at: 0.0", "unrest_at"),
        ("approval: -6.0", "approval: NaN", "tariff_interests"),
        ("amount: 3.0", "amount: 0.0", "officials"),
        ("bonus: 0.3", "bonus: 0.0", "tech_bonuses"),
        ("points_per_level: 1.5", "points_per_level: 0.0", "schools"),
        ("military: 0.25", "military: 0.2", "starting_shares"),
        ("society: 0.25", "society: -0.25", "starting_shares"),
        (
            "growth_per_month: 0.1",
            "growth_per_month: 1.5",
            "growth_per_month",
        ),
        ("amount: 4.0", "amount: 0.0", "supplies"),
    ];
    for (case, (from, to, expected)) in cases.into_iter().enumerate() {
        let error = load_with(&format!("gov_number_{case}"), FILE, from, to);
        assert!(
            matches!(&error, Err(DefsError::BadNumber { site, field, .. })
                if site.file == FILE && *field == expected),
            "{to}: {error:?}"
        );
    }
}

#[test]
fn a_campaign_starts_under_one_law_of_each_kind_that_needs_no_tech() {
    let cases = [
        ("taxation: \"any_tax\"", "taxation: \"home_rule\""),
        ("taxation: \"any_tax\"", "taxation: \"low_tax\""),
    ];
    for (case, (from, to)) in cases.into_iter().enumerate() {
        let error = load_with(&format!("gov_start_{case}"), FILE, from, to);
        assert!(
            matches!(&error, Err(DefsError::NotAStartingLaw { field, .. }) if *field == "taxation"),
            "{to}: {error:?}"
        );
    }
}

#[test]
fn nothing_is_stated_twice() {
    let twice = load_with("gov_law", FILE, "key: \"any_tax\"", "key: \"low_tax\"");
    assert!(
        matches!(twice, Err(DefsError::Duplicate { .. })),
        "{twice:?}"
    );
    let cases = [
        (
            "(group: \"workingmen\", approval: -4.0, clout: 1.5)",
            "stances",
        ),
        (
            "(group: \"workingmen\", good: \"coal\", approval: -6.0)",
            "tariff_interests",
        ),
        ("(profession: \"clerks\", amount: 3.0)", "officials"),
        ("(tech: \"puddling\", bonus: 0.3)", "tech_bonuses"),
        (
            "(method: \"hand_mining\", points_per_level: 1.5)",
            "schools",
        ),
        ("(good: \"iron\", amount: 4.0)", "supplies"),
    ];
    for (item, expected) in cases {
        let to = format!("{item}, {item}");
        let error = load_with(&format!("gov_twice_{expected}"), FILE, item, &to);
        assert!(
            matches!(&error, Err(DefsError::RepeatedReference { field, .. }) if *field == expected),
            "{expected}: {error:?}"
        );
    }
}

#[test]
fn a_directory_without_governance_uses_the_built_in_one() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let defs = load_defs(&data).expect("data/ is valid");
    let governance = &defs.governance;
    // The three countries of 1836 had wide powers over tariffs and taxes in earlier versions.
    let starting = governance.starting_laws.each();
    let effects = starting.map(|law| governance.laws[law].effect);
    let (least, growth, bureaucracy) = (0.0, 1.0, 1.0);
    let expected = [
        LawEffect::Trade { least, most: 5.0 },
        LawEffect::Taxation { least, most: 1.0 },
        LawEffect::Colonial {
            growth,
            bureaucracy,
        },
        LawEffect::Land {
            rent: 0.0,
            bound: false,
        },
        LawEffect::Labor { slavery: false },
        // Partners who know each other, until companies may sell shares to anyone.
        LawEffect::Business {
            sites: Some(3),
            holds_back: true,
            state_share: 0.0,
        },
    ];
    assert_eq!(effects, expected);
    assert!(governance.laws.iter().any(|law| law.unlocked_by.is_some()));
    // data/ ships its own governance.ron with 4 university schools across eras 1-4 (#18).
    assert_eq!(governance.research.schools.len(), 4);
    assert_eq!(governance.colonization.supplies.len(), 3);

    // Built-in governance fallback when governance.ron is omitted from a directory.
    let no_gov = std::env::temp_dir().join("iron_ledger_built_in_gov_fallback");
    let _ = fs::remove_dir_all(&no_gov);
    fs::create_dir_all(&no_gov).expect("create temp dir");
    let slice = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/north_atlantic");
    for entry in fs::read_dir(&slice).expect("north_atlantic exists") {
        let entry = entry.expect("dir entry");
        if entry.file_name() != FILE && entry.path().is_file() {
            fs::copy(entry.path(), no_gov.join(entry.file_name())).expect("copy ron");
        }
    }
    let built_in = load_defs(&no_gov).expect("fallback governance loads");
    assert_eq!(built_in.governance.research.schools.len(), 2);

    // Like the built-in economy, it asks for the groups of the real data directory.
    let dir = copy_of_valid("missing_governance");
    fs::remove_file(dir.join(FILE)).expect("copied fixture exists");
    let missing = load_defs(&dir);
    assert!(
        matches!(&missing, Err(DefsError::UnknownReference { key, .. }) if key == "industrialists"),
        "the fixture has no industrialists: {missing:?}"
    );

    let broken = load_with("broken_governance", FILE, "politics:", "politicks:");
    assert!(matches!(broken, Err(DefsError::Parse { .. })), "{broken:?}");
}
