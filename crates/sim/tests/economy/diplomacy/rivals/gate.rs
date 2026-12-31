//! The rivals in the real scenario, across 20 seeds and with nobody at the helm of Britain.

use super::*;

/// Until a war is over, which takes one to five years, and at least three years. Rivals mind the risk
/// of war a little less than usual, so that the one that usually comes after four or five years comes
/// sooner.
fn first_war(seeds: std::ops::Range<u64>) {
    for seed in seeds {
        let mut world = scenario(seed, |defs| {
            defs.ai.statecraft.risk_of_war = 45.0;
        });
        let start = world.clone();
        let (mut attacks, mut patrols) = (false, false);
        let signed = |world: &World| happened(world, |e| matches!(e, Interrupt::PeaceSigned(_)));
        for day in 0..6 * 365 {
            if day >= 3 * 365 && signed(&world) {
                break;
            }
            run(&mut world, 1);
            for mission in world.state().forces.formations.mission.iter().flatten() {
                attacks |= matches!(mission, Mission::Front(_));
                patrols |= matches!(mission, Mission::SeaLane(_));
            }
        }
        for country in RIVALS {
            // Where it has ruled all along: a province that changed hands says nothing about building.
            let owners = |world: &World| world.state().nodes.owner.clone();
            let (then, now) = (owners(&start), owners(&world));
            let kept = |node: NodeId| [then[node], now[node]] == [Some(country); 2];
            let [before, after] = [&start, &world].map(|world| levels_where(world, kept));
            // Each employs twice as many as before ADR-055.
            assert!(after >= before + 2, "seed {seed}: {before} to {after}");
            let state = world.state();
            let treasury = state.countries.treasury[country];
            assert!(treasury > 0.0, "seed {seed}: {treasury} pounds left");
            assert!(state.forces.formations.country.contains(&country));
        }
        let trade = world.state().diplomacy.pact(FRANCE, PRUSSIA, Pact::Trade);
        assert!(trade.is_some(), "seed {seed}");
        assert!(attacks && patrols, "seed {seed}: {attacks} {patrols}");
        let taken = happened(&world, |e| matches!(e, Interrupt::NodeTaken { .. }));
        assert!(
            taken && signed(&world),
            "seed {seed}: {:?}",
            world.state().log
        );
        // Only the player's commands are logged, and a replay brings back everyone else's.
        assert!(world.state().commands.is_empty());
        if seed.is_multiple_of(5) {
            let log = world.command_log();
            assert_eq!(log.replay(world.defs().clone()), Ok(world), "seed {seed}");
        }
    }
}

/// The day of the first demands that rivals make, and the state that campaign is in by then.
fn first_demands(seed: u64) -> (u64, World) {
    let mut world = scenario(seed, |defs| {
        defs.ai.statecraft.risk_of_war = 45.0;
    });
    await_event(&mut world, 3 * 365, |event| {
        matches!(event, Interrupt::DemandsMade(_))
    });
    (world.state().days_elapsed, world)
}

#[test]
fn rivals_act_at_other_times_in_other_campaigns_and_at_the_same_ones_when_one_is_repeated() {
    let first: Vec<(u64, World)> = (0..20).map(first_demands).collect();
    let mut days: Vec<u64> = first.iter().map(|(day, _)| *day).collect();
    for seed in [0, 7, 19] {
        assert_eq!(first_demands(seed as u64), first[seed], "seed {seed}");
    }
    days.sort_unstable();
    // Demands are made on the first of a month, and a chance comes once in six of them on average.
    // Before they were left to the seed, all twenty campaigns had the same day.
    let spread = days[days.len() - 1] - days[0];
    days.dedup();
    assert!(days.len() >= 5 && spread >= 180, "{days:?}");
}

// Four tests, so that they run at the same time.
#[test]
fn rivals_build_trade_fight_and_make_peace_for_seeds_0_to_4() {
    first_war(0..5);
}

#[test]
fn rivals_build_trade_fight_and_make_peace_for_seeds_5_to_9() {
    first_war(5..10);
}

#[test]
fn rivals_build_trade_fight_and_make_peace_for_seeds_10_to_14() {
    first_war(10..15);
}

#[test]
fn rivals_build_trade_fight_and_make_peace_for_seeds_15_to_19() {
    first_war(15..20);
}
