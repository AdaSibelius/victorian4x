//! `cli --measure` against the same campaigns run by hand.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use common::{cli, state_hash, temp_file};
use defs::{Defs, WarPhase};
use serde_json::Value;
use sim::World;

const FIXTURE: &str = "../defs/tests/fixtures/valid";
const SMALL_MAP: &str = "../../data/north_atlantic";

fn measure(data: &str, line: &str) -> Value {
    let output = run(data, line);
    assert!(output.status.success(), "{output:?}");
    serde_json::from_slice(&output.stdout).expect("it prints JSON")
}

/// The common helper gives `--data` first, but here `--measure` is.
fn run(data: &str, line: &str) -> std::process::Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_cli"))
        .arg("--measure")
        .arg("--data")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join(data))
        .args(line.split_whitespace())
        .output()
        .expect("the cli starts")
}

fn refused(data: &str, line: &str) -> String {
    let output = run(data, line);
    assert!(!output.status.success(), "{line}: {output:?}");
    assert!(output.stdout.is_empty(), "{line}: no half a report");
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn campaigns(report: &Value) -> &Vec<Value> {
    report["campaigns"].as_array().expect("a list")
}

fn empty_dir(name: &str) -> PathBuf {
    let dir = temp_file(name);
    if dir.exists() {
        fs::remove_dir_all(&dir).expect("it is a directory of this test");
    }
    dir
}

#[test]
fn campaigns_run_side_by_side_end_like_single_runs_and_come_in_order() {
    let report = measure(
        FIXTURE,
        "--years 2 --seeds 3-5 --play britain --play france --jobs 3",
    );
    let campaigns = campaigns(&report);
    let mut expected = Vec::new();
    for country in ["britain", "france"] {
        for seed in ["3", "4", "5"] {
            let single = ["--years", "2", "--seed", seed, "--play", country];
            expected.push((country, seed, state_hash(&cli(FIXTURE, &single))));
        }
    }
    let measured = campaigns.iter().map(|campaign| {
        // 1836 is a leap year.
        assert_eq!(campaign["days"], 366 + 365);
        assert_eq!(campaign["end"], "1838-01-01");
        (
            &campaign["played"],
            &campaign["seed"],
            &campaign["state_hash"],
        )
    });
    assert_eq!(campaigns.len(), expected.len());
    for ((country, seed, hash), measured) in expected.iter().zip(measured) {
        assert_eq!(measured.0, country);
        assert_eq!(measured.1.to_string(), *seed);
        assert_eq!(measured.2, hash);
    }
}

#[test]
fn a_rule_can_be_changed_and_is_checked_like_the_files() {
    let hashes = |line: &str| {
        let report = measure(SMALL_MAP, &format!("--years 1 --seeds 1 {line}"));
        let campaign = &campaigns(&report)[0];
        [
            campaign["data_hash"].clone(),
            campaign["state_hash"].clone(),
        ]
    };
    let shipped = hashes("");
    let text = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("{SMALL_MAP}/ai.ron")),
    )
    .expect("the small map has its own rules");
    assert!(
        text.contains("risk_of_war: 60.0"),
        "the test needs its value"
    );
    // Going through another file changes nothing but what was asked for.
    assert_eq!(hashes("--set ai.statecraft.risk_of_war=60"), shipped);
    let idle = hashes("--set ai.enabled=false --set budget.reserve.weeks=9");
    assert_ne!(idle[0], shipped[0]);
    assert_ne!(
        idle[1], shipped[1],
        "the campaign follows the changed rules"
    );

    for (set, words) in [
        ("ai.statecraft.risk=1", "risk_of_war"),
        ("ai.statecraft.risk_of_war=-1", "`risk_of_war` is -1"),
        ("ai.enabled=1", "it is true"),
        ("goods.grain=1", "--data"),
    ] {
        let error = refused(SMALL_MAP, &format!("--years 1 --seeds 1 --set {set}"));
        assert!(error.contains(words), "{set}: {error}");
    }
}

#[test]
fn a_save_continues_to_the_same_end_and_is_never_replaced() {
    let dir = empty_dir("measured_saves");
    let line = format!(
        "--years 1 --seeds 8 --play france --save-on 1836-05-01 --save-dir {}",
        dir.display()
    );
    let report = measure(FIXTURE, &line);
    let campaign = &campaigns(&report)[0];
    let path = campaign["save"].as_str().expect("it names the save");
    let bytes = fs::read(path).expect("the save is there");
    let mut world = World::load(&bytes).expect("it loads");
    assert_eq!(world.state().date.to_string(), "1 May 1836");
    while world.state().date.to_string() != "1 Jan 1837" {
        world.tick_day();
    }
    assert_eq!(campaign["state_hash"], world.state_hash().to_string());

    let error = refused(FIXTURE, &line.replace("--years 1", "--years 2"));
    assert!(error.contains("france-seed8-1836-05-01.save"), "{error}");
    assert_eq!(fs::read(path).expect("it is still there"), bytes);

    let late = line.replace("1836-05-01", "1840-01-01");
    assert!(refused(FIXTURE, &late).contains("from 1836-01-01 to 1837-01-01"));
}

#[test]
fn slow_days_are_those_from_the_limit_on() {
    let days = |limit: &str| {
        let report = measure(FIXTURE, &format!("--years 1 --seeds 1 --slow-ms {limit}"));
        let days = campaigns(&report)[0]["slow_days"].as_array().map(Vec::len);
        days.expect("a list")
    };
    assert_eq!(days("0"), 366);
    assert_eq!(days("3600000"), 0);
}

/// Rivals who risk anything soon make demands of an idle Britain, which never answers.
#[test]
fn crises_and_wars_are_those_of_the_campaign() {
    let report = measure(
        SMALL_MAP,
        "--years 5 --seeds 2 --play britain --set ai.statecraft.risk_of_war=5",
    );
    let campaign = &campaigns(&report)[0];
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join(SMALL_MAP);
    let mut defs: Defs = defs::load_defs(&data).expect("the small map is valid");
    defs.ai.statecraft.risk_of_war = 5.0;
    let mut world = World::new(Arc::new(defs), 2);
    let mut fought = Vec::new();
    while world.state().date.to_string() != "1 Jan 1841" {
        world.tick_day();
        for (index, war) in world.state().diplomacy.wars.iter().enumerate() {
            if matches!(war.phase, WarPhase::Fought { .. }) && !fought.contains(&index) {
                fought.push(index);
            }
        }
    }
    assert_eq!(campaign["state_hash"], world.state_hash().to_string());
    let crises = campaign["crises"].as_array().expect("a list");
    assert_eq!(crises.len(), world.state().diplomacy.wars.len());
    assert!(!fought.is_empty(), "the test needs a war");
    assert_eq!(campaign["wars"], fought.len());
    let first = &crises[fought[0]];
    let stages = ["demands_on", "conference_on", "war_on", "over_on"];
    let dates = stages.map(|stage| first[stage].as_str());
    let reached: Vec<_> = dates.into_iter().flatten().collect();
    assert!(reached.is_sorted(), "{first}");
    assert_eq!(first["sides"][1][0], "britain");
    // Whether a target is missed takes whole periods to tell.
    assert_eq!(campaign["missed_targets"], Value::Array(Vec::new()));
}

/// Short campaigns tell it year by year.
#[test]
fn livings_are_averages_over_the_weeks_of_each_year() {
    let report = measure(SMALL_MAP, "--years 2 --seeds 4 --play nobody");
    let campaign = &campaigns(&report)[0];
    let livings = campaign["livings"].as_array().expect("a list");
    let of_prussia = livings.iter().filter(|row| row["country"] == "prussia");
    let of_prussia: Vec<_> = of_prussia.collect();

    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join(SMALL_MAP);
    let mut defs: Defs = defs::load_defs(&data).expect("the small map is valid");
    defs.scenario.player = None;
    let mut countries = defs.scenario.countries.ids();
    let found = countries.find(|id| defs.scenario.countries[*id].key == "prussia");
    let prussia = found.expect("the small map has it");
    let share = defs.economy.labor.workforce_share;
    let mut world = World::new(Arc::new(defs), 4);
    // Weeks, people, and workers on plots, by year.
    let mut years = [[0.0; 3]; 2];
    for (year, days) in [366, 365].into_iter().enumerate() {
        for _ in 0..days {
            world.tick_day();
            let state = world.state();
            if state.days_elapsed % 7 != 6 {
                continue;
            }
            years[year][0] += 1.0;
            let pops = &state.pops;
            let ours = |pop: &defs::PopId| state.nodes.owner[pops.node[*pop]] == Some(prussia);
            for pop in pops.node.ids().filter(ours) {
                years[year][1] += pops.size[pop];
                years[year][2] += pops.livings[pop].land;
            }
        }
    }
    assert_eq!(campaign["state_hash"], world.state_hash().to_string());
    assert_eq!(of_prussia.len(), years.len());
    for (row, [weeks, people, on_plots]) in of_prussia.into_iter().zip(years) {
        let figure = |name: &str| row[name].as_f64().expect("a number");
        assert!((figure("people") / (people / weeks) - 1.0).abs() < 1e-9);
        // Farms hire people on top of those on plots.
        let (land, industry) = (figure("on_land"), figure("in_industry"));
        assert!(land > on_plots / (people * share), "{row}");
        assert!(industry > 0.0 && land + industry + figure("without_living") < 1.0);
    }
}

#[test]
fn what_armies_got_and_the_laws_on_bondage_that_ended_are_those_of_the_campaign() {
    let dir = empty_dir("measured_bondage");
    fs::create_dir_all(&dir).expect("a directory of this test");
    let small_map = Path::new(env!("CARGO_MANIFEST_DIR")).join(SMALL_MAP);
    for file in fs::read_dir(small_map).expect("the small map is there") {
        let file = file.expect("a file");
        let text = fs::read_to_string(file.path()).expect("RON");
        // Prussia starts with serfdom, which a few of the seeds end.
        let text = text.replace(
            "\"central_statistics\"],\n            laws: [\"tenancy\"]",
            "\"central_statistics\"],\n            laws: [\"serfdom\"]",
        );
        fs::write(dir.join(file.file_name()), text).expect("it can write there");
    }
    let report = measure(
        dir.to_str().expect("a plain path"),
        "--years 2 --seeds 0-9 --play nobody",
    );
    let mut defs = defs::load_defs(&dir).expect("serfdom is a law");
    defs.scenario.player = None;
    let defs = Arc::new(defs);
    let mut countries = defs.scenario.countries.ids();
    let found = countries.find(|id| defs.scenario.countries[*id].key == "prussia");
    let prussia = found.expect("the small map has it");
    let mut goods = defs.goods.ids();
    let arms = goods.find(|id| defs.goods[*id].key == "arms_munitions");
    let arms = arms.expect("the small map has them");

    let mut all_ended = 0;
    for (seed, campaign) in (0..).zip(campaigns(&report)) {
        let mut world = World::new(Arc::clone(&defs), seed);
        let (mut needed, mut used) = (0.0, 0.0);
        while world.state().date.to_string() != "1 Jan 1838" {
            world.tick_day();
            for day in world.state().forces.formations.last_day.iter().flatten() {
                needed += day.needed[arms];
                used += day.used[arms];
            }
        }
        let mut laws = world.state().countries.laws[prussia].each().into_iter();
        let ended = usize::from(!laws.any(|law| defs.governance.laws[law].key == "serfdom"));
        assert_eq!(campaign["bondage_ended"], serde_json::json!([ended, 1]));
        all_ended += ended;
        let received = &campaign["supplies_received"]["arms_munitions"];
        let received = received.as_f64().expect("armies need arms");
        assert!(needed > 0.0 && (received - used / needed).abs() < 1e-9);
    }
    assert!((1..10).contains(&all_ended), "{all_ended} of 10");
}
