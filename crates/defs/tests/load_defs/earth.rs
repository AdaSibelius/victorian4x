//! Edge validation of the full 1836–1914 Earth dataset shipped in `data/` (issue #17).

use std::collections::BTreeSet;
use std::path::Path;

use defs::{load_defs, Control, LawEffect};

#[test]
fn full_earth_map_loads_cleanly_and_is_connected() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let defs = load_defs(&data).expect("data/ Earth scenario validates cleanly");
    let scenario = &defs.scenario;

    assert_eq!(defs.goods.len(), 50);
    assert!(
        scenario.nodes.len() >= 2_400,
        "nodes: {}",
        scenario.nodes.len()
    );
    assert!(
        scenario.links.len() >= 5_800,
        "links: {}",
        scenario.links.len()
    );
    assert!(
        scenario.countries.len() >= 50,
        "countries: {}",
        scenario.countries.len()
    );

    let frontiers = scenario
        .nodes
        .iter()
        .filter(|node| node.control == Control::Frontier)
        .count();
    assert!(frontiers >= 200, "frontiers: {frontiers}");

    // Every good is produced by at least one starting building on day 1.
    let mut produced = BTreeSet::new();
    for building in &scenario.buildings {
        for output in &defs.methods[building.method].outputs {
            produced.insert(output.good);
        }
    }
    assert_eq!(produced.len(), defs.goods.len());

    // Serfdom and slavery exist historically in 1836 and follow ADR-059.
    let serf_states = scenario
        .countries
        .iter()
        .filter(|country| {
            let laws = defs.governance.laws_of(country);
            matches!(
                defs.governance.laws[laws.land].effect,
                LawEffect::Land { bound: true, .. }
            )
        })
        .count();
    let enslaved_pops = scenario.pops.iter().filter(|pop| pop.enslaved).count();
    assert!(serf_states >= 3, "serfdom states: {serf_states}");
    assert!(
        enslaved_pops > 0,
        "expected historical enslaved pops in 1836"
    );

    // Entire 2,500-node network is one connected component.
    let mut adj = vec![Vec::new(); scenario.nodes.len()];
    for link in scenario.links.iter() {
        let (a, b) = (link.from.0 as usize, link.to.0 as usize);
        adj[a].push(b);
        adj[b].push(a);
    }
    let mut seen = vec![false; scenario.nodes.len()];
    let mut stack = vec![0usize];
    seen[0] = true;
    let mut reached = 1usize;
    while let Some(u) = stack.pop() {
        for &v in &adj[u] {
            if !seen[v] {
                seen[v] = true;
                reached += 1;
                stack.push(v);
            }
        }
    }
    assert_eq!(
        reached,
        scenario.nodes.len(),
        "disconnected nodes in Earth graph"
    );
}
