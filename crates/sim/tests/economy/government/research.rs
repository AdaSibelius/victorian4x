//! Research points: who earns them, where they go, and what they unlock.

use defs::{Cause, MethodId, TechBranch, WorldCommand};
use sim::CommandRejection;

use super::*;
use crate::common::run;
use crate::setup::*;

fn study(country: CountryId, tech: TechId) -> WorldCommand {
    WorldCommand::SetResearch { country, tech }
}

fn shares(country: CountryId, [industry, society, military]: [u16; 3]) -> WorldCommand {
    WorldCommand::SetResearchShares {
        country,
        industry,
        society,
        military,
    }
}

#[test]
fn schools_and_clerks_earn_points_for_each_branch() {
    let mut world = world(|_| ());
    // 40,000 clerks at 0.1 per 1,000. The mine has not worked yet.
    assert_close(world.explain_research_points(BRITAIN, None), 4.0);
    weeks(&mut world, 1);
    // Four levels at 1.5, fully staffed, and 25% more for their size.
    let mut terms = Vec::new();
    let points = world.explain_research_points(BRITAIN, Some(&mut terms));
    assert_close(points, 11.5);
    assert_eq!(terms[0].cause, Cause::Building(WIGAN_MINE));
    assert_close(terms[0].amount, 7.5);
    assert_close(world.explain_research_points(FRANCE, None), 1.5);
    // Half of it goes to industry, and a quarter to each other branch.
    let spare = &world.state().countries.research[BRITAIN].spare;
    for (spare, expected) in spare.iter().zip([5.75, 2.875, 2.875]) {
        assert_close(*spare, expected);
    }
    order(&mut world, shares(BRITAIN, [0, 200, 800]));
    weeks(&mut world, 1);
    let military = world.explain_branch_points(BRITAIN, TechBranch::Military, None);
    let points = world.explain_research_points(BRITAIN, None);
    assert_close(military, 0.8 * points);
    let spare = &world.state().countries.research[BRITAIN].spare;
    assert_close(spare[TechBranch::Industry as usize], 5.75);
}

#[test]
fn a_tech_is_known_once_its_cost_is_paid_and_the_rest_waits_for_the_next() {
    let mut world = world(|defs| {
        // Exactly 4 points a week, all from the clerks of London.
        defs.governance.research.schools.clear();
        freeze_population(defs);
        defs.techs[HOT_BLAST].cost = 30.0;
        defs.techs[DRILL].cost = 9.0;
    });
    order(&mut world, shares(BRITAIN, [750, 0, 250]));
    order(&mut world, study(BRITAIN, HOT_BLAST));
    // Industry earns 3 a week. The military has no orders and saves 1 a week.
    weeks(&mut world, 9);
    let progress = world.explain_tech_progress(BRITAIN, HOT_BLAST, None);
    assert_close(progress, 27.0 / 30.0);
    assert!(!world.state().countries.techs[BRITAIN].contains(&HOT_BLAST));
    order(&mut world, study(BRITAIN, DRILL));
    weeks(&mut world, 1);
    let countries = &world.state().countries;
    let research = &countries.research[BRITAIN];
    // 30 of 30 and 9 of 10.
    assert!(countries.techs[BRITAIN].contains(&HOT_BLAST));
    assert!(countries.techs[BRITAIN].contains(&DRILL));
    assert_eq!(research.active, [None; 3]);
    assert!(research.progress.is_empty());
    assert_close(research.spare[TechBranch::Industry as usize], 0.0);
    assert_close(research.spare[TechBranch::Military as usize], 1.0);
    assert_close(world.explain_tech_progress(BRITAIN, DRILL, None), 1.0);
}

#[test]
fn a_change_of_plan_keeps_what_was_paid() {
    let mut world = world(|defs| defs.techs[HOT_BLAST].branch = TechBranch::Military);
    order(&mut world, study(BRITAIN, HOT_BLAST));
    weeks(&mut world, 3);
    let paid = world.explain_tech_progress(BRITAIN, HOT_BLAST, None);
    assert!(paid > 0.0);
    order(&mut world, study(BRITAIN, DRILL));
    weeks(&mut world, 3);
    assert_eq!(world.explain_tech_progress(BRITAIN, HOT_BLAST, None), paid);
    assert!(world.explain_tech_progress(BRITAIN, DRILL, None) > 0.0);
}

#[test]
fn no_research_point_is_lost_or_made_up() {
    // Weekly points and monthly births can fall on the same day.
    let mut world = world(freeze_population);
    let defs = world.defs().clone();
    let start = world.state().countries.techs.clone();
    let mut earned = vec![0.0; start.len()];
    for week in 0..150 {
        for country in start.ids() {
            for tech in defs.techs.ids().filter(|_| week % 10 == 0) {
                let _ = world.submit(study(country, tech));
            }
        }
        weeks(&mut world, 1);
        for (country, earned) in start.ids().zip(&mut earned) {
            *earned += world.explain_research_points(country, None);
        }
    }
    let countries = &world.state().countries;
    let mut learned = 0.0;
    for (country, earned) in start.ids().zip(earned) {
        let new = countries.techs[country].difference(&start[country]);
        let paid: f64 = new.map(|tech| defs.techs[*tech].cost).sum();
        learned += paid;
        let research = &countries.research[country];
        let open: f64 = research.progress.values().chain(&research.spare).sum();
        assert_close(paid + open, earned);
    }
    assert!(learned > 0.0);
}

/// The real scenario with a cheap tech for which France lacks nothing.
fn about_to_learn(key: &str) -> (World, TechId) {
    let mut defs = scenario_defs();
    let tech = defs.techs.ids().find(|id| defs.techs[*id].key == key);
    let tech = tech.expect("the tech is in techs.ron");
    let needed = defs.techs[tech].requires.clone();
    let known = &mut defs.scenario.countries[FRANCE].techs;
    known.extend(needed);
    defs.techs[tech].cost = 3.0;
    (World::new(defs.into(), 42), tech)
}

#[test]
fn power_looms_unlock_the_mechanized_mill() {
    let (mut world, looms) = about_to_learn("power_looms");
    let defs = world.defs().clone();
    let method = |id: &MethodId| defs.methods[*id].unlocked_by == Some(looms);
    let method = defs.methods.ids().find(method).expect("looms are a method");
    let state = world.state();
    let mill = state.buildings.node.ids().find(|id| {
        let offered = &defs.buildings[state.buildings.building_type[*id]].methods;
        let owner = state.nodes.owner[state.buildings.node[*id]];
        owner == Some(FRANCE) && offered.contains(&method)
    });
    let switch = WorldCommand::SetMethod {
        country: FRANCE,
        building: mill.expect("France has a textile mill"),
        method,
    };
    let refused = Err(CommandRejection::MissingTech(looms));
    assert_eq!(world.submit(switch), refused);
    order(&mut world, study(FRANCE, looms));
    weeks(&mut world, 1);
    assert_eq!(world.submit(switch), refused);
    weeks(&mut world, 4);
    assert_eq!(world.submit(switch), Ok(()));
}

#[test]
fn steam_turbines_unlock_their_engine() {
    let (mut world, turbines) = about_to_learn("steam_turbines");
    let defs = world.defs().clone();
    let engine = |id: &_| defs.components[*id].unlocked_by == Some(turbines);
    let engine = defs.components.ids().find(engine);
    let engine = engine.expect("turbines are a component");
    assert!(!world.component_unlocked(FRANCE, engine));
    order(&mut world, study(FRANCE, turbines));
    weeks(&mut world, 5);
    assert!(world.component_unlocked(FRANCE, engine));
    assert!(!world.component_unlocked(BRITAIN, engine));
}

#[test]
fn research_orders_have_to_make_sense() {
    let mut world = world(|_| ());
    let before = world.state_hash();
    let cases = [
        (
            shares(BRITAIN, [500, 250, 251]),
            CommandRejection::SharesDoNotAddUp,
        ),
        (
            shares(BRITAIN, [u16::MAX, 1000, 465]),
            CommandRejection::SharesDoNotAddUp,
        ),
        (
            shares(CountryId(2), [1000, 0, 0]),
            CommandRejection::UnknownCountry,
        ),
        (
            study(FRANCE, HOT_BLAST),
            CommandRejection::MissingPrerequisite(PUDDLING),
        ),
    ];
    for (command, rejection) in cases {
        assert_eq!(world.submit(command), Err(rejection));
    }
    assert_eq!(world.state_hash(), before);
    run(&mut world, 1);
}
