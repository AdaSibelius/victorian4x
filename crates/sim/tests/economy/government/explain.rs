//! ADR-005 for what governments see.

use std::sync::Arc;

use defs::{TechBranch, WorldCommand};

use super::*;
use crate::common::run;
use crate::explain::assert_explained;
use crate::setup::*;

#[test]
fn every_number_of_a_government_is_explained_by_its_terms() {
    for defs in [scenario_defs(), one_market_defs()].map(Arc::new) {
        let mut world = World::new(defs.clone(), 42);
        let node = NodeId(10);
        let country = BRITAIN;
        let claimed = world.submit(WorldCommand::ClaimFrontier { country, node });
        for tech in defs.techs.ids() {
            for country in defs.scenario.countries.ids() {
                let _ = world.submit(WorldCommand::SetResearch { country, tech });
            }
        }
        for law in defs.governance.laws.ids() {
            let country = FRANCE;
            let _ = world.submit(WorldCommand::EnactLaw { country, law });
        }
        // Before anything happened, after a week, after two monthly counts, and a year later.
        for days in [0, 7, 60, 366] {
            run(&mut world, days);
            check(&world);
        }
        let progress = world.explain_colony_progress(node, None);
        assert_eq!(claimed.is_ok(), progress > 0.0, "{claimed:?}");
    }
}

fn check(world: &World) {
    let defs = world.defs();
    let state = world.state();
    for country in state.countries.research.ids() {
        let mut clout = 0.0;
        let mut unrest = 0.0;
        for group in defs.interest_groups.ids() {
            let share = world.explain_clout(country, group, None);
            assert_explained(share, |out| world.explain_clout(country, group, out));
            clout += share;
            let approval = world.explain_approval(country, group, None);
            assert_explained(approval, |out| world.explain_approval(country, group, out));
            unrest += share * (-approval / defs.governance.politics.unrest_at).clamp(0.0, 1.0);
            let wage = world.explain_group_real_wage(country, group, None);
            assert_explained(wage, |out| {
                world.explain_group_real_wage(country, group, out)
            });
            let living = world.explain_group_living(country, group, None);
            assert!((0.0..=20.0 + 1e-9).contains(&living), "{living}");
            assert_explained(living, |out| {
                world.explain_group_living(country, group, out)
            });
        }
        // In a world with one market, two countries have nobody left.
        let people = world.explain_population(country, None);
        assert_close(clout, if people > 0.0 { 1.0 } else { 0.0 });
        assert_explained(unrest, |out| world.explain_unrest(country, out));

        let mut points = 0.0;
        for branch in TechBranch::ALL {
            let share = world.explain_branch_points(country, branch, None);
            assert_explained(share, |out| {
                world.explain_branch_points(country, branch, out)
            });
            points += share;
        }
        assert_explained(points, |out| world.explain_research_points(country, out));
        for tech in defs.techs.ids() {
            let spent = state.countries.research[country].progress.get(&tech);
            let known = state.countries.techs[country].contains(&tech);
            let spent = spent.map_or(f64::from(known), |spent| spent / defs.techs[tech].cost);
            assert_explained(spent, |out| world.explain_tech_progress(country, tech, out));
        }
        let spare = world.explain_bureaucracy(country, None);
        assert_explained(spare, |out| world.explain_bureaucracy(country, out));
        for good in defs.goods.ids() {
            let tariffs = &state.countries.tariffs[country];
            // Both other countries, and nothing on its own goods.
            let mean = tariffs.iter().map(|rates| rates[good]).sum::<f64>();
            let mean = (mean - tariffs[country][good]) / 2.0;
            assert_explained(mean, |out| world.explain_average_tariff(country, good, out));
        }
    }
    for pop in state.pops.node.ids() {
        let wage = world.explain_real_wage(pop, None);
        assert!(wage > 0.0, "{wage}");
        assert_explained(wage, |out| world.explain_real_wage(pop, out));
    }
    for node in state.nodes.colony.ids() {
        let progress = world.explain_colony_progress(node, None);
        assert_explained(progress, |out| world.explain_colony_progress(node, out));
        let growth = world.explain_colony_growth(node, None);
        assert_explained(growth, |out| world.explain_colony_growth(node, out));
    }
}
