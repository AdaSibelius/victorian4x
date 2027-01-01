//! What the figures cost in a world of 2,500 nodes, 6,000 links, and 50 goods (ADR-054).
//! Figure-sum and search-equivalence checks run in `full-size`; timing budgets run in
//! `perf-runner`.
//!
//! `cargo test --profile qa -p runner --test full_size -- --nocapture`
//! `cargo test --profile qa -p runner --test full_size -- --ignored --nocapture`

mod common;
#[path = "../../sim/tests/common/world_scale.rs"]
mod world_scale;

use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{assert_same_as_searched, assert_same_demands};
use defs::{CountryId, History, Pact, TickSpeed, TreatyTerms, WorldCommand};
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

const FOR_ANYONE: [Pact; 4] = [Pact::Trade, Pact::Transit, Pact::Defense, Pact::Alliance];

/// Every country has pacts for anyone with the next three, and leads those of them that it can.
fn sign_pacts(world: &mut World) {
    // Nobody is a great power before the first wages.
    for _ in 0..7 {
        world.tick_day();
    }
    let count = world.state().countries.treasury.len() as u16;
    for ahead in 1..=3 {
        let pairs = (0..count).map(|country| {
            let partner = CountryId((country + ahead) % count);
            (CountryId(country), partner)
        });
        for (country, partner) in pairs {
            for pact in Pact::ALL {
                let offer = WorldCommand::ProposePact {
                    country,
                    partner,
                    pact,
                };
                let offered = world.submit(offer).is_ok();
                assert!(offered || !FOR_ANYONE.contains(&pact), "{offer:?}");
            }
        }
        world.tick_day();
        let treaties = &world.state().diplomacy.treaties;
        let open = treaties.ids().filter(|id| !treaties[*id].is_in_force());
        let answers = open.map(|treaty| (treaty, treaties[treaty].countries[1]));
        for (treaty, country) in answers.collect::<Vec<_>>() {
            // Someone else may lead that country by now.
            let _ = world.submit(WorldCommand::AnswerPact {
                country,
                treaty,
                accept: true,
            });
        }
        world.tick_day();
    }
    let in_force = |pact| {
        let treaties = world.state().diplomacy.treaties.iter();
        let of_kind = treaties.filter(|it| it.is_in_force() && it.terms == TreatyTerms::Pact(pact));
        of_kind.count()
    };
    for pact in FOR_ANYONE {
        assert_eq!(in_force(pact), 3 * usize::from(count), "{pact:?}");
    }
    assert!(in_force(Pact::Protection) > 0 && in_force(Pact::CustomsUnion) > 0);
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

fn full_size_world() -> (World, Projector) {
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
    (world, projector)
}

#[test]
fn the_figures_of_a_world_of_full_size_add_up_and_match_a_search() {
    let (world, projector) = full_size_world();
    let published = projector.snapshot(&world, TickSpeed::X1, None);
    assert!(published.figures.count() > 1_000_000);
    for (measure, figure) in published.figures.iter() {
        let sum: f64 = figure.terms.iter().map(|term| term.amount).sum();
        let value = figure.value;
        assert!((sum - value).abs() < 0.01, "{measure:?}: {figure:?}");
    }
    let compared = assert_same_as_searched(&world, &published, COMPARED_EVERY);
    assert!(compared > 500, "only {compared} figures");
    assert_same_demands(&world, &published, [CountryId(0), CountryId(1)]);
}

#[test]
#[ignore = "perf: the stage `perf-runner` of the perf tier runs it"]
fn a_snapshot_and_history_of_full_size_keep_to_their_budgets() {
    let (world, mut projector) = full_size_world();
    // Sums over a year then read all of its weeks, and each new week turns an old one into part of
    // a quarter. That the same week comes again and again makes neither any faster.
    for _ in 0..History::MOST_WEEKS {
        projector.day_passed(&world);
    }

    // A snapshot of this day would take next to nothing, since it shares the figures of the
    // history. On the next day, each snapshot has to work out all of its own.
    let mut next_day = world.clone();
    next_day.tick_day();
    let [one, other] = [(); 2].map(|()| projector.snapshot(&next_day, TickSpeed::X1, None));
    assert!(!Arc::ptr_eq(&one.figures, &other.figures));
    drop((one, other));
    // Each time gets rid of the snapshot too, as whoever publishes the next one has to.
    let snapshot = median(|| drop(projector.snapshot(&next_day, TickSpeed::X1, None)));
    let history = median(|| projector.day_passed(&world));
    println!("a snapshot takes {snapshot:?}, a week of history {history:?}");

    assert!(snapshot < SNAPSHOT, "a snapshot takes {snapshot:?}");
    assert!(history < HISTORY, "a week of history takes {history:?}");
}
