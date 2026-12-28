//! Crowded links, their priorities, and their upgrades.

use defs::{Cause, Defs, GoodId, LinkModeId, LinkPriority, WorldCommand};
use sim::Posting;

use crate::common::{run, BRITAIN};
use crate::setup::*;

/// Two levels of 10 tons: a quarter of the 80 tons of coal that London needs a week.
fn narrow_road(defs: &mut Defs) {
    defs.link_modes[LinkModeId(0)].capacity_per_level = 10.0;
}

#[test]
fn cargo_above_ninety_percent_of_a_link_pays_the_surcharge() {
    let mut world = coal_for_london(0.64, narrow_road);
    weeks(&mut world, 1);
    // 18 tons at the normal 0.32 a ton, then four times half a ton at 1.5, 2, 2.5, and 3 times
    // that: each step pays the cost at the load it leads to.
    let paid: Vec<_> = world
        .state()
        .shipments
        .iter()
        .map(|shipment| (shipment.amount() * 2.0, shipment.freight))
        .collect();
    let expected = [
        (18.0, 5.76),
        (0.5, 0.24),
        (0.5, 0.32),
        (0.5, 0.4),
        (0.5, 0.48),
    ];
    assert_eq!(paid.len(), expected.len(), "{paid:?}");
    for (paid, expected) in paid.iter().zip(expected) {
        assert_close(paid.0, expected.0);
        assert_close(paid.1, expected.1);
    }

    let mut terms = Vec::new();
    assert_close(world.explain_link_load(ROAD, Some(&mut terms)), 1.0);
    assert_eq!(terms[0].cause, Cause::Cargo(COAL));
    terms.clear();
    assert_close(world.explain_freight_cost(ROAD, Some(&mut terms)), 0.96);
    assert_eq!(terms[0].cause, Cause::Distance);
    assert_close(terms[0].amount, 0.32);
    assert_eq!(terms[1].cause, Cause::Congestion);
    assert_close(terms[1].amount, 0.64);
    assert_close(world.explain_congestion_surcharge(ROAD, None), 0.64);

    // Seven days later that week's cargo no longer counts.
    run(&mut world, 6);
    assert_close(world.explain_link_load(ROAD, None), 1.0);
    let mut quiet = coal_for_london(0.64, |_| {});
    weeks(&mut quiet, 1);
    assert_eq!(quiet.explain_congestion_surcharge(ROAD, None), 0.0);
    assert_close(quiet.explain_freight_cost(ROAD, None), 0.32);
}

#[test]
fn a_link_with_a_priority_carries_those_goods_first() {
    // The mine also digs iron, which earns more per ton than coal. Only coal is an input of a
    // method, though.
    let tons_with = |priority: Option<LinkPriority>| {
        let mut world = coal_for_london(0.64, |defs| {
            narrow_road(defs);
            defs.methods[HAND_MINING].outputs.push(amount(IRON, 30.0));
            defs.professions[CLERKS].basic_needs.push(amount(IRON, 1.0));
        });
        if let Some(priority) = priority {
            let (country, link) = (BRITAIN, ROAD);
            let command = WorldCommand::SetLinkPriority {
                country,
                link,
                priority,
            };
            world.submit(command).expect("Britain owns both ends");
        }
        weeks(&mut world, 1);
        let shipments = &world.state().shipments;
        let units = |good: GoodId| shipments.iter().filter(move |s| s.good == good);
        [COAL, IRON].map(|good| units(good).map(sim::Shipment::amount).sum::<f64>())
    };
    let [coal, iron] = tons_with(None);
    assert!(coal == 0.0 && iron > 13.0, "{coal} coal, {iron} iron");
    let [coal, iron] = tons_with(Some(LinkPriority::Materials));
    assert!(coal > 9.9 && iron == 0.0, "{coal} coal, {iron} iron");
    // Clerks need both to live, so profit decides again.
    let [coal, iron] = tons_with(Some(LinkPriority::Necessities));
    assert!(coal == 0.0 && iron > 13.0, "{coal} coal, {iron} iron");
}

#[test]
fn an_upgraded_link_uses_up_real_goods_and_carries_more() {
    let mut world = world(|defs| {
        staff_the_ironworks(defs);
        defs.link_modes[LinkModeId(0)].upgrade_cost = vec![amount(IRON, 10.0)];
    });
    let (country, node, link) = (BRITAIN, WIGAN, ROAD);
    let command = WorldCommand::UpgradeLink {
        country,
        node,
        link,
    };
    world.submit(command).expect("the road ends at Wigan");
    assert_close(world.explain_link_capacity(ROAD, None), 200.0);
    // As for a building: delivered by the market of day 7, then 90 days of work.
    run(&mut world, 7);
    let state = world.state();
    let paid = state.countries.ledger[BRITAIN].posted[Posting::ConstructionMaterials as usize];
    assert_close(paid, -10.0 * state.nodes.market[WIGAN].price[IRON]);
    assert_close(state.nodes.projects[WIGAN][0].delivered[IRON], 10.0);
    run(&mut world, 89);
    assert_eq!(world.state().links.level[ROAD], 2);
    run(&mut world, 1);
    assert_eq!(world.state().links.level[ROAD], 3);
    assert!(world.state().nodes.projects[WIGAN].is_empty());
    assert_close(world.explain_link_capacity(ROAD, None), 300.0);
}

#[test]
fn a_link_is_not_upgraded_without_its_materials() {
    // Without the ironworks nobody sells iron.
    let mut world = world(|defs| {
        defs.scenario.buildings.remove(1);
        defs.link_modes[LinkModeId(0)].upgrade_cost = vec![amount(IRON, 10.0)];
    });
    let (country, node, link) = (BRITAIN, WIGAN, ROAD);
    let command = WorldCommand::UpgradeLink {
        country,
        node,
        link,
    };
    world.submit(command).expect("the road ends at Wigan");
    run(&mut world, 300);
    assert_eq!(world.state().links.level[ROAD], 2);
    assert_eq!(world.state().nodes.projects[WIGAN][0].days_worked, 0);
}
