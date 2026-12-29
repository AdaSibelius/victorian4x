//! Who acts on their own depends on who is played, which can be anyone or nobody (ADR-056).

use super::*;

const ALL: [CountryId; 3] = [BRITAIN, FRANCE, PRUSSIA];

fn played_by(player: Option<CountryId>) -> World {
    scenario(42, |defs| defs.scenario.player = player)
}

/// Countries that have chosen something to study, which every rival does on its first day.
fn active(world: &World) -> Vec<CountryId> {
    let research = &world.state().countries.research;
    let studies = |id: &CountryId| research[*id].active.iter().any(Option::is_some);
    ALL.into_iter().filter(studies).collect()
}

#[test]
fn everyone_acts_but_the_country_that_is_played() {
    for (player, rivals) in [
        (Some(BRITAIN), vec![FRANCE, PRUSSIA]),
        (Some(FRANCE), vec![BRITAIN, PRUSSIA]),
        (Some(PRUSSIA), vec![BRITAIN, FRANCE]),
        (None, ALL.to_vec()),
    ] {
        let mut world = played_by(player);
        run(&mut world, 31);
        assert_eq!(active(&world), rivals, "{player:?} is played");
    }
}

#[test]
fn news_is_what_happens_to_the_country_that_is_played() {
    // France and Prussia are at each other's throats, and Britain has no part in it.
    let news = |player: Option<CountryId>| {
        let mut world = awake(|defs| defs.scenario.player = player);
        let demand = WorldCommand::StartPlay {
            country: FRANCE,
            target: PRUSSIA,
            demands: demands(&[Demand::Reparations]),
        };
        submit(&mut world, demand);
        let mut told = Vec::new();
        for _ in 0..3 {
            told.extend(world.tick_day());
        }
        assert!(happened(&world, |e| e == Interrupt::DemandsMade(WAR)));
        told.contains(&Interrupt::DemandsMade(WAR))
    };
    assert!(news(Some(PRUSSIA)));
    // Whoever made them knows.
    assert!(!news(Some(FRANCE)));
    assert!(!news(Some(BRITAIN)));
    assert!(!news(None));
}
