//! What one day of each cadence costs, and a whole year, in the shipped scenario, and what a quiet
//! day and a day of trade cost in a world of 2,500 nodes and 6,000 links.
//!
//! `cargo bench -p sim --bench tick`

#[path = "../tests/common/world_scale.rs"]
mod world_scale;

use std::hint::black_box;
use std::path::Path;
use std::sync::Arc;

use criterion::{criterion_group, criterion_main, BatchSize, BenchmarkId, Criterion};
use sim::World;

const SEED: u64 = 42;
/// By then rivals have forces and colonies, and the first wars are fought.
const WARM_UP_YEARS: u16 = 5;

/// Which stages the next day runs besides the daily ones.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Due {
    weekly: bool,
    monthly: bool,
    yearly: bool,
}

const DAILY: Due = Due {
    weekly: false,
    monthly: false,
    yearly: false,
};

const CADENCES: [(&str, Due); 4] = [
    ("daily", DAILY),
    (
        "weekly",
        Due {
            weekly: true,
            ..DAILY
        },
    ),
    (
        "monthly",
        Due {
            monthly: true,
            ..DAILY
        },
    ),
    // New Year is also the first of a month.
    (
        "yearly",
        Due {
            monthly: true,
            yearly: true,
            ..DAILY
        },
    ),
];

fn next_day(world: &World) -> Due {
    let state = world.state();
    let date = state.date.next_day();
    Due {
        weekly: (state.days_elapsed + 1).is_multiple_of(7),
        monthly: date.is_first_of_month(),
        yearly: date.is_new_year(),
    }
}

fn warm_world() -> World {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/north_atlantic");
    let defs = defs::load_defs(&data).expect("data/ is valid");
    let end = defs.scenario.start.plus_years(WARM_UP_YEARS);
    let mut world = World::new(Arc::new(defs), SEED);
    while world.state().date < end {
        world.tick_day();
    }
    world
}

/// Copying the world is not timed.
fn ticks(criterion: &mut Criterion) {
    let warm = warm_world();
    let mut group = criterion.benchmark_group("tick");
    for (name, due) in CADENCES {
        let mut eve = warm.clone();
        while next_day(&eve) != due {
            eve.tick_day();
        }
        group.bench_with_input(BenchmarkId::from_parameter(name), &eve, |bencher, eve| {
            bencher.iter_batched_ref(
                || eve.clone(),
                |world| black_box(world.tick_day()),
                BatchSize::SmallInput,
            );
        });
    }
    group.finish();
}

fn year(criterion: &mut Criterion) {
    let warm = warm_world();
    let end = warm.state().date.plus_years(1);
    let mut group = criterion.benchmark_group("run");
    group.sample_size(20);
    group.bench_function("year", |bencher| {
        bencher.iter_batched_ref(
            || warm.clone(),
            |world| {
                while world.state().date < end {
                    black_box(world.tick_day());
                }
            },
            BatchSize::LargeInput,
        );
    });
    group.finish();
}

/// By then as many shipments arrive as leave.
const WARM_UP_WEEKS: u64 = 5;

fn full_size(criterion: &mut Criterion) {
    let mut world = World::new(Arc::new(world_scale::world_scale_defs()), SEED);
    while world.state().days_elapsed < 7 * WARM_UP_WEEKS {
        world.tick_day();
    }
    let mut group = criterion.benchmark_group("full_size");
    group.sample_size(10);
    for (name, due) in &CADENCES[..2] {
        while next_day(&world) != *due {
            world.tick_day();
        }
        group.bench_function(BenchmarkId::from_parameter(name), |bencher| {
            bencher.iter_batched_ref(
                || world.clone(),
                |world| black_box(world.tick_day()),
                BatchSize::LargeInput,
            );
        });
    }
    group.finish();
}

criterion_group!(benches, ticks, year, full_size);
criterion_main!(benches);
