//! Diplomatic plays: who may demand what, who joins, and how they end.

use defs::LawId;
use sim::CommandRejection;

use super::*;

const CEDE_WIGAN: Demand = Demand::Cession(WIGAN);

fn play(country: CountryId, target: CountryId, list: &[Demand]) -> WorldCommand {
    WorldCommand::StartPlay {
        country,
        target,
        demands: demands(list),
    }
}

#[test]
fn only_what_the_target_can_give_may_be_demanded() {
    let mut world = theater(|defs| {
        // Wigan loses its port.
        let mines = |start: &StartBuilding| start.node != WIGAN;
        defs.scenario.buildings.retain(mines);
    });
    let refused = [
        (
            play(BRITAIN, BRITAIN, &[CEDE_WIGAN]),
            CommandRejection::WithItself,
        ),
        (
            play(BRITAIN, FRANCE, &[]),
            CommandRejection::NothingDemanded,
        ),
        (
            play(BRITAIN, PRUSSIA, &[CEDE_WIGAN]),
            CommandRejection::NotTheirs,
        ),
        (
            play(BRITAIN, FRANCE, &[Demand::Cession(PARIS)]),
            CommandRejection::Capital,
        ),
        (
            play(BRITAIN, FRANCE, &[Demand::TreatyPort(WIGAN)]),
            CommandRejection::NoPort,
        ),
        (
            play(BRITAIN, FRANCE, &[Demand::Cession(NodeId(9))]),
            CommandRejection::UnknownNode,
        ),
        (
            play(BRITAIN, FRANCE, &[CEDE_WIGAN, Demand::TreatyPort(WIGAN)]),
            CommandRejection::DemandedTwice,
        ),
    ];
    for (command, reason) in refused {
        assert_eq!(world.submit(command), Err(reason), "{command:?}");
    }
    order(&mut world, play(BRITAIN, FRANCE, &[CEDE_WIGAN]));
    let engaged = Err(CommandRejection::AlreadyEngaged);
    assert_eq!(world.submit(play(PRUSSIA, FRANCE, &[CEDE_WIGAN])), engaged);
}

#[test]
fn a_play_that_nobody_ends_becomes_a_war_on_its_day() {
    let mut world = theater(|defs| defs.diplomacy.plays.days = 20);
    order(&mut world, play(BRITAIN, FRANCE, &[CEDE_WIGAN]));
    run(&mut world, 19);
    assert!(!at_war(&world));
    run(&mut world, 1);
    assert!(at_war(&world));
}

#[test]
fn giving_in_before_the_war_grants_the_demands_or_drops_them() {
    let mut world = theater(|_| {});
    order(&mut world, play(BRITAIN, FRANCE, &[CEDE_WIGAN]));
    let concede = |country| WorldCommand::Concede { country, war: WAR };
    for (country, owner) in [(FRANCE, BRITAIN), (BRITAIN, FRANCE)] {
        let mut world = world.clone();
        order(&mut world, concede(country));
        assert_eq!(world.state().nodes.owner[WIGAN], Some(owner));
        assert_eq!(world.state().diplomacy.wars[WAR].phase, WarPhase::Over);
        let again = play(BRITAIN, FRANCE, &[Demand::Reparations]);
        assert_eq!(world.submit(again), Err(CommandRejection::BoundByTreaty));
        // The truce lasts five years.
        run(&mut world, 5 * 365);
        assert_eq!(world.submit(again), Ok(()));
    }
    let declare = |country| WorldCommand::DeclareWar { country, war: WAR };
    let outsider = Err(CommandRejection::NotTheLeader);
    assert_eq!(world.submit(declare(PRUSSIA)), outsider);
    order(&mut world, declare(FRANCE));
    // Whoever started it must win it or sign a peace.
    let too_late = Err(CommandRejection::AtWarAlready);
    assert_eq!(world.submit(concede(BRITAIN)), too_late);
    order(&mut world, concede(FRANCE));
    assert_eq!(world.state().nodes.owner[WIGAN], Some(BRITAIN));
}

#[test]
fn people_enslaved_under_one_government_are_free_under_another_that_forbids_it() {
    let mut world = theater(|defs| {
        defs.scenario.countries[FRANCE].laws = vec![LawId(10)];
        for node in [WIGAN, PARIS] {
            defs.scenario.pops.push(StartPop {
                node,
                profession: LABORERS,
                size: 1000,
                enslaved: true,
            });
        }
    });
    let held = |world: &World, node| {
        let pops = &world.state().pops;
        let held = pops.node.ids().filter(|pop| pops.enslaved[*pop]);
        let held = held.filter(|pop| pops.node[*pop] == node);
        held.map(|pop| pops.size[pop]).sum::<f64>()
    };
    assert!(held(&world, WIGAN) > 0.0);
    order(&mut world, play(BRITAIN, FRANCE, &[CEDE_WIGAN]));
    let country = FRANCE;
    order(&mut world, WorldCommand::Concede { country, war: WAR });
    assert_eq!(world.state().nodes.owner[WIGAN], Some(BRITAIN));
    weeks(&mut world, 1);
    assert_eq!(held(&world, WIGAN), 0.0);
    assert!(held(&world, PARIS) > 0.0);
}

/// Whom each side calls for help when Britain starts a play against France after Prussia signed
/// `pacts` with either.
fn called(pacts: &[(CountryId, Pact)]) -> [Vec<CountryId>; 2] {
    let mut world = theater(|_| {});
    for (partner, pact) in pacts {
        sign(&mut world, *partner, PRUSSIA, *pact);
    }
    order(&mut world, play(BRITAIN, FRANCE, &[CEDE_WIGAN]));
    let sides = &world.state().diplomacy.wars[WAR].sides;
    let leaders = sides.iter().map(|side| side.members.clone());
    assert!(
        leaders.eq([vec![BRITAIN], vec![FRANCE]]),
        "nobody has answered"
    );
    [0, 1].map(|side| sides[side].called.iter().copied().collect())
}

#[test]
fn allies_are_called_and_defensive_pacts_count_only_for_the_defender() {
    let nobody = [vec![], vec![]];
    let by_britain = [vec![PRUSSIA], vec![]];
    let by_france = [vec![], vec![PRUSSIA]];
    assert_eq!(called(&[(FRANCE, Pact::Transit)]), nobody);
    assert_eq!(called(&[(BRITAIN, Pact::Alliance)]), by_britain);
    assert_eq!(called(&[(BRITAIN, Pact::Defense)]), nobody);
    assert_eq!(called(&[(FRANCE, Pact::Alliance)]), by_france);
    assert_eq!(called(&[(FRANCE, Pact::Defense)]), by_france);
    // Bound to both, Prussia stays out.
    let both = [(BRITAIN, Pact::Alliance), (FRANCE, Pact::Defense)];
    assert_eq!(called(&both), nobody);
}

#[test]
fn war_ends_all_treaties_between_the_sides_and_no_others() {
    let mut world = theater(|_| {});
    let between = sign(&mut world, BRITAIN, FRANCE, Pact::Trade);
    let other = sign(&mut world, BRITAIN, PRUSSIA, Pact::Trade);
    let friendly = world.explain_relations(BRITAIN, FRANCE, None);
    war_for(&mut world, &[CEDE_WIGAN]);
    let treaties = &world.state().diplomacy.treaties;
    assert_eq!(treaties[between].phase, TreatyPhase::Over);
    assert!(treaties[other].is_in_force());
    // 100 points for the war, 30 for starting one, 20 for the demands, and 10 of the pact.
    let hostile = world.explain_relations(BRITAIN, FRANCE, None);
    assert!(hostile <= friendly - 160.0, "{friendly} {hostile}");
}

#[test]
fn friends_cannot_make_demands_of_each_other() {
    for pact in [Pact::Defense, Pact::Alliance] {
        let mut world = theater(|_| {});
        sign(&mut world, FRANCE, BRITAIN, pact);
        let refused = Err(CommandRejection::BoundByTreaty);
        assert_eq!(world.submit(play(BRITAIN, FRANCE, &[CEDE_WIGAN])), refused);
    }
}
