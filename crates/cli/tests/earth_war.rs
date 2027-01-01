//! A war of many countries on the Earth map: its days stay short, and it ends the same after a save.
//! Before `#19` looked up ways once a month, a day of such a war, against the Ottomans, took 109 s.
//!
//! `cargo test --profile qa -p cli --test earth_war -- --nocapture`

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use defs::{Date, WarPhase};
use sim::World;

/// Three times what the slowest day takes in the container, and half of the 22 s that `#19` found.
const LONGEST_DAY: Duration = Duration::from_secs(12);
/// From here on, the ways of armies are what takes the time.
const MANY: usize = 5;

/// Rivals settle among themselves, but a player who never answers gets a war. These want one, join
/// those of others, and take every chance to make demands (ADR-088).
fn bold_rivals() -> World {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let mut defs = defs::load_defs(&data).expect("the Earth map is valid");
    let chosen = defs.scenario.choose_player("persia");
    chosen.expect("it is on the map");
    defs.ai.statecraft.risk_of_war = 0.0;
    defs.ai.crises.staying_out = 0.0;
    defs.ai.statecraft.proposal_months = 1;
    World::new(Arc::new(defs), 42)
}

/// Countries in the largest war that is fought.
fn at_war(world: &World) -> usize {
    let wars = world.state().diplomacy.wars.iter();
    let fought = wars.filter(|war| matches!(war.phase, WarPhase::Fought { .. }));
    let members = fought.map(|war| war.sides.iter().map(|side| side.members.len()).sum());
    members.max().unwrap_or(0)
}

/// Run until `reached`, or to the first day that takes too long. Returns the longest.
fn run_until(world: &mut World, reached: impl Fn(&World) -> bool) -> Duration {
    let last = Date::new(1837, 1, 1).expect("New Year");
    let mut longest = Duration::ZERO;
    while !reached(world) {
        assert!(world.state().date < last, "the test needs a large war");
        let morning = Instant::now();
        world.tick_day();
        let took = morning.elapsed();
        let date = world.state().date;
        assert!(took < LONGEST_DAY, "the day until {date} took {took:?}");
        longest = longest.max(took);
    }
    longest
}

#[test]
fn a_large_war_on_earth_has_no_long_day_and_ends_the_same_after_a_save() {
    let mut world = bold_rivals();
    let before = run_until(&mut world, |world| at_war(world) >= MANY);
    let eve = world.state().date;
    let mut resumed = World::load(&world.save()).expect("a fresh save loads");

    // Rivals move their armies on the first day of a month: three times until then.
    let end = Date::new(1836, 9, 2).expect("it exists");
    assert!(eve < Date::new(1836, 7, 1).expect("it exists"), "{eve}");
    let after = [&mut world, &mut resumed].map(|world| {
        let longest = run_until(world, |world| world.state().date >= end);
        assert!(at_war(world) >= MANY, "peace came too early");
        assert!(!world.state().diplomacy.fronts.is_empty());
        longest
    });
    assert_eq!(resumed.state_hash(), world.state_hash());
    println!("the longest day took {before:?} before {eve}, then {after:?}");
}
