//! The index behind a snapshot, compared with a search of the whole world for each figure.

mod common;

use std::path::Path;
use std::sync::Arc;

use common::{assert_same_as_searched, assert_same_demands};
use defs::{load_defs, TickSpeed};
use runner::Projector;
use sim::World;

const YEARS: u32 = 5;

/// The shipped map on days of all kinds. Rivals who do not mind a war fight one early on, with
/// allies, occupied nodes, armies, pacts, and truces.
fn assert_shipped_map_keeps_its_figures(seed: u64, risk_of_war: Option<f64>) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/north_atlantic");
    let mut defs = load_defs(&dir).expect("data/ is valid");
    if let Some(risk) = risk_of_war {
        defs.ai.statecraft.risk_of_war = risk;
    }
    let mut world = World::new(Arc::new(defs), seed);
    let (mut compared, mut occupied) = (0, 0);
    for day in 0..YEARS * 365 {
        // Every 23 days: each weekday, and each part of a month, comes up again and again.
        if day % 23 == 0 {
            let snapshot = Projector::default().snapshot(&world, TickSpeed::Pause, None);
            compared += assert_same_as_searched(&world, &snapshot, 1);
            occupied += snapshot.occupied.len();
            let countries = || world.state().countries.treasury.ids();
            for country in countries() {
                for target in countries().filter(|target| *target != country) {
                    assert_same_demands(&world, &snapshot, [country, target]);
                }
            }
        }
        world.tick_day();
    }
    assert!(compared > 30_000, "only {compared} figures");
    if risk_of_war.is_some() {
        assert!(occupied > 0, "seed {seed}: no node ever changed hands");
        assert!(world.state().forces.formations.node.len() > 3);
    }
}

#[test]
fn an_index_gives_the_same_figures_as_a_search_in_a_normal_campaign() {
    assert_shipped_map_keeps_its_figures(42, None);
}

#[test]
fn an_index_gives_the_same_figures_as_a_search_in_times_of_war() {
    assert_shipped_map_keeps_its_figures(7, Some(10.0));
}
