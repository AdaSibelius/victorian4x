//! What countries on Earth owe on the first day: a tenth of their historical debt, in years of the
//! revenue that they really take in (issue #86, ADR-092).

use sim::World;

use crate::earth_budgets::Budgets;

/// A tenth of debt over yearly revenue, both from Fenn (`scripts/earth/sources/debts_1836.csv`). In
/// pounds, francs, florins, or dollars, as he has them.
const TENTHS: [(&str, f64); 14] = [
    ("britain", 78.84 / 52.90),
    ("france", 479.7 / 1076.4),
    ("prussia", 2.9 / 8.0),
    ("austria", 7.8 / 14.25),
    ("russia", 5.0 / 16.0),
    ("spain", 20.2 / 5.7),
    ("portugal", 1.865 / 2.091),
    ("netherlands", 110.0 / 43.0),
    ("two_sicilies", 2.0 / 3.3),
    ("denmark", 1.0 / 1.5),
    ("mexico", 10.24 / 12.5),
    ("brazil", 0.7486 / 2.5),
    ("peru_bolivia", 2.5 / 5.0),
    ("chile", 0.6 / 0.32),
];
/// How far a debt may be off, since revenue moves with every change of the balance. Beyond it,
/// measure again and change `REVENUE` in `scripts/earth/debts.py`.
const LEEWAY: f64 = 0.2;

pub fn assert_debts(world: &World, budgets: &Budgets, seed: u64) {
    let countries = &world.defs().scenario.countries;
    let mut missed = Vec::new();
    for id in countries.ids() {
        let country = &countries[id];
        let owed: f64 = country.debts.iter().map(|(_, pounds)| pounds).sum();
        let tenth = TENTHS.iter().find(|(key, _)| *key == country.key);
        let wanted = tenth.map_or(0.0, |(_, years)| *years);
        let yearly = budgets.yearly_revenue(id);
        let years = owed / yearly;
        if wanted > 0.0 {
            let key = &country.key;
            println!(
                "seed {seed} {key:14}: {yearly:.0} a year, owes {years:.2} years of {wanted:.2}"
            );
        }
        if (years - wanted).abs() > LEEWAY * wanted {
            missed.push(format!("{}: {years:.2}, not {wanted:.2}", country.key));
        }
    }
    assert!(
        missed.is_empty(),
        "seed {seed}: years of revenue owed on 1 January 1836: {missed:#?}"
    );
}
