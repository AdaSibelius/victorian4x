//! Every number the UI shows, computed by the derivation that explains it (ADR-005).

use std::collections::BTreeMap;

use defs::{Cause, CountryId, Figure, History, Measure, Posting, TechBranch, Term};
use sim::World;

use crate::projector::week_of;

const WEEKS_PER_YEAR: usize = 52;
const WEEKS_PER_QUARTER: usize = 13;

pub(crate) fn all(world: &World, history: &History) -> BTreeMap<Measure, Figure> {
    let measures = measures(world).into_iter();
    measures
        .map(|measure| (measure, figure(world, history, measure)))
        .collect()
}

/// What there is to measure in this world.
fn measures(world: &World) -> Vec<Measure> {
    let (state, defs) = (world.state(), world.defs());
    let mut all = Vec::new();
    for node in state.nodes.owner.ids() {
        all.push(Measure::NodeStandardOfLiving(node));
        for good in defs.goods.ids() {
            all.extend([
                Measure::Price(node, good),
                Measure::PriceOverBase(node, good),
                Measure::Supply(node, good),
                Measure::Demand(node, good),
                Measure::Stock(node, good),
                Measure::NetFlow(node, good),
            ]);
        }
        for project in &state.nodes.projects[node] {
            all.extend([
                Measure::Progress(project.id),
                Measure::Materials(project.id),
            ]);
        }
    }
    for building in state.buildings.node.ids() {
        all.extend([
            Measure::BuildingLevel(building),
            Measure::Workers(building),
            Measure::EquipmentCondition(building),
        ]);
        let method = &defs.methods[state.buildings.method[building]];
        let made = method.outputs.iter();
        all.extend(made.map(|output| Measure::Output(building, output.good)));
    }
    for link in state.links.level.ids() {
        all.extend([
            Measure::LinkLevel(link),
            Measure::LinkCapacity(link),
            Measure::LinkLoad(link),
            Measure::FreightCost(link),
            Measure::CongestionSurcharge(link),
            Measure::TransitDays(link),
        ]);
    }
    for pop in state.pops.node.ids() {
        all.extend([
            Measure::PopSize(pop),
            Measure::Wealth(pop),
            Measure::StandardOfLiving(pop),
            Measure::Wage(pop),
            Measure::Unemployment(pop),
            Measure::RealWage(pop),
        ]);
        let profession = state.pops.profession[pop];
        let groups = defs.interest_groups.ids().filter(|group| {
            let mut support = defs.interest_groups[*group].support.iter();
            support.any(|support| support.profession == profession)
        });
        all.extend(groups.map(|group| Measure::Support(pop, group)));
    }
    for country in state.countries.treasury.ids() {
        national(world, country, &mut all);
    }
    crate::figures_forces::measures(world, &mut all);
    crate::figures_diplomacy::measures(world, &mut all);
    all
}

fn national(world: &World, country: CountryId, all: &mut Vec<Measure>) {
    all.extend([
        Measure::Population(country),
        Measure::AverageStandardOfLiving(country),
        Measure::NationalUnemployment(country),
        Measure::PriceIndex(country),
        Measure::NationalFreightLoad(country),
        Measure::Treasury(country),
        Measure::WeekNet(country),
        Measure::YearNet(country),
        Measure::Debt(country),
        Measure::CreditLimit(country),
        Measure::CreditLeft(country),
        Measure::IncomeTax(country),
        Measure::Unrest(country),
        Measure::ResearchPoints(country),
        Measure::Bureaucracy(country),
    ]);
    for branch in TechBranch::ALL {
        all.push(Measure::BranchPoints(country, branch));
    }
    for tech in world.defs().techs.ids() {
        all.push(Measure::TechProgress(country, tech));
    }
    for group in world.defs().interest_groups.ids() {
        all.extend([
            Measure::Clout(country, group),
            Measure::Approval(country, group),
            Measure::GroupRealWage(country, group),
            Measure::GroupLiving(country, group),
        ]);
    }
    for good in world.defs().goods.ids() {
        all.push(Measure::AverageTariff(country, good));
    }
    for posting in Posting::ALL {
        all.extend([
            Measure::WeekPosted(country, posting),
            Measure::YearPosted(country, posting),
        ]);
    }
    let partners = world.state().countries.treasury.ids();
    for partner in partners.filter(|partner| *partner != country) {
        let goods = world.defs().goods.ids();
        all.extend(goods.map(|good| Measure::TariffRate {
            importer: country,
            partner,
            good,
        }));
    }
}

fn figure(world: &World, history: &History, measure: Measure) -> Figure {
    let elsewhere = crate::figures_forces::figure(world, measure);
    let elsewhere = elsewhere.or_else(|| crate::figures_diplomacy::figure(world, measure));
    if let Some(figure) = elsewhere {
        return figure;
    }
    let mut terms = Vec::new();
    let out = Some(&mut terms);
    let value = match measure {
        Measure::Price(node, good) => world.explain_price(node, good, out),
        Measure::PriceOverBase(node, good) => world.explain_price_over_base(node, good, out),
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
        Measure::NodeStandardOfLiving(node) => world.explain_node_standard_of_living(node, out),
        Measure::Population(country) => world.explain_population(country, out),
        Measure::AverageStandardOfLiving(country) => {
            world.explain_average_standard_of_living(country, out)
        }
        Measure::NationalUnemployment(country) => world.explain_national_unemployment(country, out),
        Measure::PriceIndex(country) => world.explain_price_index(country, out),
        Measure::NationalFreightLoad(country) => world.explain_national_freight_load(country, out),
        Measure::Treasury(country) => world.explain_treasury(country, out),
        Measure::WeekNet(country) => world.explain_week_net(country, out),
        Measure::WeekPosted(country, Posting::Tariffs) => {
            world.explain_tariff_revenue(country, out)
        }
        Measure::WeekPosted(country, posting) => world.explain_posting(country, posting, out),
        Measure::Debt(country) => world.explain_debt(country, out),
        Measure::CreditLimit(_) => world.explain_credit_limit(out),
        Measure::CreditLeft(country) => world.explain_credit_left(country, out),
        Measure::IncomeTax(country) => world.explain_income_tax(country, out),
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

fn net_of_year(world: &World, history: &History, country: CountryId) -> Vec<Term> {
    let postings = Posting::ALL.into_iter();
    postings
        .map(|posting| {
            let year = quarters(world, history, country, posting);
            term(posting.cause(), total(&year))
        })
        .collect()
}

/// The last 52 weeks of one line of the treasury, this one included, oldest quarter first.
fn quarters(world: &World, history: &History, country: CountryId, posting: Posting) -> Vec<Term> {
    let this_week = world.explain_posting(country, posting, None);
    let (today, now) = (world.state().date, week_of(world));
    let posted = Measure::WeekPosted(country, posting);
    let before = history.weeks().rev().filter(|week| week.number < now);
    let weeks = before.map(|week| (week.ends, week.value(posted).unwrap_or(0.0)));
    let weeks: Vec<_> = std::iter::once((today, this_week))
        .chain(weeks)
        .take(WEEKS_PER_YEAR)
        .collect();
    let quarters = weeks.chunks(WEEKS_PER_QUARTER).rev();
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
