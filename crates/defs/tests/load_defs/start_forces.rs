//! Fleets and armies that countries have on the first day.

use defs::{load_defs, DefsError, DesignFlaw, NodeId, StartForce};

use crate::fixture::copy_of_valid;

const STEAMER: &str = r#"[("wooden_hull", 1), ("side_lever_engine", 1), ("coal_bunker", 1)]"#;

/// The valid scenario with one force at a node, and engines for Britain.
fn with_force(
    name: &str,
    node: &str,
    parts: &str,
    count: u16,
) -> Result<Vec<StartForce>, DefsError> {
    let dir = copy_of_valid(name);
    let path = dir.join("scenario.ron");
    let text = std::fs::read_to_string(&path).expect("copied fixture is readable");
    let force = format!(r#"forces: [(node: "{node}", parts: {parts}, count: {count})],"#);
    let text = text
        .replacen(r#"["puddling"]"#, r#"["hot_blast", "puddling"]"#, 1)
        .replacen("    pops: [", &format!("    {force}\n    pops: ["), 1);
    std::fs::write(&path, text).expect("test directory is writable");
    load_defs(&dir).map(|defs| defs.scenario.forces)
}

#[test]
fn a_country_may_start_with_forces() {
    let forces = with_force("start_forces", "london", STEAMER, 3).expect("a sound fleet at a port");
    let [fleet] = forces[..] else {
        panic!("one fleet: {forces:?}");
    };
    assert_eq!((fleet.node, fleet.count), (NodeId(0), 3));
    assert_eq!(fleet.parts.iter().count(), 3);
}

#[test]
fn forces_that_nobody_could_have_are_rejected() {
    let army = r#"[("line_infantry", 1)]"#;
    let error = |name, node, parts, count| with_force(name, node, parts, count).expect_err(name);
    let found = error("force_at_frontier", "cape", army, 1);
    assert!(matches!(found, DefsError::NobodyThere { .. }), "{found}");
    let found = error("fleet_inland", "wigan", STEAMER, 1);
    assert!(matches!(found, DefsError::NoSeaLane { .. }), "{found}");
    let found = error("fleet_adrift", "london", r#"[("wooden_hull", 1)]"#, 1);
    let adrift = DesignFlaw::NoEngine;
    assert!(
        matches!(found, DefsError::UnsoundDesign { flaw, .. } if flaw == adrift),
        "{found}"
    );
    let found = error("ahead_of_its_time", "paris", STEAMER, 1);
    assert!(
        matches!(&found, DefsError::UnknownTech { tech, .. } if tech == "hot_blast"),
        "{found}"
    );
    let found = error("nobody_in_it", "london", army, 0);
    assert!(
        matches!(found, DefsError::BadNumber { field: "count", .. }),
        "{found}"
    );
}
