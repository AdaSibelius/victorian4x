//! One campaign in which the player does nothing, and what is worth knowing about it.

use std::fs::{self, File};
use std::io::Write as _;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Context as _;
use defs::{Defs, WarPhase};
use serde::Serialize;
use sim::{defs_hash, World};

use super::budget_targets::{missed, Results};
use super::budgets::{Budget, Budgets};
use super::iso;
use super::living_targets::in_bondage;
use super::livings::{Living, Livings};
use super::options::{Options, SaveOn};
use super::supplies::Supplies;

#[derive(Serialize)]
pub struct Campaign {
    pub played: String,
    pub seed: u64,
    data_hash: String,
    state_hash: String,
    end: String,
    days: u64,
    /// Of the simulation alone. Other campaigns that run at the same time make it longer.
    seconds: f64,
    slowest_day: Option<Day>,
    /// All days that took `--slow-ms` or longer.
    slow_days: Vec<Day>,
    /// All conflicts, from the first demands on.
    pub crises: Vec<Crisis>,
    /// How many of them came to war.
    wars: usize,
    budgets: Vec<Budget>,
    #[serde(skip)]
    pub results: Results,
    livings: Vec<Living>,
    /// Laws on serfdom and slavery that gave way, of all that were in force at the start.
    bondage_ended: [usize; 2],
    /// The part of what armies needed of each good that they got.
    supplies_received: std::collections::BTreeMap<String, f64>,
    /// By name of the country, of those that had any.
    bankruptcies: std::collections::BTreeMap<String, u32>,
    missed_targets: Vec<String>,
    save: Option<PathBuf>,
}

#[derive(Clone, Serialize)]
struct Day {
    /// The one that the campaign had when the day was over.
    date: String,
    ms: f64,
}

#[derive(Serialize)]
pub struct Crisis {
    demands_on: String,
    conference_on: Option<String>,
    war_on: Option<String>,
    over_on: Option<String>,
    /// Who made the first demands, and the others, both when it last changed its stage.
    sides: [Vec<String>; 2],
    #[serde(skip)]
    phase: WarPhase,
}

pub fn run(
    defs: &Arc<Defs>,
    played: &str,
    seed: u64,
    options: &Options,
) -> anyhow::Result<Campaign> {
    let end = defs.scenario.start.plus_years(options.years);
    let mut world = World::new(Arc::clone(defs), seed);
    let mut simulated = Duration::ZERO;
    let mut slowest = (Duration::ZERO, None);
    let slow = options.slow_ms.map(|ms| Duration::from_millis(ms.into()));
    let (mut slow_days, mut crises, mut save) = (Vec::new(), Vec::new(), None);
    let mut budgets = Budgets::default();
    let mut livings = Livings::new(&world, end);
    let mut supplies = Supplies::new(defs);
    let bound = in_bondage(&world);
    loop {
        let date = world.state().date;
        if let Some(on) = options.save.as_ref().filter(|on| on.date == date) {
            save = Some(write_save(&world, on, played, seed)?);
        }
        if date >= end {
            break;
        }
        let morning = Instant::now();
        world.tick_day();
        let took = morning.elapsed();
        simulated += took;
        let day = || Day {
            date: iso(world.state().date),
            ms: took.as_secs_f64() * 1e3,
        };
        if took > slowest.0 {
            slowest = (took, Some(day()));
        }
        if slow.is_some_and(|slow| took >= slow) {
            slow_days.push(day());
        }
        follow(&mut crises, &world);
        budgets.day_passed(&world, date);
        livings.day_passed(&world, date);
        supplies.day_passed(&world);
    }
    let state = world.state();
    let countries = &defs.scenario.countries;
    let bankruptcies = countries.ids().map(|country| {
        let times = state.countries.debt[country].bankruptcies;
        (countries[country].key.clone(), times)
    });
    let results = budgets.results(&defs.scenario, end);
    let mut missed_targets = missed(&results);
    let (livings, missed) = livings.finish(&world, played);
    missed_targets.extend(missed);
    Ok(Campaign {
        played: played.to_owned(),
        seed,
        data_hash: defs_hash(defs).to_string(),
        state_hash: world.state_hash().to_string(),
        end: iso(state.date),
        days: state.days_elapsed,
        seconds: simulated.as_secs_f64(),
        slowest_day: slowest.1,
        slow_days,
        wars: crises.iter().filter(|c| c.war_on.is_some()).count(),
        crises,
        budgets: budgets.rows(&defs.scenario, end),
        results,
        livings,
        bondage_ended: [bound.saturating_sub(in_bondage(&world)), bound],
        supplies_received: supplies.finish(defs),
        bankruptcies: bankruptcies.filter(|(_, times)| *times > 0).collect(),
        missed_targets,
        save,
    })
}

/// Note what became of each conflict today.
fn follow(crises: &mut Vec<Crisis>, world: &World) {
    let state = world.state();
    for (index, war) in state.diplomacy.wars.iter().enumerate() {
        let known = crises.get(index).map(|crisis| crisis.phase);
        if known == Some(war.phase) {
            continue;
        }
        let today = iso(state.date);
        if known.is_none() {
            crises.push(Crisis {
                demands_on: today.clone(),
                conference_on: None,
                war_on: None,
                over_on: None,
                sides: Default::default(),
                phase: war.phase,
            });
        }
        let crisis = &mut crises[index];
        let reached = match war.phase {
            WarPhase::Play { .. } => None,
            WarPhase::Conference { .. } => Some(&mut crisis.conference_on),
            WarPhase::Fought { .. } => Some(&mut crisis.war_on),
            WarPhase::Over => Some(&mut crisis.over_on),
        };
        if let Some(reached) = reached {
            reached.get_or_insert(today);
        }
        crisis.phase = war.phase;
        crisis.sides = [0, 1].map(|side| {
            let members = war.sides[side].members.iter();
            let key = |id: &defs::CountryId| world.defs().scenario.countries[*id].key.clone();
            members.map(key).collect()
        });
    }
}

/// Never replaces a file: whoever still works with an older save would not notice.
fn write_save(world: &World, on: &SaveOn, played: &str, seed: u64) -> anyhow::Result<PathBuf> {
    fs::create_dir_all(&on.dir).with_context(|| on.dir.display().to_string())?;
    let name = format!("{played}-seed{seed}-{}.save", iso(on.date));
    let path = on.dir.join(name);
    let file = File::create_new(&path);
    let written = file.and_then(|mut file| file.write_all(&world.save()));
    written.with_context(|| format!("cannot write {}", path.display()))?;
    Ok(path)
}
