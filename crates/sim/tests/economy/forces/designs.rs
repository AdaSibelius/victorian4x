//! What parts make a sound design, and what it can do.

use defs::{Cause, DesignStat};
use sim::{explain_design, CommandRejection, DesignFlaw};

use super::*;

#[test]
fn the_numbers_of_a_ship_follow_from_its_parts() {
    let defs = armed_world(|_| ()).defs().clone();
    let stat = |stat| explain_design(&defs, &steamer(), stat, None);
    assert_close(stat(DesignStat::Load), 150.0 + 80.0 + 60.0 + 420.0);
    // The hull weighs half its capacity of 900.
    assert_close(stat(DesignStat::Displacement), 1160.0);
    assert_close(stat(DesignStat::CoalBurn), 25.0);
    assert_close(stat(DesignStat::Bunkers), 400.0);
    assert_close(stat(DesignStat::Armor), 4.0);
    assert_close(stat(DesignStat::Firepower), 40.0);
    assert_close(stat(DesignStat::Cost(IRON)), 65.0);
    assert_close(stat(DesignStat::Soldiers), 0.0);
    // 320 horsepower = 1160^(2/3) * knots^3 / 250.
    let knots = stat(DesignStat::Speed);
    assert_close(1160_f64.powf(2.0 / 3.0) * knots.powi(3) / 250.0, 320.0);
    assert!((8.9..9.1).contains(&knots), "{knots}");
    // 400 tons last 16 days. A knot is 1.852 km an hour.
    assert_close(stat(DesignStat::Range), knots * 1.852 * 24.0 * 16.0);
}

#[test]
fn coal_beyond_the_provisions_adds_no_range() {
    let defs = armed_world(|defs| defs.military.ships.endurance_days = 10.0);
    let defs = defs.defs();
    let stat = |stat| explain_design(defs, &steamer(), stat, None);
    let knots = stat(DesignStat::Speed);
    assert_close(stat(DesignStat::Range), knots * 1.852 * 24.0 * 10.0);
}

#[test]
fn the_numbers_of_an_army_follow_from_its_parts() {
    let defs = armed_world(|_| ()).defs().clone();
    let brigade = parts(&[(INFANTRY, 3), (BATTERY, 2)]);
    let stat = |stat| explain_design(&defs, &brigade, stat, None);
    assert_close(stat(DesignStat::Soldiers), 3240.0);
    assert_close(stat(DesignStat::Firepower), 9.0);
    for none in [DesignStat::Speed, DesignStat::Range, DesignStat::Armor] {
        assert_eq!(stat(none), 0.0);
    }
}

#[test]
fn every_number_of_a_design_is_the_sum_of_its_terms() {
    let defs = scenario_defs();
    let pick = |key: &str, count| {
        let mut ids = defs.components.ids();
        let id = ids.find(|id| defs.components[*id].key == key);
        (id.expect("the component is in components.ron"), count)
    };
    let steamer = parts(&[
        pick("iron_hull", 1),
        pick("steam_turbine", 1),
        pick("iron_belt", 2),
        pick("shell_gun_68", 24),
        pick("deep_coal_bunker", 2),
    ]);
    let army = parts(&[pick("rifled_infantry", 5), pick("breech_battery", 3)]);
    let stats = [
        DesignStat::Load,
        DesignStat::Displacement,
        DesignStat::Speed,
        DesignStat::CoalBurn,
        DesignStat::Bunkers,
        DesignStat::Range,
        DesignStat::Armor,
        DesignStat::Firepower,
        DesignStat::Soldiers,
    ];
    let costs = defs.goods.ids().map(DesignStat::Cost);
    for stat in stats.into_iter().chain(costs) {
        for design in [steamer, army] {
            let mut terms = Vec::new();
            let value = explain_design(&defs, &design, stat, Some(&mut terms));
            let sum: f64 = terms.iter().map(|term| term.amount).sum();
            assert!((value - sum).abs() < 0.01, "{stat:?}: {value}, not {sum}");
        }
    }
    let mut terms = Vec::new();
    explain_design(&defs, &steamer, DesignStat::Firepower, Some(&mut terms));
    assert_eq!(terms.len(), 1);
    assert_eq!(terms[0].cause, Cause::Component(pick("shell_gun_68", 1).0));
}

#[test]
fn parts_that_make_no_ship_or_army_are_refused() {
    let mut world = armed_world(|_| ());
    let before = world.state_hash();
    let cases = [
        (parts(&[]), DesignFlaw::NoParts),
        (parts(&[(ComponentId(7), 1)]), DesignFlaw::UnknownComponent),
        (parts(&[(INFANTRY, 0)]), DesignFlaw::ZeroCount),
        (
            parts(&[(INFANTRY, 1), (INFANTRY, 2)]),
            DesignFlaw::ListedTwice,
        ),
        (parts(&[(HULL, 1), (INFANTRY, 1)]), DesignFlaw::MixedArms),
        (parts(&[(ENGINE, 1), (BUNKER, 1)]), DesignFlaw::NotOneHull),
        (
            parts(&[(HULL, 2), (ENGINE, 1), (BUNKER, 1)]),
            DesignFlaw::NotOneHull,
        ),
        (parts(&[(HULL, 1), (GUN, 1)]), DesignFlaw::NoEngine),
        (parts(&[(HULL, 1), (ENGINE, 1)]), DesignFlaw::NoBunker),
        // 150 + 210 + 180 * 3 is exactly 900 tons. One gun more is too much.
        (
            parts(&[(HULL, 1), (ENGINE, 1), (BUNKER, 1), (GUN, 181)]),
            DesignFlaw::Overloaded,
        ),
    ];
    for (parts, flaw) in cases {
        let refused = Err(CommandRejection::Flawed(flaw));
        assert_eq!(world.submit(save(parts)), refused);
    }
    assert_eq!(world.state_hash(), before);
    let full = parts(&[(HULL, 1), (ENGINE, 1), (BUNKER, 1), (GUN, 180)]);
    submit(&mut world, save(full));
}

#[test]
fn a_design_needs_the_techs_of_all_its_parts() {
    let mut world = world(|_| ());
    let refused = Err(CommandRejection::MissingTech(HOT_BLAST));
    assert_eq!(world.submit(save(steamer())), refused);
    submit(&mut world, save(army()));
}

#[test]
fn a_design_holds_eight_different_parts_at_most() {
    let part = Part {
        component: GUN,
        count: 1,
    };
    assert!(Parts::new(&[part; 8]).is_some());
    assert!(Parts::new(&[part; 9]).is_none());
}
