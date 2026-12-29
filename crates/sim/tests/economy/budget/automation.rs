//! How a treasury sets its own rates.

use defs::{LawId, Rate::*};
use sim::CommandRejection;

use super::*;

const TAXES: [Rate; 4] = [IncomeTax, LandTax, Comforts, PortDues];

/// Britain with an income tax of 10%, and with officials who cost more than that brings in.
fn short_of_money(change: impl FnOnce(&mut Defs)) -> World {
    world(|defs| {
        defs.budget.automation.at_start = true;
        defs.scenario.countries[BRITAIN].treasury = 1300.0;
        defs.livelihoods.officials.per_thousand = 100.0;
        defs.livelihoods.officials.professions = vec![LABORERS];
        change(defs);
    })
}

/// Britain with money for centuries.
fn swimming_in_money() -> World {
    world(|defs| defs.budget.automation.at_start = true)
}

/// The rate that changed in each month, with its new value.
fn steps(world: &mut World, months: u32) -> Vec<(Rate, f64)> {
    let rates = |world: &World| world.state().countries.rates[BRITAIN];
    let mut steps = Vec::new();
    for _ in 0..months {
        let before = rates(world);
        run(world, 1);
        while !world.state().date.is_first_of_month() {
            run(world, 1);
        }
        let after = rates(world);
        let changed = Rate::ALL
            .into_iter()
            .filter(|rate| before[*rate] != after[*rate]);
        let changed: Vec<Rate> = changed.collect();
        assert!(changed.len() <= 1, "{changed:?} in a month");
        steps.extend(changed.into_iter().map(|rate| (rate, after[rate])));
    }
    steps
}

#[test]
fn a_treasury_short_of_money_raises_the_tax_furthest_from_its_ceiling() {
    let mut world = short_of_money(|_| {});
    // The income tax is at 40% of its 25%. The others start from nothing, and take turns: a step
    // is 4% of the way for taxes, and 3.3% for dues of up to 0.60.
    let expected = [
        (LandTax, 0.01),
        (Comforts, 0.01),
        (PortDues, 0.02),
        (PortDues, 0.04),
        (LandTax, 0.02),
    ];
    assert_eq!(steps(&mut world, 5), expected);
}

#[test]
fn a_treasury_with_too_much_lowers_taxes_to_their_floor_and_then_helps_the_poor() {
    let mut world = swimming_in_money();
    let steps = steps(&mut world, 14);
    let income: Vec<f64> = steps[..8]
        .iter()
        .map(|(rate, value)| {
            assert_eq!(*rate, IncomeTax);
            *value
        })
        .collect();
    assert_eq!(income, [0.09, 0.08, 0.07, 0.06, 0.05, 0.04, 0.03, 0.02]);
    // Up to half of what they need, and no further.
    let relief = &steps[8..];
    let expected = [0.05, 0.1, 0.15, 0.2, 0.25, 0.3].map(|value| (PoorRelief, value));
    assert_eq!(relief, expected);
}

/// Only the income tax, at its ceiling, and relief of 10% where 25% is usual.
fn at_the_ceiling(defs: &mut Defs) {
    let rules = &mut defs.budget.automation;
    rules.at_start = true;
    rules.taxes.truncate(1);
    rules.usual_relief = 0.25;
    defs.budget.rates.income_tax.start = 0.25;
    defs.budget.rates.poor_relief.start = 0.1;
}

#[test]
fn a_treasury_that_cannot_raise_any_tax_gives_less_to_the_poor_down_to_nothing() {
    let mut world = short_of_money(at_the_ceiling);
    let expected = [(PoorRelief, 0.05), (PoorRelief, 0.0)];
    assert_eq!(steps(&mut world, 4), expected);
}

#[test]
fn relief_is_back_at_its_usual_level_before_any_tax_falls() {
    let mut world = world(at_the_ceiling);
    let expected = [
        (PoorRelief, 0.15),
        (PoorRelief, 0.2),
        (PoorRelief, 0.25),
        (IncomeTax, 0.24),
    ];
    assert_eq!(steps(&mut world, 4), expected);
}

#[test]
fn a_treasury_obeys_the_tax_law() {
    // The law allows 5%.
    let mut world = short_of_money(|defs| {
        defs.governance.laws[LawId(3)].unlocked_by = None;
        defs.scenario.countries[BRITAIN].laws = vec![LawId(3)];
        defs.budget.rates.income_tax.start = 0.04;
        defs.budget.automation.taxes.truncate(1);
    });
    assert_eq!(steps(&mut world, 4), [(IncomeTax, 0.05)]);
}

#[test]
fn a_rate_set_by_hand_stays_until_the_treasury_is_put_in_charge_again() {
    let mut world = short_of_money(|_| {});
    assert!(world.state().countries.automated[BRITAIN]);
    set_rate(&mut world, LandTax, 30);
    assert_eq!(steps(&mut world, 3), [(LandTax, 0.03)]);
    assert!(!world.state().countries.automated[BRITAIN]);
    assert!(world.state().countries.automated[FRANCE]);
    let (country, on) = (BRITAIN, true);
    order(&mut world, WorldCommand::AutomateRates { country, on });
    assert_eq!(steps(&mut world, 1), [(Comforts, 0.01)]);
}

#[test]
fn no_rate_leaves_its_bounds() {
    let mut world = world(|_| {});
    for rate in TAXES.into_iter().chain([PriceGoal, Schools, PoorRelief]) {
        let bounds = world.defs().budget.rates[rate];
        let refused = world.submit(WorldCommand::SetRate {
            country: BRITAIN,
            rate,
            thousandths: (bounds.most * 1000.0) as i16 + 1,
        });
        let expected = if rate == IncomeTax {
            CommandRejection::TaxAboveIncome
        } else {
            CommandRejection::RateOutOfRange
        };
        assert_eq!(refused, Err(expected), "{rate:?}");
        set_rate(&mut world, rate, (bounds.most * 1000.0) as i16);
        run(&mut world, 1);
        assert_explained(bounds.most, |out| world.explain_rate(BRITAIN, rate, out));
    }
}
