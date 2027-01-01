//! Gate #6, parts 1 and 3, in the real scenario: a trade pact brings more trade, and a war that is
//! won moves a node to another country, with its markets and freight.

use std::sync::Arc;

use defs::{Cause, Posting};
use sim::Shipment;

use super::sound::assert_sound;
use super::*;
use crate::conservation::{assert_goods_kept, money};

const SEEDS: std::ops::Range<u64> = 0..6;
/// Of the pact, whose effect harvests and the routes that follow from them can hide for a while.
const PACT_SEEDS: std::ops::Range<u64> = 0..20;

/// Companies build nothing, because the materials for one place of business outweigh what a border
/// does to the trade of a port.
fn scenario(seed: u64) -> World {
    let mut defs = scenario_defs();
    defs.companies.growth.payback_weeks = 0.0;
    World::new(Arc::new(defs), seed)
}

fn place(world: &World, key: &str) -> NodeId {
    let nodes = &world.defs().scenario.nodes;
    let found = nodes.ids().find(|id| nodes[*id].key == key);
    found.expect("the node is in scenario.ron")
}

fn part(world: &World, key: &str, count: u16) -> Part {
    let components = &world.defs().components;
    let found = components.ids().find(|id| components[*id].key == key);
    Part {
        component: found.expect("the component is in components.ron"),
        count,
    }
}

/// Tons that left for another node in the next `count` weeks, of shipments that `wanted` picks.
fn tons_in(world: &mut World, count: u32, wanted: impl Fn(&World, &Shipment) -> bool) -> f64 {
    let mut tons = 0.0;
    for _ in 0..count * 7 {
        world.tick_day();
        let state = world.state();
        let today = state
            .shipments
            .iter()
            .filter(|s| s.departed == state.days_elapsed);
        let wanted = today.filter(|shipment| wanted(world, shipment));
        tons += wanted
            .map(|s| s.amount() * world.defs().goods[s.good].tons_per_unit)
            .sum::<f64>();
    }
    tons
}

fn owners(world: &World, shipment: &Shipment) -> [Option<CountryId>; 2] {
    [shipment.from, shipment.to].map(|node| world.state().nodes.owner[node])
}

#[test]
fn a_trade_pact_lowers_tariffs_and_brings_more_freight_across_the_border() {
    let (mut all_before, mut all_after) = (0.0, 0.0);
    for seed in PACT_SEEDS {
        let mut without = scenario(seed);
        // Harvests, and with them the seeds, differ from the first New Year on.
        run(&mut without, 380);
        let mut with = without.clone();
        sign(&mut with, BRITAIN, FRANCE, Pact::Trade);
        run(&mut without, 2);
        for good in with.defs().goods.ids() {
            for [a, b] in [[BRITAIN, FRANCE], [FRANCE, BRITAIN]] {
                let rates = [&without, &with].map(|w| w.explain_tariff_rate(a, b, good, None));
                assert!(rates[0] > 0.0 && rates[1] == 0.5 * rates[0], "{rates:?}");
            }
        }
        let between = |world: &World, shipment: &Shipment| {
            let owners = owners(world, shipment);
            owners.contains(&Some(BRITAIN)) && owners.contains(&Some(FRANCE))
        };
        let [before, after] = [&mut without, &mut with].map(|w| tons_in(w, 26, between));
        assert!(
            before > 0.0 && after > before,
            "seed {seed}: {before} tons without, {after} with the pact"
        );
        all_before += before;
        all_after += after;
    }
    assert!(
        all_after > 1.05 * all_before,
        "{all_before} tons without, {all_after} with the pact"
    );
}

/// Britain with two frigates and an army of 8,000 at London, in the second year or later.
fn armed_britain(seed: u64) -> (World, FormationId, FormationId) {
    let mut world = scenario(seed);
    let country = BRITAIN;
    let frigate = [
        part(&world, "wooden_frigate_hull", 1),
        part(&world, "full_sail_rig", 1),
        part(&world, "long_32_pounder", 20),
    ];
    let army = [part(&world, "line_infantry", 1)];
    let london = place(&world, "london");
    let types = &world.defs().buildings;
    let kind = |key: &str| types.ids().find(|id| types[*id].key == key);
    let yards = ["shipyard", "arsenal"].map(|key| {
        let kind = kind(key).expect("the building is in buildings.ron");
        building_of(&world, london, kind)
    });
    for parts in [&frigate[..], &army[..]] {
        let parts = Parts::new(parts).expect("they are few");
        submit(&mut world, WorldCommand::SaveDesign { country, parts });
    }
    run(&mut world, 1);
    for (design, count) in [(DesignId(0), 2), (DesignId(1), 8)] {
        let units = WorldCommand::OrderUnits {
            country,
            building: yards[design.0 as usize],
            design,
            count,
        };
        submit(&mut world, units);
    }
    while world.state().forces.formations.node.len() < 2 {
        world.tick_day();
        assert!(
            world.state().days_elapsed < 1000,
            "seed {seed}: never armed"
        );
    }
    // Crews and soldiers need some time to get ready.
    run(&mut world, 60);
    let formations = &world.state().forces.formations;
    let of = |design| {
        formations
            .design
            .ids()
            .find(|id| formations.design[*id] == design)
    };
    let [fleet, army] = [DesignId(0), DesignId(1)].map(|d| of(d).expect("both are finished"));
    (world, fleet, army)
}

#[test]
fn a_blockade_starves_a_port_and_the_peace_that_follows_moves_it_across_the_border() {
    // Without and with the war, summed over all seeds.
    let mut french_shares = [0.0; 2];
    for seed in SEEDS {
        let (mut world, fleet, army) = armed_britain(seed);
        let [london, le_havre, paris] =
            ["london", "le_havre", "paris"].map(|key| place(&world, key));
        let links = &world.defs().scenario.links;
        let channel = links
            .ids()
            .find(|id| (links[*id].from, links[*id].to) == (london, le_havre));
        let channel = channel.expect("a sea lane crosses the Channel");
        let mut peaceful = world.clone();

        let terms = [Demand::Cession(le_havre), Demand::Reparations];
        war_for(&mut world, &terms);
        let front = front_at(&world, le_havre);
        submit(
            &mut world,
            assign(BRITAIN, fleet, Mission::SeaLane(channel)),
        );
        order(&mut world, assign(BRITAIN, army, Mission::Front(front)));
        run(&mut peaceful, 3);
        let capacity = |world: &World| world.explain_link_capacity(channel, None);
        assert!(capacity(&world) < 0.7 * capacity(&peaceful), "seed {seed}");
        assert_eq!(
            world.state().links.open[channel],
            1.0 - world.explain_blockade(channel, None)
        );

        let peace = WorldCommand::OfferPeace {
            country: BRITAIN,
            war: WAR,
            demands: demands(&terms),
        };
        submit(&mut world, peace);
        let willing =
            |world: &World| world.explain_peace_acceptance(WAR, 1, &demands(&terms), None) >= 0.0;
        let mut days = 0;
        let pounds = money(world.state());
        while !willing(&world) {
            let before = world.clone();
            world.tick_day();
            let weekly = world.state().days_elapsed.is_multiple_of(7);
            if weekly && !world.state().date.is_first_of_month() {
                assert_goods_kept(&before, &world);
            }
            assert_sound(&world);
            // No goods cross to the enemy.
            let state = world.state();
            let today = state
                .shipments
                .iter()
                .filter(|s| s.departed == state.days_elapsed);
            for shipment in today {
                let holders = [shipment.from, shipment.to].map(|node| state.holder(node));
                let enemies = [Some(BRITAIN), Some(FRANCE)];
                assert!(!enemies.iter().all(|enemy| holders.contains(enemy)));
            }
            days += 1;
            assert!(days < 400, "seed {seed}: France never gives in");
        }
        assert_eq!(world.state().holder(le_havre), Some(BRITAIN), "seed {seed}");
        assert_eq!(world.state().nodes.owner[le_havre], Some(FRANCE));

        let country = FRANCE;
        order(&mut world, WorldCommand::AcceptPeace { country, war: WAR });
        assert_sound(&world);
        let state = world.state();
        assert_eq!(state.nodes.owner[le_havre], Some(BRITAIN));
        assert!(state.diplomacy.occupied.is_empty());
        assert!(state.diplomacy.fronts.iter().all(|front| !front.open));
        assert!(state.links.open.iter().all(|open| *open == 1.0));

        // From now on the border runs between Le Havre and Paris, not through the Channel. So the
        // port turns from France to Britain.
        run(&mut peaceful, days + 1);
        let with = |country: CountryId| {
            move |world: &World, s: &Shipment| {
                let elsewhere = |node: NodeId| {
                    node != le_havre && world.state().nodes.owner[node] == Some(country)
                };
                (s.from == le_havre && elsewhere(s.to)) || (s.to == le_havre && elsewhere(s.from))
            }
        };
        let [mut after, mut before] = [&world, &peaceful].map(World::clone);
        let british = [&mut before, &mut after].map(|w| tons_in(w, 26, with(BRITAIN)));
        let french = [&mut peaceful, &mut world].map(|w| tons_in(w, 26, with(FRANCE)));
        let french_share = [0, 1].map(|at| french[at] / (british[at] + french[at]));
        assert!(
            french_share[1] < french_share[0],
            "seed {seed}: {british:?} tons to and from Britain, {french:?} to and from France"
        );
        for (sum, share) in french_shares.iter_mut().zip(french_share) {
            *sum += share;
        }
        let (mut duties, mut taxed) = (0.0, false);
        for _ in 0..70 {
            world.tick_day();
            assert_sound(&world);
            for shipment in &world.state().shipments {
                let ends = (shipment.from, shipment.to);
                if shipment.departed <= world.state().days_elapsed - 7 {
                    continue;
                }
                if ends == (london, le_havre) || ends == (le_havre, london) {
                    assert_eq!(shipment.duty, None);
                } else if ends == (le_havre, paris) || ends == (paris, le_havre) {
                    let duty = shipment.duty.expect("they are in two countries now");
                    let charged = if ends.1 == paris {
                        (FRANCE, BRITAIN)
                    } else {
                        (BRITAIN, FRANCE)
                    };
                    assert_eq!((duty.importer, duty.partner), charged);
                    duties += duty.pounds;
                }
            }
            let mut terms = Vec::new();
            world.explain_posting(BRITAIN, Posting::IncomeTax, Some(&mut terms));
            let pops = &world.state().pops;
            taxed |= terms
                .iter()
                .any(|term| matches!(term.cause, Cause::Pop(pop) if pops.node[pop] == le_havre));
        }
        assert!(duties > 0.0 && taxed, "seed {seed}: {duties}");
        let change = money(world.state()) - pounds;
        assert!(change.abs() < 1e-3, "seed {seed}: {change} pounds");
    }
    // Where most of the trade of the port was British before, little is left to turn.
    let [without, with] = french_shares;
    assert!(with < 0.9 * without, "{with} of {without}");
}
