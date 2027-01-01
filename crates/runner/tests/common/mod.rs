//! The figures that a snapshot takes from an index, worked out the old way: each by a search of the
//! whole world.

use defs::{CountryId, Figure, Measure, Snapshot, Term};
use sim::World;

/// `None` for figures that a snapshot works out in this way as well.
pub fn searched(world: &World, measure: Measure) -> Option<Figure<'static>> {
    let mut terms: Vec<Term> = Vec::new();
    let out = Some(&mut terms);
    let value = match measure {
        Measure::Stock(node, good) => world.explain_stock(node, good, out),
        Measure::NetFlow(node, good) => world.explain_net_flow(node, good, out),
        Measure::LinkLoad(link) => world.explain_link_load(link, out),
        Measure::NodeStandardOfLiving(node) => world.explain_node_standard_of_living(node, out),
        Measure::Unemployment(pop) => world.explain_unemployment(pop, out),
        Measure::NationalUnemployment(country) => world.explain_national_unemployment(country, out),
        Measure::LivingBy(country, living) => world.explain_living(country, living, out),
        Measure::GroupRealWage(country, group) => {
            world.explain_group_real_wage(country, group, out)
        }
        Measure::GroupLiving(country, group) => world.explain_group_living(country, group, out),
        Measure::WeekPosted(country, posting) => world.explain_posting(country, posting, out),
        Measure::TariffRate {
            importer,
            partner,
            good,
        } => world.explain_tariff_rate(importer, partner, good, out),
        Measure::AverageTariff(country, good) => world.explain_average_tariff(country, good, out),
        Measure::MarketShare(company, good) => world.explain_market_share(company, good, out),
        Measure::HeldBack(company, good) => world.explain_held_back(company, good, out),
        Measure::PactAcceptance {
            country,
            partner,
            pact,
        } => world.explain_treaty_acceptance(country, partner, pact, out),
        Measure::BlocWish {
            country,
            partner,
            pact,
        } => world.explain_bloc_wish(country, partner, pact, out),
        Measure::Threat { country, target } => world.explain_threat(country, target, out),
        Measure::Submission { country, target } => {
            world.explain_submission(country, target, &defs::Demands::default(), out)
        }
        Measure::DemandCost {
            country,
            target,
            demand,
        } => world.explain_demand_cost(country, target, demand, out),
        _ => return None,
    };
    let terms = terms.into();
    Some(Figure { value, terms })
}

/// Compare every `step`th of these figures, bit by bit, and return how many there were.
pub fn assert_same_as_searched(world: &World, snapshot: &Snapshot, step: usize) -> usize {
    let mut compared = 0;
    for (measure, figure) in snapshot.figures.iter().step_by(step) {
        if let Some(expected) = searched(world, measure) {
            let day = world.state().date;
            assert_eq!(figure, expected, "{measure:?} on {day}");
            compared += 1;
        }
    }
    compared
}

/// What the snapshot says that one country can demand of another, and what a search finds.
pub fn assert_same_demands(world: &World, snapshot: &Snapshot, [country, target]: [CountryId; 2]) {
    let all = snapshot.figures.measures();
    let mut listed: Vec<_> = all
        .filter_map(|measure| match measure {
            Measure::DemandCost {
                country: c,
                target: t,
                demand,
            } if [c, t] == [country, target] => Some(demand),
            _ => None,
        })
        .collect();
    let mut expected = world.demandable(country, target);
    listed.sort_unstable();
    expected.sort_unstable();
    assert_eq!(listed, expected, "{country:?} of {target:?}");
}
