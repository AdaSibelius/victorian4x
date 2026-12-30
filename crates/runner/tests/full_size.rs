//! What the figures cost in a world of 2,500 nodes, 6,000 links, and 50 goods (ADR-054).
//!
//! `cargo test --profile qa -p runner --test full_size -- --nocapture`

mod common;
#[path = "../../sim/tests/common/world_scale.rs"]
mod world_scale;

use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{assert_same_as_searched, assert_same_demands};
use defs::{CountryId, History, Pact, TickSpeed, WorldCommand};
use runner::Projector;
use sim::World;

/// A day at speed 1. A snapshot follows every day, and once a week the history comes on top.
const SNAPSHOT: Duration = Duration::from_secs(1);
const HISTORY: Duration = Duration::from_secs(1);
/// By then as many shipments arrive as leave.
const WEEKS: u64 = 8;
const TIMES: usize = 7;
/// Of all figures. A search takes up to some milliseconds for each.
const COMPARED_EVERY: usize = 997;

/// Every country has pacts of all kinds with the next three.
fn sign_pacts(world: &mut World) {
    let count = world.state().countries.treasury.len() as u16;
    for country in 0..count {
        for ahead in 1..=3 {
            for pact in Pact::ALL {
                let offer = WorldCommand::ProposePact {
                    country: CountryId(country),
                    partner: CountryId((country + ahead) % count),
                    pact,
                };
                assert_eq!(world.submit(offer), Ok(()));
            }
        }
    }
    world.tick_day();
    let treaties = &world.state().diplomacy.treaties;
    let answers: Vec<_> = treaties
        .ids()
        .map(|treaty| WorldCommand::AnswerPact {
            country: treaties[treaty].countries[1],
            treaty,
            accept: true,
        })
        .collect();
    for answer in answers {
        assert_eq!(world.submit(answer), Ok(()));
    }
}

fn median(mut work: impl FnMut()) -> Duration {
    let mut times: Vec<Duration> = (0..TIMES)
        .map(|_| {
            let started = Instant::now();
            work();
            started.elapsed()
        })
        .collect();
    times.sort_unstable();
    times[TIMES / 2]
}

#[test]
fn the_figures_of_a_world_of_full_size_keep_to_their_budgets_and_add_up() {
    let defs = Arc::new(world_scale::world_scale_defs());
    let size = (defs.scenario.nodes.len(), defs.scenario.links.len());
    assert_eq!(size, (world_scale::NODES, world_scale::LINKS));
    let mut world = World::new(defs, 42);
    sign_pacts(&mut world);
    let mut projector = Projector::default();
    // Ends on the last day of a week, when the history grows.
    while world.state().days_elapsed < 7 * WEEKS + 6 {
        world.tick_day();
        projector.day_passed(&world);
    }
    // Sums over a year then read all of its weeks, and each new week turns an old one into part of
    // a quarter. That the same week comes again and again makes neither any faster.
    for _ in 0..History::MOST_WEEKS {
        projector.day_passed(&world);
    }

    // Each time gets rid of the snapshot too, as whoever publishes the next one has to.
    let snapshot = median(|| drop(projector.snapshot(&world, TickSpeed::X1, None)));
    let history = median(|| projector.day_passed(&world));
    println!("a snapshot takes {snapshot:?}, a week of history {history:?}");

    let published = projector.snapshot(&world, TickSpeed::X1, None);
    assert!(published.figures.len() > 1_000_000);
    for (measure, figure) in &published.figures {
        let sum: f64 = figure.terms.iter().map(|term| term.amount).sum();
        let value = figure.value;
        assert!((sum - value).abs() < 0.01, "{measure:?}: {figure:?}");
    }
    let compared = assert_same_as_searched(&world, &published, COMPARED_EVERY);
    assert!(compared > 500, "only {compared} figures");
    assert_same_demands(&world, &published, [CountryId(0), CountryId(1)]);

    assert!(snapshot < SNAPSHOT, "a snapshot takes {snapshot:?}");
    assert!(history < HISTORY, "a week of history takes {history:?}");
}
