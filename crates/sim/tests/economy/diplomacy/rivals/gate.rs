//! The rivals in the real scenario, across 20 seeds and with nobody at the helm of Britain.

use super::*;

/// Three years in which rivals mind the risk of war a little less than usual, so that the one that
/// usually comes after four or five years comes sooner.
fn three_years(seeds: std::ops::Range<u64>) {
    for seed in seeds {
        let mut world = scenario(seed, |defs| {
            defs.ai.statecraft.risk_of_war = 45.0;
        });
        let before = RIVALS.map(|country| levels(&world, country));
        let (mut attacks, mut patrols) = (false, false);
        for _ in 0..3 * 365 {
            run(&mut world, 1);
            for mission in world.state().forces.formations.mission.iter().flatten() {
                attacks |= matches!(mission, Mission::Front(_));
                patrols |= matches!(mission, Mission::SeaLane(_));
            }
        }
        for (country, before) in RIVALS.into_iter().zip(before) {
            let after = levels(&world, country);
            assert!(after >= before + 3, "seed {seed}: {before} to {after}");
            let state = world.state();
            let treasury = state.countries.treasury[country];
            assert!(treasury > 0.0, "seed {seed}: {treasury} pounds left");
            assert!(state.forces.formations.country.contains(&country));
        }
        let trade = world.state().diplomacy.pact(FRANCE, PRUSSIA, Pact::Trade);
        assert!(trade.is_some(), "seed {seed}");
        assert!(attacks && patrols, "seed {seed}: {attacks} {patrols}");
        let taken = happened(&world, |e| matches!(e, Interrupt::NodeTaken { .. }));
        let peace = happened(&world, |e| matches!(e, Interrupt::PeaceSigned(_)));
        assert!(taken && peace, "seed {seed}: {:?}", world.state().log);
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
    three_years(0..5);
}

#[test]
fn rivals_build_trade_fight_and_make_peace_for_seeds_5_to_9() {
    three_years(5..10);
}

#[test]
fn rivals_build_trade_fight_and_make_peace_for_seeds_10_to_14() {
    three_years(10..15);
}

#[test]
fn rivals_build_trade_fight_and_make_peace_for_seeds_15_to_19() {
    three_years(15..20);
}
