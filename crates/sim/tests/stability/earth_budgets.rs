//! What states on Earth take in and regularly spend in a week at the start: what the scenario says
//! (`scripts/earth/budgets_1836.csv`) against what the first year brings (issue #89, ADR-094).

use defs::{CountryId, Posting, WeeklyBudget};
use sim::World;

/// How far a figure may be off, since both move with every change of the balance. Beyond it, measure
/// again as `scripts/earth/budgets.py` says.
const LEEWAY: f64 = 0.2;
const WEEKS_PER_YEAR: f64 = 52.0;

/// The postings of every country during the first year.
pub struct Budgets {
    weeks: f64,
    total: Vec<WeeklyBudget>,
}

impl Budgets {
    pub fn new(world: &World) -> Self {
        let nothing = WeeklyBudget {
            revenue: 0.0,
            regular_spending: 0.0,
        };
        Self {
            weeks: 0.0,
            total: vec![nothing; world.defs().scenario.countries.len()],
        }
    }

    pub fn day_passed(&mut self, world: &World) {
        let state = world.state();
        // The day before the next week begins, when everything of this one is posted. In the first one
        // nobody is paid yet.
        let day = state.days_elapsed;
        if day % 7 != 6 || day == 6 || self.weeks >= WEEKS_PER_YEAR - 1.0 {
            return;
        }
        self.weeks += 1.0;
        for (total, ledger) in self.total.iter_mut().zip(state.countries.ledger.iter()) {
            let sum = |wanted: fn(Posting) -> bool, sign: f64| -> f64 {
                let postings = Posting::ALL.into_iter().filter(|posting| wanted(*posting));
                let pounds = postings.map(|posting| sign * ledger.posted[posting as usize]);
                pounds.filter(|pounds| *pounds > 0.0).sum()
            };
            total.revenue += sum(Posting::is_lasting, 1.0);
            total.regular_spending += sum(Posting::is_regular, -1.0);
        }
    }

    /// What a state takes in during a year at this pace.
    pub fn yearly_revenue(&self, country: CountryId) -> f64 {
        self.total[country.0 as usize].revenue / self.weeks * WEEKS_PER_YEAR
    }

    pub fn assert_starting_budgets(&self, world: &World, seed: u64) {
        let mut missed = Vec::new();
        for (country, total) in world.defs().scenario.countries.iter().zip(&self.total) {
            let key = &country.key;
            let [revenue, spending] =
                [total.revenue, total.regular_spending].map(|pounds| pounds / self.weeks);
            println!("seed {seed} {key:22}: takes in {revenue:.0} a week and spends {spending:.0}");
            let Some(start) = country.weekly else {
                missed.push(format!("{key} has none"));
                continue;
            };
            for (what, said, found) in [
                ("revenue", start.revenue, revenue),
                ("spending", start.regular_spending, spending),
            ] {
                if (said - found).abs() > LEEWAY * found {
                    missed.push(format!("{key}: {what} of {said:.0}, not {found:.0}"));
                }
            }
        }
        assert!(
            missed.is_empty(),
            "seed {seed}: weekly budgets on 1 January 1836: {missed:#?}"
        );
    }
}
