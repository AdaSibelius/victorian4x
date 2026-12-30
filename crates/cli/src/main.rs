//! Headless batch simulation, deterministic hashing, replay, and measuring CLI.

mod args;
mod measure;

use std::fs;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Context as _;
use args::{Args, Mode};
use defs::Defs;
use sim::{defs_hash, CommandLog, World};

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1).peekable();
    let done = if args.next_if(|arg| arg == "--measure").is_some() {
        measure::options::parse(args)
            .map(|options| measure::run(&options).map(|json| println!("{json}")))
    } else {
        args::parse(args).map(|args| execute(&args))
    };
    let done = match done {
        Ok(done) => done,
        Err(error) => {
            eprintln!("error: {error}\n\n{}", args::USAGE);
            return ExitCode::from(2);
        }
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn execute(args: &Args) -> anyhow::Result<()> {
    let mut defs = defs::load_defs(&args.data)?;
    if let Some(player) = &args.player {
        defs.scenario.choose_player(player)?;
    }
    let defs = Arc::new(defs);
    let started = Instant::now();
    let world = match &args.mode {
        Mode::Run { years, seed, .. } => run(defs, *years, *seed),
        Mode::Replay(path) => replay(defs, path)?,
    };
    let elapsed = started.elapsed();
    if let Mode::Run {
        record: Some(path), ..
    } = &args.mode
    {
        fs::write(path, world.command_log().to_bytes())
            .with_context(|| format!("cannot write {}", path.display()))?;
    }
    report(&world, elapsed);
    Ok(())
}

fn run(defs: Arc<Defs>, years: u16, seed: u64) -> World {
    let end = defs.scenario.start.plus_years(years);
    let mut world = World::new(defs, seed);
    while world.state().date < end {
        world.tick_day();
    }
    world
}

fn replay(defs: Arc<Defs>, path: &Path) -> anyhow::Result<World> {
    let at = || path.display().to_string();
    let bytes = fs::read(path).with_context(at)?;
    let log = CommandLog::from_bytes(&bytes).with_context(at)?;
    log.replay(defs).with_context(at)
}

fn report(world: &World, elapsed: Duration) {
    let state = world.state();
    let days_per_second = state.days_elapsed as f64 / elapsed.as_secs_f64();
    println!("state hash: {}", world.state_hash());
    println!("data hash:  {}", defs_hash(world.defs()));
    println!("seed:       {}", state.seed);
    println!("end date:   {}", state.date);
    println!("days:       {}", state.days_elapsed);
    println!("commands:   {}", state.commands.len());
    println!(
        "world:      {} countries, {} nodes, {} links, {} buildings, {} pops",
        state.countries.treasury.len(),
        state.nodes.owner.len(),
        state.links.level.len(),
        state.buildings.node.len(),
        state.pops.node.len(),
    );
    println!(
        "simulated:  {:.3} s ({days_per_second:.0} days/s)",
        elapsed.as_secs_f64()
    );
}
