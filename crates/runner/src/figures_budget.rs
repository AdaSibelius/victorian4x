//! Figures of what a country decided to tax and spend, of its bonds, and of its bank.

use defs::{Figure, Measure, Rate};
use sim::Overview;

use crate::figures::Detail;

pub(crate) fn measures(world: &Overview, all: &mut Vec<Measure>) {
    let countries = &world.state().countries;
    for country in countries.treasury.ids() {
        all.extend([
            Measure::Debt(country),
            Measure::DebtYears(country),
            Measure::Reserve(country),
            Measure::InterestAsked(country),
            Measure::Money(country),
            Measure::Notes(country),
            Measure::NotesShare(country),
            Measure::PricesPaid(country),
            Measure::PricesWanted(country),
        ]);
        all.extend(Rate::ALL.map(|rate| Measure::Rate(country, rate)));
        for &lender in countries.debt[country].loans.keys() {
            all.extend([
                Measure::Bonds { country, lender },
                Measure::BondInterest { country, lender },
                Measure::BondCost { country, lender },
            ]);
        }
    }
}

/// `None` if the measure is about something else.
pub(crate) fn figure(world: &Overview, measure: Measure, detail: Detail) -> Option<Figure> {
    let mut terms = Vec::new();
    let out = (detail == Detail::Terms).then_some(&mut terms);
    let value = match measure {
        Measure::Debt(country) => world.explain_debt(country, out),
        Measure::DebtYears(country) => world.explain_debt_years(country, out),
        Measure::Reserve(country) => world.explain_reserve(country, out),
        Measure::InterestAsked(country) => world.explain_interest_asked(country, out),
        Measure::Bonds { country, lender } => world.explain_bonds(country, lender, out),
        Measure::BondInterest { country, lender } => {
            world.explain_bond_interest(country, lender, out)
        }
        Measure::BondCost { country, lender } => world.explain_bond_cost(country, lender, out),
        Measure::Money(country) => world.explain_money(country, out),
        Measure::Notes(country) => world.explain_notes(country, out),
        Measure::NotesShare(country) => world.explain_notes_share(country, out),
        Measure::PricesPaid(country) => world.explain_prices_paid(country, out),
        Measure::PricesWanted(country) => world.explain_prices_wanted(country, out),
        Measure::Rate(country, rate) => world.explain_rate(country, rate, out),
        _ => return None,
    };
    Some(Figure { value, terms })
}
