//! What countries on Earth owe on the first day: a tenth of their historical debt, in years of the
//! revenue that they really take in (issue #86, ADR-092).

use defs::Posting;
use sim::World;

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
const WEEKS_PER_YEAR: f64 = 52.0;

/// What every country takes in during the first year.
pub struct Revenues {
    weeks: f64,
    pounds: Vec<f64>,
}

impl Revenues {
    pub fn new(world: &World) -> Self {
        Self {
            weeks: 0.0,
            pounds: vec![0.0; world.defs().scenario.countries.len()],
        }
    }

    pub fn day_passed(&mut self, world: &World) {
        let state = world.state();
        // The day before the next week begins, when everything of this one is posted.
        if state.days_elapsed % 7 != 6 || self.weeks >= WEEKS_PER_YEAR {
            return;
        }
        self.weeks += 1.0;
        for (pounds, ledger) in self.pounds.iter_mut().zip(state.countries.ledger.iter()) {
            let lasting = Posting::ALL.into_iter().filter(|p| p.is_lasting());
            let posted = lasting.map(|posting| ledger.posted[posting as usize]);
            *pounds += posted.filter(|pounds| *pounds > 0.0).sum::<f64>();
        }
    }

    pub fn assert_debts(&self, world: &World, seed: u64) {
        let countries = &world.defs().scenario.countries;
        let mut missed = Vec::new();
        for (country, pounds) in countries.iter().zip(&self.pounds) {
            let owed: f64 = country.debts.iter().map(|(_, pounds)| pounds).sum();
            let tenth = TENTHS.iter().find(|(key, _)| *key == country.key);
            let wanted = tenth.map_or(0.0, |(_, years)| *years);
            let yearly = pounds / self.weeks * WEEKS_PER_YEAR;
            let years = owed / yearly;
            if wanted > 0.0 {
                let key = &country.key;
                println!("seed {seed} {key:14}: {yearly:.0} a year, owes {years:.2} years of {wanted:.2}");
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
}
