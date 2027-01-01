//! Drives the real simulation thread. Tests wait on publish notifications, never on sleeps.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, RecvTimeoutError};
use defs::{Command, CountryId, Date, Defs, Measure, Snapshot, TickSpeed, WorldCommand};
use runner::{Runner, SimStopped};
use sim::World;

const PATIENCE: Duration = Duration::from_secs(5);

fn empty_world() -> World {
    World::new(Arc::new(Defs::empty(Date::CAMPAIGN_START)), 0)
}

fn spawn() -> (Runner, Receiver<()>) {
    let (notify, published) = crossbeam_channel::unbounded();
    let runner = Runner::spawn(empty_world(), move || {
        // The receiver is gone once a test ends; the thread is still draining then.
        let _ = notify.send(());
    })
    .expect("simulation thread starts");
    (runner, published)
}

fn send(runner: &Runner, commands: &[Command]) {
    for command in commands {
        runner
            .send(*command)
            .expect("simulation thread is listening");
    }
}

/// Read snapshots as the UI does, once per publish, until one satisfies `done`.
fn wait_for(
    runner: &Runner,
    published: &Receiver<()>,
    done: impl Fn(&Snapshot) -> bool,
) -> Arc<Snapshot> {
    let deadline = Instant::now() + PATIENCE;
    loop {
        assert!(Instant::now() < deadline, "the awaited snapshot never came");
        published
            .recv_timeout(PATIENCE)
            .expect("the simulation publishes in time");
        let snapshot = runner.snapshot();
        if done(&snapshot) {
            return snapshot;
        }
    }
}

#[test]
fn a_new_runner_shows_the_start_date_paused() {
    let (runner, _published) = spawn();
    let snapshot = runner.snapshot();
    assert_eq!(snapshot.date, Date::CAMPAIGN_START);
    assert_eq!(snapshot.speed, TickSpeed::Pause);
    assert_eq!(snapshot.days_elapsed, 0);
}

#[test]
fn every_step_command_advances_exactly_one_day_and_stays_paused() {
    let (runner, published) = spawn();
    send(&runner, &[Command::StepDay; 31]);
    let snapshot = wait_for(&runner, &published, |s| s.days_elapsed >= 31);
    assert_eq!(snapshot.days_elapsed, 31);
    assert_eq!(snapshot.date, Date::new(1836, 2, 1).expect("valid date"));
    assert_eq!(snapshot.speed, TickSpeed::Pause);
}

#[test]
fn each_speed_command_is_reported_and_keeps_days_moving() {
    for speed in [TickSpeed::X3, TickSpeed::X4, TickSpeed::X5] {
        let (runner, published) = spawn();
        send(&runner, &[Command::SetSpeed(speed)]);
        let snapshot = wait_for(&runner, &published, |s| s.days_elapsed >= 2);
        assert_eq!(snapshot.speed, speed);
    }
}

#[test]
fn no_day_passes_between_pausing_and_the_next_step() {
    let (runner, published) = spawn();
    send(&runner, &[Command::SetSpeed(TickSpeed::X5)]);
    wait_for(&runner, &published, |s| s.days_elapsed >= 3);

    send(&runner, &[Command::TogglePause]);
    let paused = wait_for(&runner, &published, |s| s.speed == TickSpeed::Pause);
    // Longer than ten days at speed 5. A tick published just before the pause may still notify.
    while published.recv_timeout(Duration::from_millis(50)).is_ok() {
        assert_eq!(runner.snapshot().days_elapsed, paused.days_elapsed);
    }

    send(&runner, &[Command::StepDay]);
    let stepped = wait_for(&runner, &published, |s| {
        s.days_elapsed != paused.days_elapsed
    });
    assert_eq!(stepped.days_elapsed, paused.days_elapsed + 1);
}

#[test]
fn queued_commands_apply_in_the_order_they_were_sent() {
    let (runner, published) = spawn();
    // The step comes last and pauses. In any other order the run is still going.
    send(
        &runner,
        &[
            Command::SetSpeed(TickSpeed::X3),
            Command::SetSpeed(TickSpeed::X5),
            Command::StepDay,
        ],
    );
    let paused = wait_for(&runner, &published, |s| s.speed == TickSpeed::Pause);
    assert!(paused.days_elapsed >= 1);
    // Resuming uses the later of the two speeds.
    send(&runner, &[Command::TogglePause]);
    let resumed = wait_for(&runner, &published, |s| s.speed != TickSpeed::Pause);
    assert_eq!(resumed.speed, TickSpeed::X5);
}

#[test]
fn run_to_interrupt_pauses_on_the_next_new_year() {
    let (runner, published) = spawn();
    send(&runner, &[Command::SetSpeed(TickSpeed::RunToInterrupt)]);
    let stopped = wait_for(&runner, &published, |s| s.speed == TickSpeed::Pause);
    assert_eq!(stopped.date, Date::new(1837, 1, 1).expect("valid date"));
    // 1836 is a leap year.
    assert_eq!(stopped.days_elapsed, 366);
    assert_eq!(stopped.log.len(), 1);
}

#[test]
fn a_fast_run_publishes_once_until_the_ui_reads_again() {
    let (runner, published) = spawn();
    // 366 days pass while nothing reads: one snapshot when the run starts, one when it pauses.
    send(&runner, &[Command::SetSpeed(TickSpeed::RunToInterrupt)]);
    for _ in 0..2 {
        published
            .recv_timeout(PATIENCE)
            .expect("the start and end of the run are published");
    }
    assert_eq!(runner.snapshot().days_elapsed, 366);
    assert!(published.is_empty());
}

#[test]
fn shutdown_ends_the_thread_even_mid_run() {
    let (runner, published) = spawn();
    send(&runner, &[Command::SetSpeed(TickSpeed::X5)]);
    wait_for(&runner, &published, |s| s.days_elapsed >= 1);
    assert_eq!(runner.shutdown(), Ok(()));
    // The thread owned the only notifier, so a closed channel proves the thread is gone.
    let _already_sent = published.try_iter().count();
    assert_eq!(
        published.recv_timeout(PATIENCE),
        Err(RecvTimeoutError::Disconnected)
    );
}

#[test]
fn dropping_the_runner_ends_a_paused_thread() {
    let (runner, published) = spawn();
    drop(runner);
    assert_eq!(
        published.recv_timeout(PATIENCE),
        Err(RecvTimeoutError::Disconnected)
    );
}

#[test]
fn a_world_command_waits_for_the_next_day_and_a_refusal_says_why() {
    let defs =
        defs::load_defs(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/north_atlantic"));
    let world = World::new(Arc::new(defs.expect("data/ is valid")), 42);
    let (notify, published) = crossbeam_channel::unbounded();
    let runner = Runner::spawn(world, move || {
        let _ = notify.send(());
    })
    .expect("simulation thread starts");
    let country = CountryId(0);
    let tax = |permille| WorldCommand::SetIncomeTax { country, permille };
    send(&runner, &[Command::World(tax(200))]);
    let ordered = wait_for(&runner, &published, |s| !s.waiting.is_empty());
    assert_eq!(
        (&*ordered.waiting, ordered.days_elapsed),
        (&[tax(200)][..], 0)
    );
    assert_eq!(ordered.refusal, None);
    let rate = Measure::Rate(country, defs::Rate::IncomeTax);
    assert_ne!(ordered.figures.value(rate).unwrap(), 0.2);

    send(&runner, &[Command::World(tax(1001))]);
    let refused = wait_for(&runner, &published, |s| s.refusal.is_some());
    let reason = refused.refusal.as_deref();
    assert_eq!(reason, Some("a tax cannot take more than all of an income"));
    assert_eq!(refused.waiting, [tax(200)]);

    send(&runner, &[Command::StepDay]);
    let applied = wait_for(&runner, &published, |s| s.days_elapsed == 1);
    assert_eq!(applied.figures.value(rate).unwrap(), 0.2);
    assert!(applied.waiting.is_empty());
    // The next accepted command clears the refusal.
    send(&runner, &[Command::World(tax(150))]);
    wait_for(&runner, &published, |s| s.refusal.is_none());
}

#[test]
fn a_crash_wakes_the_ui_and_leaves_the_last_snapshot_readable() {
    let (notify, woken) = crossbeam_channel::unbounded();
    let crash = AtomicBool::new(true);
    let runner = Runner::spawn(empty_world(), move || {
        if crash.swap(false, Ordering::Relaxed) {
            panic!("deliberate test panic");
        }
        let _ = notify.send(());
    })
    .expect("simulation thread starts");
    assert!(!runner.has_crashed());
    send(&runner, &[Command::StepDay]);
    // Nothing but the crash wakes this.
    woken
        .recv_timeout(PATIENCE)
        .expect("the crash wakes the UI");
    assert!(runner.has_crashed());
    assert_eq!(runner.snapshot().days_elapsed, 1);
}

#[test]
fn a_crashed_simulation_is_reported_instead_of_hidden() {
    let runner = Runner::spawn(empty_world(), || panic!("deliberate test panic"))
        .expect("simulation thread starts");
    send(&runner, &[Command::StepDay]);
    assert_eq!(runner.shutdown(), Err(SimStopped));
}

#[test]
fn a_save_holds_every_command_sent_before_it_and_the_run_goes_on() {
    let (runner, published) = spawn();
    send(&runner, &[Command::StepDay; 3]);
    let saved = runner.save().expect("the thread is listening");
    send(&runner, &[Command::StepDay; 2]);

    let bytes = saved.recv_timeout(PATIENCE).expect("the save arrives");
    let loaded = World::load(&bytes).expect("it is a save");
    let mut expected = empty_world();
    for _ in 0..3 {
        expected.tick_day();
    }
    assert_eq!(loaded.state_hash(), expected.state_hash());
    let after = wait_for(&runner, &published, |s| s.days_elapsed >= 5);
    assert_eq!(after.days_elapsed, 5);
}
