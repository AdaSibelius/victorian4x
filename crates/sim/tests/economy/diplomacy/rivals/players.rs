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

/// Britain is played and France is not. Each has `treasury` at the start of every month. The rates
/// of France, month by month, in percent.
fn french_rates(treasury: f64, change: impl Fn(&mut Defs)) -> Vec<f64> {
    let mut world = awake(|defs| {
        // Nothing to spend money on, and nothing but it on which the tax depends.
        defs.ai.industry.projects = 0;
        defs.ai.armament.soldiers_per_thousand = 0.0;
        for country in defs.scenario.countries.iter_mut() {
            country.treasury = treasury;
        }
        defs.ai.budget.step = 0.05;
        change(defs);
    });
    let start = world.state().countries.income_tax[BRITAIN];
    let mut rates = Vec::new();
    for _ in 0..5 {
        run(&mut world, 31);
        let taxes = &world.state().countries.income_tax;
        assert_eq!(taxes[BRITAIN], start, "a player sets the tax");
        rates.push((taxes[FRANCE] * 1000.0).round() / 10.0);
    }
    rates
}

#[test]
fn a_rival_takes_more_while_it_is_short_of_money_and_less_while_it_has_plenty() {
    // It starts at 10%.
    let most = |most: f64| move |defs: &mut Defs| defs.ai.budget.most_tax = most;
    assert_eq!(
        french_rates(0.0, most(0.22)),
        [15.0, 20.0, 22.0, 22.0, 22.0]
    );
    let least = |defs: &mut Defs| defs.ai.budget.least_tax = 0.02;
    assert_eq!(french_rates(1e7, least), [5.0, 2.0, 2.0, 2.0, 2.0]);
    // Between the two sums it leaves the tax alone.
    let content = |defs: &mut Defs| {
        (defs.ai.budget.scarce, defs.ai.budget.ample) = (1e5, 1e8);
    };
    assert_eq!(french_rates(1e7, content), [10.0; 5]);
}
