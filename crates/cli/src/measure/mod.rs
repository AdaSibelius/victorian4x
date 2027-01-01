//! `cli --measure`: many campaigns at once, and what became of them as JSON.

#[path = "../../../sim/tests/common/budget_targets.rs"]
mod budget_targets;
mod budgets;
mod campaign;
#[path = "../../../sim/tests/common/crisis_targets.rs"]
mod crisis_targets;
#[path = "../../../sim/tests/common/living_targets.rs"]
mod living_targets;
mod livings;
pub mod options;
mod overrides;
mod supplies;
mod together;

use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use anyhow::{anyhow, ensure};
use campaign::Campaign;
use defs::{Date, Defs};
use options::Options;
use serde::Serialize;
use together::Outcome;

#[derive(Serialize)]
struct Report<'a> {
    data: String,
    set: Vec<String>,
    years: u16,
    slow_ms: Option<u32>,
    /// Campaigns that ran at the same time.
    jobs: usize,
    /// By who was played, and for all cases. An average says little with fewer than 20 seeds.
    missed_together: BTreeMap<String, Vec<String>>,
    campaigns: &'a [Campaign],
}

/// Campaigns come in the order of the countries given, and then of their seeds.
pub fn run(options: &Options) -> anyhow::Result<String> {
    let defs = overrides::load(&options.data, &options.set)?;
    if let Some(save) = &options.save {
        let start = defs.scenario.start;
        let days = start..=start.plus_years(options.years);
        let (first, last) = (iso(*days.start()), iso(*days.end()));
        ensure!(
            days.contains(&save.date),
            "the campaigns last from {first} to {last}, so there is nothing to save on {}",
            iso(save.date)
        );
    }
    let mut work = Vec::new();
    for (played, defs) in players(defs, &options.played)? {
        work.extend(
            options
                .seeds
                .clone()
                .map(|seed| (played.clone(), seed, Arc::clone(&defs))),
        );
    }
    let cores = || thread::available_parallelism().map_or(1, usize::from);
    let jobs = options.jobs.map_or_else(cores, usize::from).min(work.len());
    let campaigns = in_parallel(jobs, &work, |(played, seed, defs)| {
        let run = || campaign::run(defs, played, *seed, options);
        // Its message is on the standard error output already, but it does not know the seed.
        catch_unwind(AssertUnwindSafe(run))
            .unwrap_or_else(|_| Err(anyhow!("it broke down")))
            .map_err(|error| error.context(format!("{played}, seed {seed}")))
    })?;
    let outcomes = campaigns.iter().map(|campaign| Outcome {
        played: &campaign.played,
        seed: campaign.seed,
        results: &campaign.results,
        crises: campaign.crises.len(),
    });
    let report = Report {
        data: options.data.display().to_string(),
        set: options
            .set
            .iter()
            .map(|change| format!("{}={}", change.path, change.value))
            .collect(),
        years: options.years,
        slow_ms: options.slow_ms,
        jobs,
        missed_together: together::missed(&outcomes.collect::<Vec<_>>()),
        campaigns: &campaigns,
    };
    Ok(serde_json::to_string_pretty(&report)?)
}

/// The definitions with each of the countries played, or with the one of the scenario.
fn players(defs: Defs, played: &[String]) -> anyhow::Result<Vec<(String, Arc<Defs>)>> {
    if played.is_empty() {
        let player = defs.scenario.player;
        let key = player.map(|id| defs.scenario.countries[id].key.clone());
        let key = key.unwrap_or_else(|| "nobody".into());
        return Ok(vec![(key, Arc::new(defs))]);
    }
    let chosen = played.iter().map(|key| {
        let mut defs = defs.clone();
        defs.scenario.choose_player(key)?;
        Ok((key.clone(), Arc::new(defs)))
    });
    chosen.collect()
}

/// The results in the order of `work`, or the first problem.
fn in_parallel<W: Sync, R: Send>(
    jobs: usize,
    work: &[W],
    run: impl Fn(&W) -> anyhow::Result<R> + Sync,
) -> anyhow::Result<Vec<R>> {
    let next = AtomicUsize::new(0);
    let results = Mutex::new(Vec::new());
    thread::scope(|scope| {
        for _ in 0..jobs {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some(item) = work.get(index) else { break };
                let result = run(item);
                if result.is_err() {
                    next.store(work.len(), Ordering::Relaxed);
                }
                let mut results = results.lock().expect("no thread panics with it");
                results.push((index, result));
            });
        }
    });
    let mut results = results.into_inner().expect("no thread panicked with it");
    results.sort_by_key(|(index, _)| *index);
    results.into_iter().map(|(_, result)| result).collect()
}

/// As in `1870-02-01`, which sorts by time.
fn iso(date: Date) -> String {
    let (year, month, day) = date.into();
    format!("{year:04}-{month:02}-{day:02}")
}
