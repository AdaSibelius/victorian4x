//! What pauses the game at a numbered speed, in the shipped scenario on the real thread.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crossbeam_channel::Receiver;
use defs::{Command, Interrupt, Snapshot, TickSpeed};
use runner::Runner;
use sim::World;

const PATIENCE: Duration = Duration::from_secs(5);

/// The day before the player is first told of an event that `wanted` picks, with nothing to tell on the
/// day after it, among rivals who mind the risk of a war this much.
fn eve_of(risk_of_war: f64, wanted: fn(&Interrupt) -> bool) -> World {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/north_atlantic");
    let mut defs = defs::load_defs(&data).expect("the shipped data is valid");
    defs.ai.statecraft.risk_of_war = risk_of_war;
    let mut world = World::new(Arc::new(defs), 42);
    for _ in 0..3 * 365 {
        let eve = world.clone();
        let told = world.tick_day().is_some_and(|event| wanted(&event));
        if told && world.clone().tick_day().is_none() {
            return eve;
        }
    }
    panic!("not in three years: {:?}", world.state().log);
}

/// Run `world` at speed 5, and read snapshots until one satisfies `done`.
fn run(world: World, done: impl Fn(&Snapshot) -> bool) -> (Runner, Receiver<()>, Arc<Snapshot>) {
    let (notify, published) = crossbeam_channel::unbounded();
    let runner = Runner::spawn(world, move || {
        // The receiver is gone once a test ends.
        let _ = notify.send(());
    });
    let runner = runner.expect("the thread starts");
    send(&runner, Command::SetSpeed(TickSpeed::X5));
    let snapshot = wait_for(&runner, &published, done);
    (runner, published, snapshot)
}

fn send(runner: &Runner, command: Command) {
    runner.send(command).expect("the thread is listening");
}

fn wait_for(
    runner: &Runner,
    published: &Receiver<()>,
    done: impl Fn(&Snapshot) -> bool,
) -> Arc<Snapshot> {
    let deadline = Instant::now() + PATIENCE;
    loop {
        published
            .recv_deadline(deadline)
            .expect("the awaited snapshot comes in time");
        assert!(Instant::now() < deadline, "the awaited snapshot never came");
        let snapshot = runner.snapshot();
        if done(&snapshot) {
            return snapshot;
        }
    }
}

#[test]
fn demands_war_and_lost_land_pause_the_game_at_full_speed() {
    let urgent: [fn(&Interrupt) -> bool; 3] = [
        |event| matches!(event, Interrupt::DemandsMade(_)),
        |event| matches!(event, Interrupt::WarDeclared(_)),
        |event| matches!(event, Interrupt::NodeTaken { .. }),
    ];
    for wanted in urgent {
        let world = eve_of(10.0, wanted);
        let eve = world.state().days_elapsed;
        let paused = |s: &Snapshot| s.speed == TickSpeed::Pause && s.days_elapsed > eve;
        let (runner, published, stopped) = run(world, paused);
        assert_eq!(stopped.days_elapsed, eve + 1);
        assert!(stopped.log.iter().any(|entry| wanted(&entry.interrupt)));
        // The player goes on at the same speed.
        send(&runner, Command::TogglePause);
        let resumed = wait_for(&runner, &published, |s| s.days_elapsed > eve + 1);
        assert_eq!(resumed.speed, TickSpeed::X5);
    }
}

#[test]
fn an_offered_pact_does_not_pause_a_numbered_speed() {
    let world = eve_of(60.0, |event| matches!(event, Interrupt::PactProposed(_)));
    let eve = world.state().days_elapsed;
    let (_runner, _published, later) = run(world, |s| s.days_elapsed > eve + 3);
    assert_eq!(later.speed, TickSpeed::X5);
}
