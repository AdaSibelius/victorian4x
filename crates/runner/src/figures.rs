//! Every number the UI shows, computed by the derivation that explains it (ADR-005).

use std::collections::BTreeMap;

use defs::{Cause, CountryId, Figure, History, Measure, Posting, Term};
use sim::{Overview, World};

use crate::projector::week_of;
use crate::{measures, parallel};

const WEEKS_PER_YEAR: usize = 52;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Detail {
    Terms,
    ValueOnly,
}

/// Every figure, with its terms or without. Each follows from the world alone, so it does not
/// matter which thread works it out.
pub(crate) fn all(world: &World, history: &History, detail: Detail) -> BTreeMap<Measure, Figure> {
    let world = &Overview::new(world);
    // Sorted before there is anything to carry along; the map then only has to line them up.
    let mut measures = measures::all(world);
    measures.sort();
    let figures = parallel::map(&measures, |measure| {
        (*measure, figure(world, history, *measure, detail))
    });
    figures.into_iter().collect()
}

fn figure(world: &Overview, history: &History, measure: Measure, detail: Detail) -> Figure {
    let elsewhere = crate::figures_budget::figure(world, measure, detail);
    let elsewhere = elsewhere.or_else(|| crate::figures_forces::figure(world, measure, detail));
    let elsewhere = elsewhere.or_else(|| crate::figures_diplomacy::figure(world, measure, detail));
    let elsewhere = elsewhere.or_else(|| crate::figures_companies::figure(world, measure, detail));
    let elsewhere = elsewhere.or_else(|| crate::figures_crises::figure(world, measure, detail));
    if let Some(figure) = elsewhere {
        return figure;
    }
    let mut terms = Vec::new();
    let out = (detail == Detail::Terms).then_some(&mut terms);
    let value = match measure {
        Measure::Price(node, good) => world.explain_price(node, good, out),
        Measure::PriceOverNormal(node, good) => world.explain_price_over_normal(node, good, out),
        Measure::Supply(node, good) => world.explain_supply(node, good, out),
        Measure::Demand(node, good) => world.explain_demand(node, good, out),
        Measure::Stock(node, good) => world.explain_stock(node, good, out),
        Measure::NetFlow(node, good) => world.explain_net_flow(node, good, out),
        Measure::BuildingLevel(building) => world.explain_building_level(building, out),
        Measure::Output(building, good) => world.explain_output(building, good, out),
        Measure::Workers(building) => world.explain_workers(building, out),
        Measure::EquipmentCondition(building) => world.explain_equipment_condition(building, out),
        Measure::Progress(project) => world.explain_progress(project, out),
        Measure::Materials(project) => world.explain_materials(project, out),
        Measure::LinkLevel(link) => world.explain_link_level(link, out),
        Measure::LinkCapacity(link) => world.explain_link_capacity(link, out),
        Measure::LinkLoad(link) => world.explain_link_load(link, out),
        Measure::FreightCost(link) => world.explain_freight_cost(link, out),
        Measure::CongestionSurcharge(link) => world.explain_congestion_surcharge(link, out),
        Measure::TransitDays(link) => world.explain_transit_days(link, out),
        Measure::PopSize(pop) => world.explain_pop_size(pop, out),
        Measure::Wealth(pop) => world.explain_wealth(pop, out),
        Measure::StandardOfLiving(pop) => world.explain_standard_of_living(pop, out),
        Measure::Wage(pop) => world.explain_wage(pop, out),
        Measure::Unemployment(pop) => world.explain_unemployment(pop, out),
        Measure::Support(pop, group) => world.explain_support(pop, group, out),
        Measure::RealWage(pop) => world.explain_real_wage(pop, out),
        Measure::UnpaidWork(pop) => world.explain_unpaid_work(pop, out),
        Measure::NodeStandardOfLiving(node) => world.explain_node_standard_of_living(node, out),
        Measure::Population(country) => world.explain_population(country, out),
        Measure::AverageStandardOfLiving(country) => {
            world.explain_average_standard_of_living(country, out)
        }
        Measure::NationalUnemployment(country) => world.explain_national_unemployment(country, out),
        Measure::LivingBy(country, living) => world.explain_living(country, living, out),
        Measure::PriceIndex(country) => world.explain_price_index(country, out),
        Measure::NationalFreightLoad(country) => world.explain_national_freight_load(country, out),
        Measure::Treasury(country) => world.explain_treasury(country, out),
        Measure::WeekNet(country) => world.explain_week_net(country, out),
        Measure::WeekPosted(country, Posting::Tariffs) => {
            world.explain_tariff_revenue(country, out)
        }
        Measure::WeekPosted(country, posting) => world.explain_posting(country, posting, out),
        Measure::TariffRate {
            importer,
            partner,
            good,
        } => world.explain_tariff_rate(importer, partner, good, out),
        Measure::AverageTariff(country, good) => world.explain_average_tariff(country, good, out),
        Measure::Clout(country, group) => world.explain_clout(country, group, out),
        Measure::Approval(country, group) => world.explain_approval(country, group, out),
        Measure::GroupRealWage(country, group) => {
            world.explain_group_real_wage(country, group, out)
        }
        Measure::GroupLiving(country, group) => world.explain_group_living(country, group, out),
        Measure::Unrest(country) => world.explain_unrest(country, out),
        Measure::ResearchPoints(country) => world.explain_research_points(country, out),
        Measure::BranchPoints(country, branch) => world.explain_branch_points(country, branch, out),
        Measure::TechProgress(country, tech) => world.explain_tech_progress(country, tech, out),
        Measure::Bureaucracy(country) => world.explain_bureaucracy(country, out),
        Measure::YearNet(country) => {
            terms = net_of_year(world, history, country);
            total(&terms)
        }
        Measure::YearPosted(country, posting) => {
            terms = quarters(world, history, country, posting);
            total(&terms)
        }
        Measure::Debt(_)
        | Measure::DebtYears(_)
        | Measure::Reserve(_)
        | Measure::InterestAsked(_)
        | Measure::Bonds { .. }
        | Measure::BondInterest { .. }
        | Measure::BondCost { .. }
        | Measure::Money(_)
        | Measure::Notes(_)
        | Measure::NotesShare(_)
        | Measure::PricesPaid(_)
        | Measure::PricesWanted(_)
        | Measure::Rate(..) => unreachable!("handled by figures_budget::figure"),
        Measure::LinkEarnings(_)
        | Measure::LinkCondition(_)
        | Measure::Sites(_)
        | Measure::CompanyCash(_)
        | Measure::CompanyProfit(_)
        | Measure::CompanyTax(_)
        | Measure::CompanyWorth(_)
        | Measure::MarketShare(..)
        | Measure::HeldBack(..)
        | Measure::CharterFee(_)
        | Measure::CharterDays(_) => unreachable!("handled by figures_companies::figure"),
        Measure::Standing(_) | Measure::Crisis(_) | Measure::Stake { .. } => {
            unreachable!("handled by figures_crises::figure")
        }
        Measure::YardWork(_)
        | Measure::DesignStat(..)
        | Measure::Readiness(_)
        | Measure::NationalReadiness(_)
        | Measure::Upkeep(..)
        | Measure::Stores(..)
        | Measure::Range(_) => unreachable!("handled by figures_forces::figure"),
        Measure::Power(_)
        | Measure::Strength(_)
        | Measure::Relations(..)
        | Measure::NationalPower(_)
        | Measure::PactAcceptance { .. }
        | Measure::BlocWish { .. }
        | Measure::Threat { .. }
        | Measure::Submission { .. }
        | Measure::DemandCost { .. }
        | Measure::TreatyDays(_)
        | Measure::PlayDays(_)
        | Measure::WarScore { .. }
        | Measure::PeaceAcceptance { .. }
        | Measure::OfferAcceptance { .. }
        | Measure::FrontPosition(_)
        | Measure::FrontAdvance(_)
        | Measure::FrontAttack { .. }
        | Measure::FrontDefense { .. }
        | Measure::Blockade(_)
        | Measure::ColonyProgress(_)
        | Measure::ColonyGrowth(_) => unreachable!("handled by figures_diplomacy::figure"),
    };
    Figure { value, terms }
}

fn net_of_year(world: &Overview, history: &History, country: CountryId) -> Vec<Term> {
    let postings = Posting::ALL.into_iter();
    postings
        .map(|posting| {
            let year = quarters(world, history, country, posting);
            term(posting.cause(), total(&year))
        })
        .collect()
}

/// The last 52 weeks of one line of the treasury, this one included, oldest quarter first.
fn quarters(
    world: &Overview,
    history: &History,
    country: CountryId,
    posting: Posting,
) -> Vec<Term> {
    let this_week = world.explain_posting(country, posting, None);
    let (today, now) = (world.state().date, week_of(world));
    let posted = Measure::WeekPosted(country, posting);
    let before = history.weeks().rev().filter(|week| week.number < now);
    let weeks = before.map(|week| (week.ends, week.value(posted).unwrap_or(0.0)));
    let weeks: Vec<_> = std::iter::once((today, this_week))
        .chain(weeks)
        .take(WEEKS_PER_YEAR)
        .collect();
    let quarters = weeks.chunks(History::WEEKS_PER_QUARTER).rev();
    quarters
        .map(|quarter| {
            let pounds = quarter.iter().map(|(_, pounds)| pounds).sum();
            term(Cause::QuarterTo(quarter[0].0), pounds)
        })
        .collect()
}

fn term(cause: Cause, amount: f64) -> Term {
    Term {
        cause,
        factor: None,
        amount,
    }
}

fn total(terms: &[Term]) -> f64 {
    terms.iter().map(|term| term.amount).sum()
}
