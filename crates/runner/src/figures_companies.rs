//! Figures of companies, and of the links that some of them run.

use defs::{CompanyId, Figure, LinkId, Measure};
use sim::Overview;

use crate::figures::Detail;

pub(crate) fn measures(world: &Overview, all: &mut Vec<Measure>) {
    let of_links: [fn(LinkId) -> Measure; 2] = [Measure::LinkEarnings, Measure::LinkCondition];
    for kind in of_links {
        all.extend(world.state().links.level.ids().map(kind));
    }
    let companies = &world.state().companies;
    let open = companies.home.ids().filter(|id| companies.is_open(*id));
    for company in open {
        all.extend([
            Measure::Sites(company),
            Measure::CompanyCash(company),
            Measure::CompanyProfit(company),
            Measure::CompanyTax(company),
            Measure::CompanyWorth(company),
        ]);
        if companies.industry[company].is_some() {
            of_industry(world, company, all);
        }
    }
}

fn of_industry(world: &Overview, company: CompanyId, all: &mut Vec<Measure>) {
    all.extend([Measure::CharterFee(company), Measure::CharterDays(company)]);
    for good in world.goods_offered(company) {
        all.extend([
            Measure::MarketShare(company, good),
            Measure::HeldBack(company, good),
        ]);
    }
}

/// `None` if the measure is about something else.
pub(crate) fn figure(world: &Overview, measure: Measure, detail: Detail) -> Option<Figure> {
    let mut terms = Vec::new();
    let out = (detail == Detail::Terms).then_some(&mut terms);
    let value = match measure {
        Measure::LinkEarnings(link) => world.explain_link_earnings(link, out),
        Measure::LinkCondition(link) => world.explain_link_condition(link, out),
        Measure::Sites(company) => world.explain_sites(company, out),
        Measure::CompanyCash(company) => world.explain_company_cash(company, out),
        Measure::CompanyProfit(company) => world.explain_company_profit(company, out),
        Measure::CompanyTax(company) => world.explain_company_tax(company, out),
        Measure::CompanyWorth(company) => world.explain_company_worth(company, out),
        Measure::MarketShare(company, good) => world.explain_market_share(company, good, out),
        Measure::HeldBack(company, good) => world.explain_held_back(company, good, out),
        Measure::CharterFee(company) => world.explain_charter_fee(company, out),
        Measure::CharterDays(company) => world.explain_charter_days(company, out),
        _ => return None,
    };
    Some(Figure { value, terms })
}
