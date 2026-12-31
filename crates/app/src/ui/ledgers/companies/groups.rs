//! All companies of an industry as one row.

use std::collections::BTreeSet;

use defs::{CompanyId, Measure};

use crate::facts::numbers::amount;
use crate::facts::Facts;
use crate::selection::Subject;
use crate::shell::OpenCompanies;
use crate::ui::ledgers::grouped::{ends, Group};
use crate::ui::ledgers::table::{Cell, Column, Extent};

/// Beside its companies, an industry names the one with the highest profit.
type Industry = Group<OpenCompanies, CompanyId>;

pub const BY_INDUSTRY: [Column<Industry>; 7] = [
    Industry::title("Industry", 135.0),
    Industry::extent("Companies", 190.0),
    Column::new(
        "Most profitable",
        206.0,
        Cell::Name(|facts, group| {
            let id = group.details;
            Some((facts.company(id), Subject::Company(id)))
        }),
    ),
    Column::new(
        "Profit",
        64.0,
        Cell::Number(|_, group| Some(Measure::CompanyProfit(group.details))),
    ),
    Column::new(
        "Cash",
        72.0,
        Cell::Number(|_, group| Some(Measure::CompanyCash(group.details))),
    ),
    Column::new(
        "Sites",
        46.0,
        Cell::Number(|_, group| Some(Measure::Sites(group.details))),
    ),
    Column::new(
        "Market share",
        92.0,
        Cell::Number(|facts, group| {
            let id = group.details;
            let good = facts.snapshot.companies[id].main_good?;
            Some(Measure::MarketShare(id, good))
        }),
    ),
];

pub fn sum_up(facts: Facts<'_>, open: OpenCompanies, ids: &[CompanyId]) -> Industry {
    let [_, most] = ends(ids, |id| facts.value(Measure::CompanyProfit(*id)));
    Group {
        title: facts.industry(open.0).to_owned(),
        extent: Extent {
            text: extent(facts, ids),
            amount: ids.len() as f64,
        },
        opens: Some(open),
        details: most,
    }
}

pub fn extent(facts: Facts<'_>, ids: &[CompanyId]) -> String {
    let companies = amount(ids.len(), ["company", "companies"]);
    let homes = ids.iter().map(|id| facts.snapshot.companies[*id].country);
    let homes = homes.collect::<BTreeSet<_>>().len();
    format!("{companies} in {}", amount(homes, ["country", "countries"]))
}
