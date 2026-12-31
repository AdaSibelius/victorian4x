//! F2: companies, what they earn, and how much of a market they have.

mod groups;

use defs::{CompanyId, Measure};

use super::listing::{gather, Columns, GroupOf, Listing};
use super::table::{widths, Cell, Column};
use crate::facts::Facts;
use crate::selection::Subject;
use crate::shell::{CompaniesBy, OpenCompanies, Scope, ShellState};
use crate::ui::orders;

const ALL: [Column<CompanyId>; 9] = [
    company(192.0),
    INDUSTRY,
    SITES,
    CASH,
    PROFIT,
    TAX,
    MARKET_SHARE,
    HELD_BACK,
    CHARTER,
];
const OF_INDUSTRY: [Column<CompanyId>; 8] = [
    company(230.0),
    SITES,
    CASH,
    PROFIT,
    TAX,
    MARKET_SHARE,
    HELD_BACK,
    CHARTER,
];

const fn company(width: f32) -> Column<CompanyId> {
    Column::new(
        "Company",
        width,
        Cell::Name(|facts, id| Some((facts.company(*id), Subject::Company(*id)))),
    )
}
const INDUSTRY: Column<CompanyId> = Column::new(
    "Industry",
    102.0,
    Cell::Text(|facts, id| {
        let industry = facts.snapshot.companies[*id].industry;
        facts.industry(industry).to_owned()
    }),
);
const SITES: Column<CompanyId> = Column::new(
    "Sites",
    widths::SITES,
    Cell::Number(|_, id| Some(Measure::Sites(*id))),
);
const CASH: Column<CompanyId> = Column::new(
    "Cash",
    widths::CASH,
    Cell::Number(|_, id| Some(Measure::CompanyCash(*id))),
);
const PROFIT: Column<CompanyId> = Column::new(
    "Profit",
    widths::PROFIT,
    Cell::Number(|_, id| Some(Measure::CompanyProfit(*id))),
);
const TAX: Column<CompanyId> = Column::new(
    "Tax",
    50.0,
    Cell::Number(|_, id| Some(Measure::CompanyTax(*id))),
);
const MARKET_SHARE: Column<CompanyId> = Column::new(
    "Market share",
    90.0,
    Cell::Number(|facts, id| {
        let good = facts.snapshot.companies[*id].main_good?;
        Some(Measure::MarketShare(*id, good))
    }),
);
const HELD_BACK: Column<CompanyId> = Column::new(
    "Held back",
    72.0,
    Cell::Number(|facts, id| {
        let good = facts.snapshot.companies[*id].main_good?;
        Some(Measure::HeldBack(*id, good))
    }),
);
const CHARTER: Column<CompanyId> = Column::new(
    "Charter",
    112.0,
    Cell::Control(|ui, view, id| orders::charter(ui, view, *id)),
);

pub struct Companies;

impl Listing for Companies {
    type Row = CompanyId;
    type By = CompaniesBy;
    type Open = OpenCompanies;
    type Details = CompanyId;

    const NAME: &'static str = "companies";
    const OPTIONS: &'static [(CompaniesBy, &'static str)] = &[
        (CompaniesBy::Industry, "Industry"),
        (CompaniesBy::Nothing, "Nothing"),
    ];
    const NOTHING: CompaniesBy = CompaniesBy::Nothing;

    fn by(shell: &mut ShellState) -> &mut CompaniesBy {
        shell.groups.companies_by(shell.scope)
    }

    fn rows(facts: Facts<'_>, scope: Scope) -> impl Iterator<Item = CompanyId> {
        let companies = &facts.snapshot.companies;
        let open = companies.ids().filter(|id| companies[*id].is_open);
        open.filter(move |id| scope == Scope::World || facts.is_our_company(*id))
    }

    fn group_of(facts: Facts<'_>, by: CompaniesBy, id: &CompanyId) -> Option<OpenCompanies> {
        let industry = facts.snapshot.companies[*id].industry;
        (by == CompaniesBy::Industry).then_some(OpenCompanies(industry))
    }

    fn groups(facts: Facts<'_>, scope: Scope, by: CompaniesBy) -> Vec<GroupOf<Self>> {
        gather::<Self>(facts, scope, by, |open, ids| {
            groups::sum_up(facts, open, ids)
        })
    }

    fn subject(id: &CompanyId) -> Subject {
        Subject::Company(*id)
    }

    fn group_about(
        facts: Facts<'_>,
        scope: Scope,
        by: CompaniesBy,
        chosen: Subject,
    ) -> Option<OpenCompanies> {
        let Subject::Company(id) = chosen else {
            return None;
        };
        let is_listed = scope == Scope::World || facts.is_our_company(id);
        Self::group_of(facts, by, &id).filter(|_| is_listed)
    }

    fn columns(open: Option<OpenCompanies>) -> Columns<CompanyId> {
        match open {
            Some(_) => ("companies_of_industry", &OF_INDUSTRY),
            None => ("companies", &ALL),
        }
    }

    fn group_columns(_: CompaniesBy) -> Columns<GroupOf<Self>> {
        ("industries", &groups::BY_INDUSTRY)
    }

    fn all_groups(_: CompaniesBy) -> &'static str {
        "All industries"
    }

    fn title(facts: Facts<'_>, OpenCompanies(industry): OpenCompanies) -> String {
        facts.industry(industry).to_owned()
    }

    fn note(facts: Facts<'_>, _: OpenCompanies, ids: &[CompanyId]) -> String {
        groups::extent(facts, ids)
    }
}
