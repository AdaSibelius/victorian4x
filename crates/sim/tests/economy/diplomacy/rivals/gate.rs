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
        let before = RIVALS.map(|country| levels(&world, country));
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
        for (country, before) in RIVALS.into_iter().zip(before) {
            let after = levels(&world, country);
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
