//! Interest groups: how much they count, and what they think of the government.

use defs::{Cause, InterestGroupDef, PopId, Support, Term, WorldCommand};

use super::*;
use crate::common::run;
use crate::explain::assert_explained;
use crate::setup::*;

const CLERISY: IgId = IgId(1);

/// The fixture with a second group, for the clerks.
fn two_groups(change: impl FnOnce(&mut Defs)) -> World {
    world(|defs| {
        defs.interest_groups.push(InterestGroupDef {
            key: "clerisy".into(),
            name: "Clerisy".into(),
            support: vec![Support {
                profession: CLERKS,
                weight: 1.0,
            }],
        });
        change(defs);
    })
}

fn term(terms: &[Term], cause: Cause) -> f64 {
    let term = terms.iter().find(|term| term.cause == cause);
    term.unwrap_or_else(|| panic!("no {cause:?} in {terms:?}"))
        .amount
}

#[test]
fn approval_weighs_life_wages_taxes_laws_and_tariffs() {
    let mut world = two_groups(|_| ());
    // Everyone starts with their basic needs met (10 points, 3 above expectations, at 1.1
    // each) and wages that buy what they need. An income tax of 10% costs 0.9 points, and the
    // tariff of 10% on coal another 0.6 with workingmen.
    assert_close(world.explain_approval(BRITAIN, WORKINGMEN, None), 1.8);
    assert_close(world.explain_approval(BRITAIN, CLERISY, None), 2.4);

    let country = BRITAIN;
    enact(&mut world, CLOSED_PORTS);
    let permille = 500;
    order(&mut world, WorldCommand::SetIncomeTax { country, permille });
    run(&mut world, 30);
    // Groups are asked once a month.
    assert_close(world.explain_approval(BRITAIN, WORKINGMEN, None), 1.8);
    run(&mut world, 1);
    let mut terms = Vec::new();
    let approval = world.explain_approval(BRITAIN, WORKINGMEN, Some(&mut terms));
    assert_close(term(&terms, Cause::IncomeTax), -4.5);
    assert_close(term(&terms, Cause::Law(CLOSED_PORTS)), -4.0);
    // The law raised the tariff to 50%.
    assert_close(term(&terms, Cause::TariffsOn(COAL)), -3.0);
    // Nobody grows grain in the fixture. A month in, hunger has cost all 10 points.
    assert_close(term(&terms, Cause::LivingStandard), -7.7);
    let wage = world.explain_group_real_wage(BRITAIN, WORKINGMEN, None);
    assert!(wage < 1.0, "{wage}");
    assert_close(term(&terms, Cause::RealWage), 8.0 * (wage - 1.0));
    assert!(approval < -12.0);
    // At -12 points a group has turned against the government with all its clout.
    terms.clear();
    world.explain_unrest(BRITAIN, Some(&mut terms));
    let clout = world.explain_clout(BRITAIN, WORKINGMEN, None);
    assert_close(term(&terms, Cause::LeaningTo(WORKINGMEN)), clout);
}

#[test]
fn followers_with_savings_and_favored_groups_have_more_clout() {
    let world = two_groups(|_| ());
    let wealth = &world.state().pops.wealth;
    // Savings per head, in units of half a pound, of 40,000 clerks and 25,000 laborers.
    let clerks = 40_000.0 * (1.0 + wealth[PopId(0)] / 40_000.0 / 0.5).sqrt();
    let laborers = 25_000.0 * (1.0 + wealth[WIGAN_LABORERS] / 25_000.0 / 0.5).sqrt();
    let share = laborers / (laborers + clerks);
    assert_close(world.explain_clout(BRITAIN, WORKINGMEN, None), share);
    assert_close(world.explain_clout(BRITAIN, CLERISY, None), 1.0 - share);
    // France has laborers only.
    assert_close(world.explain_clout(FRANCE, WORKINGMEN, None), 1.0);
    assert_eq!(world.explain_clout(FRANCE, CLERISY, None), 0.0);

    // Closed ports count workingmen one and a half times.
    let favored = two_groups(|defs| defs.governance.starting_laws.trade = CLOSED_PORTS);
    let expected = 1.5 * laborers / (1.5 * laborers + clerks);
    let clout = favored.explain_clout(BRITAIN, WORKINGMEN, None);
    assert_close(clout, expected);
    let mut terms = Vec::new();
    favored.explain_clout(BRITAIN, WORKINGMEN, Some(&mut terms));
    let law = terms.last().expect("the law is a term");
    assert_eq!(
        (law.cause, law.factor),
        (Cause::Law(CLOSED_PORTS), Some(1.5))
    );
}

struct Britain {
    grain_price: f64,
    real_wage: f64,
    workingmen_on_wages: f64,
    landed_gentry: f64,
    industrialists: f64,
}

/// Averages over the last eight of 26 weeks.
fn half_a_year(world: &mut World) -> Britain {
    let defs = world.defs().clone();
    let group = |key: &str| {
        let found = defs.interest_groups.ids();
        let mut found = found.filter(|id| defs.interest_groups[*id].key == key);
        found.next().expect("the group is in interest_groups.ron")
    };
    let workingmen = group("workingmen");
    let home: Vec<NodeId> = {
        let owner = &world.state().nodes.owner;
        owner
            .ids()
            .filter(|node| owner[*node] == Some(BRITAIN))
            .collect()
    };
    weeks(world, 18);
    let mut sums = [0.0; 5];
    for _ in 0..8 {
        weeks(world, 1);
        let mut terms = Vec::new();
        world.explain_approval(BRITAIN, workingmen, Some(&mut terms));
        let price = |node: &NodeId| world.state().nodes.market[*node].price[GRAIN];
        let approval = |key| world.explain_approval(BRITAIN, group(key), None);
        let now = [
            home.iter().map(price).sum::<f64>() / home.len() as f64,
            world.explain_group_real_wage(BRITAIN, workingmen, None),
            term(&terms, Cause::RealWage),
            approval("landed_gentry"),
            approval("industrialists"),
        ];
        for (sum, value) in sums.iter_mut().zip(now) {
            *sum += value / 8.0;
        }
        for group in defs.interest_groups.ids() {
            let approval = world.explain_approval(BRITAIN, group, None);
            assert_explained(approval, |out| world.explain_approval(BRITAIN, group, out));
        }
    }
    let [grain_price, real_wage, workingmen_on_wages, landed_gentry, industrialists] = sums;
    Britain {
        grain_price,
        real_wage,
        workingmen_on_wages,
        landed_gentry,
        industrialists,
    }
}

#[test]
fn a_grain_tariff_makes_bread_dear_wages_poor_and_landowners_content() {
    for seed in 0..20 {
        let mut free = World::new(scenario_defs().into(), seed);
        // Seeds differ from the first harvest on, two weeks after this.
        weeks(&mut free, 50);
        let mut taxed = free.clone();
        for partner in [FRANCE, CountryId(2)] {
            let tariff = WorldCommand::SetTariff {
                country: BRITAIN,
                partner,
                good: GRAIN,
                permille: 1000,
            };
            order(&mut taxed, tariff);
        }
        let (free, taxed) = (half_a_year(&mut free), half_a_year(&mut taxed));
        let prices = [free.grain_price, taxed.grain_price];
        // Less than in the towns alone, since families with a plot buy little bread (ADR-055).
        assert!(prices[1] > 1.02 * prices[0], "seed {seed}: {prices:?}");
        let wages = [free.real_wage, taxed.real_wage];
        assert!(wages[1] < 0.98 * wages[0], "seed {seed}: {wages:?}");
        // By more than the 0.01 that a derivation may be off.
        let workingmen = taxed.workingmen_on_wages - free.workingmen_on_wages;
        assert!(workingmen < -0.01, "seed {seed}: {workingmen}");
        // 90% more on the price is worth 7.2 points to the gentry and -3.6 to industrialists.
        let gentry = taxed.landed_gentry - free.landed_gentry;
        assert!(gentry > 3.0, "seed {seed}: {gentry}");
        let industrialists = taxed.industrialists - free.industrialists;
        assert!(industrialists < -2.0, "seed {seed}: {industrialists}");
    }
}
