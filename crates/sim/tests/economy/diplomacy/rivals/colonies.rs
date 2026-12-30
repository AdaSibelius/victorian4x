//! When rivals found colonies, and what they leave to the player.

use super::*;

const HEAD_START: u32 = 24;

fn node(world: &World, key: &str) -> NodeId {
    let nodes = &world.defs().scenario.nodes;
    let found = nodes.ids().find(|id| nodes[*id].key == key);
    found.expect("it is in scenario.ron")
}

/// Who builds up a colony, and where.
fn colonies(world: &World) -> Vec<(NodeId, CountryId)> {
    let colonies = &world.state().nodes.colony;
    let founder = |node| colonies[node].as_ref().map(|colony| (node, colony.country));
    colonies.ids().filter_map(founder).collect()
}

/// Rivals who claim what they can on 1 February 1836, or after `months`.
fn eager(months: u32, change: impl FnOnce(&mut Defs)) -> World {
    scenario(42, |defs| {
        defs.ai.colonies.head_start_months = months;
        change(defs);
    })
}

#[test]
fn rivals_leave_every_frontier_to_the_player_for_the_head_start() {
    let mut world = scenario(42, |_| {});
    assert_eq!(
        world.defs().ai.colonies.head_start_months,
        HEAD_START,
        "the built-in number"
    );
    // 1 January 1838 is day 366 + 365, because 1836 is a leap year.
    run(&mut world, 730);
    assert_eq!(colonies(&world), []);
    run(&mut world, 1);
    let coast = node(&world, "west_african_coast");
    // Le Havre has a lane to the coast. Hamburg has none.
    assert_eq!(colonies(&world), [(coast, FRANCE)]);
    let claimed = Interrupt::FrontierClaimed {
        node: coast,
        by: FRANCE,
    };
    let last = world.state().log.last().map(|entry| entry.interrupt);
    assert!(happened(&world, |event| event == claimed), "{last:?}");
}

#[test]
fn what_the_player_claims_first_is_no_rivals() {
    let mut world = eager(0, |_| {});
    let country = BRITAIN;
    let frontiers = ["west_african_coast", "cape_outpost"].map(|key| node(&world, key));
    for node in frontiers {
        order(&mut world, WorldCommand::ClaimFrontier { country, node });
    }
    run(&mut world, 60);
    assert_eq!(colonies(&world), frontiers.map(|node| (node, BRITAIN)));
}

#[test]
fn a_colony_that_is_done_opens_the_way_to_the_next_frontier() {
    let mut world = eager(0, |_| {});
    let coast = node(&world, "west_african_coast");
    run(&mut world, 365);
    // No lane joins France and the Cape.
    assert_eq!(colonies(&world), [(coast, FRANCE)]);
    for _ in 0..5 * 365 {
        if world.state().nodes.owner[coast].is_some() {
            break;
        }
        run(&mut world, 1);
    }
    assert_eq!(world.state().nodes.owner[coast], Some(FRANCE));
    // One does join the Cape and the coast.
    let cape = node(&world, "cape_outpost");
    assert_eq!(colonies(&world), [(cape, FRANCE)]);
}

#[test]
fn a_rival_without_money_or_officials_claims_nothing() {
    let poor = eager(0, |defs| defs.ai.industry.reserve_weeks = 1e9);
    let idle = eager(0, |defs| defs.governance.colonization.bureaucracy = 1e6);
    for mut world in [poor, idle] {
        run(&mut world, 200);
        assert_eq!(colonies(&world), []);
    }
}

#[test]
fn a_colony_of_a_rival_is_news_and_a_claim_of_the_player_is_not() {
    let mut world = eager(0, |_| {});
    let mut news = Vec::new();
    for _ in 0..40 {
        news.extend(world.tick_day());
    }
    let is_claim = |event: &Interrupt| matches!(event, Interrupt::FrontierClaimed { .. });
    assert_eq!(news.iter().filter(|event| is_claim(event)).count(), 1);

    let mut world = scenario(42, |_| {});
    let (country, node) = (BRITAIN, node(&world, "cape_outpost"));
    order(&mut world, WorldCommand::ClaimFrontier { country, node });
    assert_eq!(world.tick_day(), None);
    assert!(happened(&world, |event| is_claim(&event)));
}

#[test]
fn a_rival_leaves_the_frontiers_of_a_partition_to_a_friend_and_not_to_an_enemy() {
    for (pact_broken, claims) in [(0.0, false), (100.0, true)] {
        let mut world = eager(0, |defs| {
            defs.diplomacy.relations.pact_broken = pact_broken;
            // London is nearer to the coast than Le Havre.
            let nodes = &mut defs.scenario.nodes;
            let london = nodes.ids().find(|id| nodes[*id].key == "london");
            nodes[london.expect("it is in scenario.ron")].position = (-18.0, 70.0);
        });
        sign(&mut world, BRITAIN, FRANCE, Pact::Partition);
        let trade = sign(&mut world, BRITAIN, FRANCE, Pact::Trade);
        let country = BRITAIN;
        let treaty = trade;
        order(&mut world, WorldCommand::EndTreaty { country, treaty });
        let relations = world.explain_relations(BRITAIN, FRANCE, None);
        assert_eq!(relations < 0.0, claims, "{relations}");
        run(&mut world, 60);
        assert_eq!(!colonies(&world).is_empty(), claims);
    }
}
