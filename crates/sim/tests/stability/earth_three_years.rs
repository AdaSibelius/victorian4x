//! The operator's targets for debts on Earth from 1836 to 1838 (issue #89, ADR-094). They are for the
//! average of 20 seeds with nobody played, which fits no stage of the gate and was measured by hand.
//! Seeds differ by less than a tenth of a year of revenue, so one of them keeps watch here.

use defs::{CountryId, Date};
use sim::World;

use crate::budgets::budget_targets::{money, Sums};

/// The most years of revenue that they may owe.
const MOST_DEBT: [(&str, f64); 5] = [
    ("britain", 1.7),
    ("france", 1.0),
    ("prussia", 1.0),
    ("spain", 3.0),
    ("netherlands", 3.0),
];
/// Share of revenue.
const MOST_INTEREST: f64 = 0.12;

pub struct ThreeYears {
    sums: [(CountryId, Sums); MOST_DEBT.len()],
}

impl ThreeYears {
    pub fn new(world: &World) -> Self {
        let countries = &world.defs().scenario.countries;
        let sums = MOST_DEBT.map(|(key, _)| {
            let found = countries.ids().find(|id| countries[*id].key == key);
            (found.expect(key), Sums::default())
        });
        Self { sums }
    }

    pub fn day_passed(&mut self, world: &World) {
        // The day before the next week begins, when everything of this one is posted.
        if world.state().days_elapsed % 7 != 6 {
            return;
        }
        let money = money(world.state());
        for (country, sums) in &mut self.sums {
            sums.add_week(world, *country, money);
        }
    }

    /// Nothing for a shorter campaign.
    pub fn assert_targets(&self, world: &World, seed: u64) {
        if world.state().date < Date::new(1839, 1, 1).expect("New Year's Day") {
            return;
        }
        let mut missed = Vec::new();
        for ((key, most), (_, sums)) in MOST_DEBT.iter().zip(&self.sums) {
            let [_, debt, interest, _] = sums.figures();
            let found =
                format!("{key}: {debt:.2} years of revenue owed, {interest:.3} of it for interest");
            println!("seed {seed} {found}");
            if debt > *most || interest > MOST_INTEREST {
                missed.push(found);
            }
        }
        assert!(
            missed.is_empty(),
            "seed {seed}, 1836 to 1838: {}",
            missed.join("; ")
        );
    }
}
