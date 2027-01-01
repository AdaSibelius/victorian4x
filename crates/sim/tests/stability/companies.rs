//! What issue #47 promises of companies and of the tax on their profits, in the shipped scenario.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use defs::{CompanyId, CountryId, NodeId, Posting, ProjectId, Rate, Work, WorldCommand};
use sim::World;

use crate::CHANNEL_1836;

const SEEDS: std::ops::Range<u64> = 0..20;
/// What a tax does to buildings needs more of them: in blocks of 20 seeds, chance can outweigh it.
const TAXED_SEEDS: std::ops::Range<u64> = 0..60;
/// Weeks before the tax changes.
const YOUTH: u32 = 10 * 52;
/// Thousandths of profits, under a law that allows up to half.
const LOW: i16 = 50;
const HIGH: i16 = 400;

/// What a country got and built in the years after a change.
#[derive(Default)]
struct Outcome {
    /// Pounds of the profit tax in the first year.
    revenue: f64,
    /// Pounds that owners and companies set aside for buildings in five years.
    invested: f64,
}

fn weeks(world: &mut World, count: u32, mut look: impl FnMut(&World)) {
    for _ in 0..count {
        for _ in 0..7 {
            world.tick_day();
        }
        look(world);
    }
}

fn taxed(world: &World, country: CountryId, thousandths: i16) -> Outcome {
    let mut world = world.clone();
    let rate = Rate::ProfitTax;
    let orders = [
        WorldCommand::AutomateRates { country, on: false },
        WorldCommand::SetRate {
            country,
            rate,
            thousandths,
        },
    ];
    for order in orders {
        world.submit(order).expect("the law allows it");
    }
    let mut outcome = Outcome::default();
    let mut projects: BTreeMap<ProjectId, f64> = BTreeMap::new();
    let mut week = 0;
    weeks(&mut world, 5 * 52, |world| {
        if week < 52 {
            outcome.revenue += world.explain_posting(country, Posting::ProfitTax, None);
        }
        week += 1;
        let state = world.state();
        for node in state.nodes.projects.ids() {
            if state.nodes.owner[node] != Some(country) {
                continue;
            }
            for project in &state.nodes.projects[node] {
                if let (Some(purse), Work::Building { .. }) = (project.purse, project.work) {
                    projects.entry(project.id).or_insert(purse);
                }
            }
        }
    });
    outcome.invested = projects.values().sum();
    outcome
}

/// A building is a large part of what a country invests in five years, and one more or less can come
/// by chance. So the seeds are added up, but revenue has to rise in each of them.
fn answers_to_the_tax(key: &str) {
    let mut invested = [0.0; 2];
    for seed in TAXED_SEEDS {
        let mut world = World::new(Arc::clone(&CHANNEL_1836), seed);
        weeks(&mut world, YOUTH, |_| {});
        let countries = &world.defs().scenario.countries;
        let country = countries.ids().find(|id| countries[*id].key == key);
        let country = country.expect("the scenario has it");
        let [low, high] = [LOW, HIGH].map(|rate| taxed(&world, country, rate));
        let revenue = [low.revenue, high.revenue];
        assert!(
            revenue[0] > 0.0 && revenue[1] > revenue[0],
            "seed {seed}: {revenue:.0?} pounds in the first year"
        );
        invested[0] += low.invested;
        invested[1] += high.invested;
    }
    assert!(invested[1] < invested[0], "{key}: {invested:.0?} invested");
}

#[test]
fn a_tax_on_profits_brings_britain_money_at_once_and_costs_it_buildings() {
    answers_to_the_tax("britain");
}

#[test]
fn a_tax_on_profits_brings_france_money_at_once_and_costs_it_buildings() {
    answers_to_the_tax("france");
}

#[test]
fn a_tax_on_profits_brings_prussia_money_at_once_and_costs_it_buildings() {
    answers_to_the_tax("prussia");
}

/// The most nodes at which one company ever had businesses, and how many links carriers began to
/// widen.
fn growth(world: &mut World) -> (usize, usize) {
    let (mut most, mut widened) = (0, BTreeSet::new());
    weeks(world, 78 * 52, |world| {
        let state = world.state();
        let mut nodes: BTreeMap<CompanyId, BTreeSet<NodeId>> = BTreeMap::new();
        for (building, site) in &state.companies.sites {
            let node = state.buildings.node[*building];
            nodes.entry(site.company).or_default().insert(node);
        }
        let widest = nodes.values().map(BTreeSet::len).max();
        most = widest.unwrap_or(0).max(most);
        let projects = state.nodes.projects.iter().flatten();
        let links = projects.filter(|project| matches!(project.work, Work::Link(_)));
        let paid = links.filter(|project| state.companies.projects.contains_key(&project.id));
        widened.extend(paid.map(|project| project.id));
    });
    (most, widened.len())
}

#[test]
fn companies_spread_over_several_nodes_and_carriers_widen_links_until_1914() {
    let grown = SEEDS.map(|seed| {
        let mut world = World::new(Arc::clone(&CHANNEL_1836), seed);
        let (most, widened) = growth(&mut world);
        assert!(most >= 2, "seed {seed}: no company has two places");
        widened
    });
    // Most links have room to spare on this small map, so not every campaign needs a wider one.
    let widened = grown.filter(|links| *links > 0).count();
    assert!(widened >= 5, "only in {widened} campaigns");
}
