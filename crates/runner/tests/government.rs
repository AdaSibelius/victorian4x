//! Projection tests for M6a/M6b government, politics, research, and bureaucracy measures.

use std::path::Path;
use std::sync::Arc;

use defs::{load_defs, CountryId, Defs, Measure, TickSpeed, WorldCommand};
use runner::Projector;
use sim::World;

const BRITAIN: CountryId = CountryId(0);

fn scenario() -> Arc<Defs> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/north_atlantic");
    Arc::new(load_defs(&dir).expect("data/ is valid"))
}

#[test]
fn government_measures_and_state_project_accurately() {
    let defs = scenario();
    let mut world = World::new(defs.clone(), 42);
    let mut projector = Projector::default();
    let free_trade = defs
        .governance
        .laws
        .ids()
        .find(|id| defs.governance.laws[*id].key == "free_trade")
        .expect("free_trade exists");
    let tech = defs
        .techs
        .ids()
        .find(|id| {
            !world.state().countries.techs[BRITAIN].contains(id)
                && defs.techs[*id]
                    .requires
                    .iter()
                    .all(|r| world.state().countries.techs[BRITAIN].contains(r))
        })
        .expect("researchable tech exists");
    let branch = defs.techs[tech].branch;

    assert_eq!(
        world.submit(WorldCommand::EnactLaw {
            country: BRITAIN,
            law: free_trade,
        }),
        Ok(())
    );
    assert_eq!(
        world.submit(WorldCommand::SetResearchShares {
            country: BRITAIN,
            industry: 600,
            society: 200,
            military: 200,
        }),
        Ok(())
    );
    assert_eq!(
        world.submit(WorldCommand::SetResearch {
            country: BRITAIN,
            tech,
        }),
        Ok(())
    );

    for _ in 0..35 {
        world.tick_day();
        projector.day_passed(&world);
    }
    let snapshot = projector.snapshot(&world, TickSpeed::Pause, None);

    assert_eq!(snapshot.laws[BRITAIN].trade, free_trade);
    assert_eq!(
        snapshot.research[BRITAIN].active[branch as usize],
        Some(tech)
    );
    assert!((snapshot.research[BRITAIN].shares.industry - 0.6).abs() < 0.001);

    let expected_measures = [
        Measure::Unrest(BRITAIN),
        Measure::ResearchPoints(BRITAIN),
        Measure::BranchPoints(BRITAIN, branch),
        Measure::TechProgress(BRITAIN, tech),
        Measure::Bureaucracy(BRITAIN),
    ];
    for measure in expected_measures {
        let fig = snapshot.figures.get(measure).expect("measure projected");
        let sum: f64 = fig.terms.iter().map(|t| t.amount).sum();
        assert!((sum - fig.value).abs() < 0.01, "{measure:?}: {fig:?}");
    }
    let clout_sum: f64 = defs
        .interest_groups
        .ids()
        .map(|ig| snapshot.figures.value(Measure::Clout(BRITAIN, ig)).unwrap())
        .sum();
    assert!((clout_sum - 1.0).abs() < 0.01, "clout sum = {clout_sum}");
}
