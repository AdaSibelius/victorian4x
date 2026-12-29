//! What rivals build, widen, and study.

use defs::{Control, TechBranch, Work};

use super::*;

#[test]
fn a_rival_studies_the_cheapest_tech_of_each_branch_that_it_can() {
    let mut world = scenario(42, |_| {});
    run(&mut world, 31);
    let defs = world.defs().clone();
    let studied = |country| {
        let research = &world.state().countries.research[country];
        TechBranch::ALL.map(|branch| {
            research
                .active_in(branch)
                .map(|t| defs.techs[t].key.as_str())
        })
    };
    // France knows puddling, the steam engine, joint-stock companies, and percussion caps. Power
    // looms cost 160 and hot blast 180; statistics 160 and railroad charters 180; paddle steamers
    // 180 and rifled muskets 220.
    let french = ["power_looms", "central_statistics", "paddle_warships"];
    assert_eq!(studied(FRANCE), french.map(Some));
    assert_eq!(studied(BRITAIN), [None; 3]);
}

#[test]
fn a_rival_keeps_its_reserve() {
    let mut world = scenario(42, |defs| {
        defs.ai.industry.reserve_weeks = 1e9;
        // What owners build is theirs to decide.
        defs.livelihoods.owners.projects = 0;
    });
    let before = RIVALS.map(|country| levels(&world, country));
    run(&mut world, 200);
    assert_eq!(RIVALS.map(|country| levels(&world, country)), before);
    let state = world.state();
    assert!(state.nodes.projects.iter().all(Vec::is_empty));
    assert!(state.buildings.pending.iter().all(Option::is_none));
    assert!(state.forces.yards.is_empty());
}

#[test]
fn a_rival_widens_a_link_that_is_full_before_it_builds_anything_else() {
    // So little traffic counts as full.
    let mut world = scenario(42, |defs| defs.ai.industry.link_load = 1e-3);
    run(&mut world, 31);
    let state = world.state();
    let french = |node: &NodeId| state.nodes.owner[*node] == Some(FRANCE);
    let nodes = state.nodes.owner.ids().filter(french);
    let works: Vec<Work> = nodes
        .flat_map(|node| state.nodes.projects[node].iter().map(|p| p.work))
        .collect();
    assert!(matches!(works[0], Work::Link(_)), "{works:?}");
    // One new level at a time.
    assert_eq!(works.iter().filter(|work| **work == works[0]).count(), 1);
}

#[test]
fn a_fuller_link_elsewhere_does_not_keep_a_rival_from_widening_its_own() {
    // Little traffic counts as full, but British links are far fuller, and nobody widens them.
    let mut world = scenario(42, |defs| {
        defs.ai.industry.link_load = 1e-3;
        let nodes = &defs.scenario.nodes;
        let british = |node: NodeId| nodes[node].control == Control::Country(BRITAIN);
        for link in &mut *defs.scenario.links {
            link.level *= if british(link.from) && british(link.to) {
                1
            } else {
                100
            };
        }
    });
    run(&mut world, 31);
    let (state, links) = (world.state(), &world.defs().scenario.links);
    for country in RIVALS {
        let ours = |node: &NodeId| state.nodes.owner[*node] == Some(country);
        let nodes = state.nodes.owner.ids().filter(ours);
        let mut works = nodes.flat_map(|node| state.nodes.projects[node].iter().map(|p| p.work));
        let widens = works.any(|work| match work {
            Work::Link(link) => [links[link].from, links[link].to].iter().any(ours),
            _ => false,
        });
        assert!(widens, "{country:?} widens nothing");
    }
}

#[test]
fn what_a_rival_builds_was_wanted_at_its_market_and_pays_for_itself() {
    let mut world = scenario(42, |defs| defs.ai.industry.projects = 1);
    let mut built = 0;
    for _ in 0..730 {
        let before = world.clone();
        run(&mut world, 1);
        for node in world.state().nodes.owner.ids() {
            let new = &world.state().nodes.projects[node];
            let old = &before.state().nodes.projects[node];
            let Some(project) = new.last().filter(|p| old.iter().all(|o| o.id != p.id)) else {
                continue;
            };
            let Work::Building { method, .. } = project.work else {
                continue;
            };
            built += 1;
            // Markets are as the last weekly clearing left them.
            let market = &world.state().nodes.market[node];
            let method = &world.defs().methods[method];
            for made in &method.outputs {
                assert!(market.demand[made.good] > market.supply[made.good]);
            }
            for used in &method.inputs {
                assert!(market.supply[used.good] >= market.demand[used.good] + used.amount);
            }
        }
    }
    assert!(built >= 4, "{built} in two years");
}

#[test]
fn a_world_without_rivals_that_act_leaves_every_country_as_it_is() {
    let mut world = scenario(42, |defs| {
        defs.ai.enabled = false;
        defs.livelihoods.owners.projects = 0;
    });
    run(&mut world, 200);
    let state = world.state();
    assert!(state.log.is_empty() && state.nodes.projects.iter().all(Vec::is_empty));
    // Whoever is not a rival takes commands from its player.
    let (country, permille) = (FRANCE, 200);
    let command = WorldCommand::SetIncomeTax { country, permille };
    assert_eq!(world.submit(command), Ok(()));
}
