//! F8: the budget of the state, line by line, its bonds, and its tariffs.

use defs::{CountryId, GoodId, Measure, Posting};

use super::budget_panel;
use super::table::{self, Cell, Column};
use crate::facts::names::posting_name;
use crate::facts::Facts;
use crate::selection::Subject;
use crate::ui::rates;
use crate::ui::view::View;

/// What comes in, then what goes out.
const LINES: [Posting; Posting::ALL.len()] = [
    Posting::IncomeTax,
    Posting::LandTax,
    Posting::ComfortExcise,
    Posting::NecessityExcise,
    Posting::PortDues,
    Posting::Tariffs,
    Posting::ProfitTax,
    Posting::StateDividends,
    Posting::CharterFees,
    Posting::BankProfit,
    Posting::Reparations,
    Posting::OfficialPay,
    Posting::Schools,
    Posting::SoldierPay,
    Posting::PoorRelief,
    Posting::PublicWages,
    Posting::PublicPurchases,
    Posting::Subsidies,
    Posting::Interest,
    Posting::BuilderPay,
    Posting::ConstructionMaterials,
    Posting::StartupCapital,
    Posting::Borrowing,
    Posting::Repayment,
];

/// `None` is the bottom line.
#[derive(Clone, Copy)]
struct Line(Option<Posting>);

const LEDGER: [Column<Line>; 3] = [
    Column::new(
        "Income and spending",
        180.0,
        Cell::Text(|_, line| line.0.map_or("Net", posting_name).to_owned()),
    ),
    Column::new(
        "This week",
        100.0,
        Cell::Number(|facts, line| {
            let country = facts.player()?;
            Some(match line.0 {
                Some(posting) => Measure::WeekPosted(country, posting),
                None => Measure::WeekNet(country),
            })
        }),
    ),
    Column::new(
        "52 weeks",
        110.0,
        Cell::Number(|facts, line| {
            let country = facts.player()?;
            Some(match line.0 {
                Some(posting) => Measure::YearPosted(country, posting),
                None => Measure::YearNet(country),
            })
        }),
    ),
];

#[derive(Clone, Copy)]
struct Tariff {
    partner: CountryId,
    good: GoodId,
}

const TARIFFS: [Column<Tariff>; 4] = [
    Column::new(
        "Imports of",
        120.0,
        Cell::Name(|facts, row| {
            let good = Subject::Good(row.good);
            Some((facts.subject(good), good))
        }),
    ),
    Column::new(
        "From",
        100.0,
        Cell::Name(|facts, row| {
            let partner = Subject::Country(row.partner);
            Some((facts.subject(partner), partner))
        }),
    ),
    Column::new("Tariff", 70.0, Cell::Number(rate_of)),
    Column::new(
        "Change to",
        90.0,
        Cell::Control(|ui, view, row| rates::tariff(ui, view, row.partner, row.good)),
    ),
];

fn rate_of(facts: Facts<'_>, row: &Tariff) -> Option<Measure> {
    Some(Measure::TariffRate {
        importer: facts.player()?,
        partner: row.partner,
        good: row.good,
    })
}

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    let Some(country) = view.facts.player() else {
        crate::ui::nobody_governs(ui);
        return;
    };
    // Three tables, of which none has any use for a view of a few rows.
    let page = egui::ScrollArea::vertical().id_salt("treasury");
    page.auto_shrink(false).show(ui, |ui| {
        balance(ui, view, country);
        budget_panel::decisions(ui, view, country);
        ui.separator();
        ledger(ui, view);
        ui.separator();
        budget_panel::bonds(ui, view, country);
        ui.separator();
        tariffs(ui, view, country);
    });
}

fn balance(ui: &mut egui::Ui, view: &mut View<'_>, country: CountryId) {
    let state = [
        ("Treasury", Measure::Treasury(country)),
        ("Reserve", Measure::Reserve(country)),
        ("Debt", Measure::Debt(country)),
        ("In years of revenue", Measure::DebtYears(country)),
    ];
    ui.horizontal(|ui| {
        super::numbers(ui, view, &state);
        budget_panel::bankruptcy(ui, view, country);
    });
    let bank = [
        ("Notes of the bank", Measure::Notes(country)),
        ("Of all money", Measure::NotesShare(country)),
        ("Prices against base", Measure::PricesPaid(country)),
        ("Wanted by the bank", Measure::PricesWanted(country)),
    ];
    super::numbers(ui, view, &bank);
}

fn ledger(ui: &mut egui::Ui, view: &mut View<'_>) {
    let lines = LINES.into_iter().map(Some).chain([None]);
    let rows: Vec<_> = lines.map(Line).collect();
    table::in_full(ui, rows.len(), |ui| {
        // All lines are about the same country, so none of them stands for it.
        table::show(ui, view, "ledger", &LEDGER, |_| None, rows);
    });
}

fn tariffs(ui: &mut egui::Ui, view: &mut View<'_>, country: CountryId) {
    ui.strong("Tariffs");
    let countries = view.facts.defs.scenario.countries.ids();
    let partners = countries.filter(|partner| *partner != country);
    let goods = &view.facts.defs.goods;
    let rows: Vec<_> = partners
        .flat_map(|partner| goods.ids().map(move |good| Tariff { partner, good }))
        .collect();
    let subject = |row: &Tariff| Some(Subject::Good(row.good));
    table::in_full(ui, rows.len(), |ui| {
        table::show(ui, view, "tariffs", &TARIFFS, subject, rows);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ledger_has_a_line_for_everything_that_changes_a_treasury() {
        for posting in Posting::ALL {
            assert!(LINES.contains(&posting), "{posting:?}");
        }
    }
}
