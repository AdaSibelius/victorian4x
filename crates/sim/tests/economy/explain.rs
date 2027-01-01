//! ADR-005: every displayed number is the sum of the terms that explain it.

use std::sync::Arc;

use defs::{Cause, Posting, Term};
use sim::World;

use crate::common::run;
use crate::setup::*;

/// The displayed value and its derivation agree within 0.01.
pub fn assert_explained(displayed: f64, explain: impl Fn(Option<&mut Vec<Term>>) -> f64) {
    let mut terms = Vec::new();
    let value = explain(Some(&mut terms));
    let sum: f64 = terms.iter().map(|term| term.amount).sum();
    assert!((sum - value).abs() < 0.01, "{value}: {terms:?}");
    assert!(
        (displayed - value).abs() < 0.01,
        "{displayed}, not {value}: {terms:?}"
    );
    assert_eq!(
        explain(None),
        value,
        "asking for terms must not change the value"
    );
}

#[test]
fn every_number_of_the_scenario_is_explained_by_its_terms() {
    for defs in [scenario_defs(), one_market_defs()].map(Arc::new) {
        let mut world = World::new(defs.clone(), 42);
        // The first day, before and after the first markets, between cadences, and in the
        // second year.
        for days in [0, 6, 1, 25, 60, 300] {
            run(&mut world, days);
            let state = world.state();
            for node in state.nodes.owner.ids() {
                for good in defs.goods.ids() {
                    assert_explained(state.nodes.market[node].price[good], |out| {
                        world.explain_price(node, good, out)
                    });
                }
            }
            for pop in state.pops.node.ids() {
                assert_explained(state.pops.wage[pop], |out| world.explain_wage(pop, out));
                let life = world.explain_standard_of_living(pop, None);
                assert!((0.0..=20.0 + 1e-9).contains(&life), "{life}");
                assert_explained(life, |out| world.explain_standard_of_living(pop, out));
            }
            for country in state.countries.treasury.ids() {
                assert_explained(state.countries.treasury[country], |out| {
                    world.explain_treasury(country, out)
                });
            }
        }
    }
}

#[test]
fn explained_output_is_what_the_building_put_in_store() {
    let mut world = world(|defs| defs.professions[LABORERS].luxury_needs.clear());
    // Nobody buys coal in Paris, so its store holds all it ever made.
    let mut total = 0.0;
    for _ in 0..30 {
        weeks(&mut world, 1);
        let made = world.explain_output(PARIS_MINE, COAL, None);
        assert_explained(made, |out| world.explain_output(PARIS_MINE, COAL, out));
        total += made;
        assert_close(world.state().buildings.outputs[PARIS_MINE][COAL], total);
    }
    assert_eq!(world.explain_output(PARIS_MINE, IRON, None), 0.0);
}

#[test]
fn a_derivation_names_each_cause_with_its_amount() {
    let mut world = world(staff_the_ironworks);
    weeks(&mut world, 1);
    let mut terms = Vec::new();
    world.explain_price(WIGAN, COAL, Some(&mut terms));
    let amounts: Vec<_> = terms.iter().map(|term| (term.cause, term.amount)).collect();
    // Of 150 for sale, 22 are the usual reserve, half a week of demand (ADR-088).
    // Half of 0.75 * (44 - 128) / 128 of the base price of 10.
    assert_eq!(amounts[0], (Cause::BasePrice, 10.0));
    assert_eq!(amounts[1], (Cause::CarriedOver, 0.0));
    assert_eq!(amounts[2].0, Cause::Scarcity);
    assert_close(amounts[2].1, -3.75 * 84.0 / 128.0);

    terms.clear();
    world.explain_output(WIGAN_MINE, COAL, Some(&mut terms));
    // Four levels of 30, and 25% more for their size.
    assert_eq!(
        (terms[0].cause, terms[0].amount),
        (Cause::BaseOutput, 120.0)
    );
    assert_eq!((terms[1].cause, terms[1].amount), (Cause::Throughput, 30.0));
    assert_eq!(terms[1].factor, Some(1.25));
}

#[test]
fn living_standards_count_needs_by_their_cost() {
    // Laborers need 3 grain (60 pounds) and now 2 iron (80 pounds) per 1,000. Paris digs up
    // grain only, enough for its 1,000 people.
    let mut world = world(|defs| {
        defs.professions[LABORERS]
            .basic_needs
            .push(amount(IRON, 2.0));
        defs.methods[HAND_MINING].outputs = vec![amount(GRAIN, 30.0)];
        defs.scenario.pops[2].size = 1000;
    });
    weeks(&mut world, 1);
    let mut terms = Vec::new();
    let life = world.explain_standard_of_living(PARIS_LABORERS, Some(&mut terms));
    assert_close(life, 10.0 * 60.0 / 140.0);
    assert_eq!(terms[0].cause, Cause::BasicNeed(GRAIN));
    assert_eq!(
        (terms[1].cause, terms[1].amount),
        (Cause::BasicNeed(IRON), 0.0)
    );
}

#[test]
fn every_number_about_freight_is_explained_by_its_terms() {
    // A tenth of the real capacity, so that some links are crowded.
    let mut defs = scenario_defs();
    for mode in &mut *defs.link_modes {
        mode.capacity_per_level /= 10.0;
    }
    let mut world = World::new(Arc::new(defs.clone()), 42);
    let mut crowded = 0;
    for days in [0, 7, 4, 59, 1, 300] {
        run(&mut world, days);
        let state = world.state();
        for link in state.links.level.ids() {
            let capacity = world.explain_link_capacity(link, None);
            assert_explained(capacity, |out| world.explain_link_capacity(link, out));
            let load = state.links.traffic[link].this_week() / capacity;
            assert_explained(load, |out| world.explain_link_load(link, out));
            let cost = world.explain_freight_cost(link, None);
            assert_explained(cost, |out| world.explain_freight_cost(link, out));

            // ADR-006, from the distance alone.
            let def = &defs.scenario.links[link];
            let levels = state.nodes.level[def.from] + state.nodes.level[def.to];
            let cost_per_ton_km = defs.link_modes[def.mode].cost_per_ton_km;
            let normal = def.distance_km * cost_per_ton_km * levels / 2.0;
            let surcharge = normal * 2.0 * (load - 0.9).max(0.0) / 0.1;
            assert_explained(surcharge, |out| {
                world.explain_congestion_surcharge(link, out)
            });
            // Ports at both ends of a sea lane charge the 0.2 of budget.ron for every ton.
            let mode = &defs.link_modes[def.mode];
            let ends = [def.from, def.to].into_iter();
            let ports = ends.filter(|end| mode.sea && state.nodes.owner[*end].is_some());
            assert_close(cost, normal + surcharge + 0.2 * ports.count() as f64);
            crowded += u32::from(surcharge > 0.0);
        }
        for node in state.nodes.owner.ids() {
            for good in defs.goods.ids() {
                let flow = world.explain_net_flow(node, good, None);
                assert_explained(flow, |out| world.explain_net_flow(node, good, out));
            }
        }
        for country in state.countries.treasury.ids() {
            let posted = state.countries.ledger[country].posted[Posting::Tariffs as usize];
            assert_explained(posted, |out| world.explain_tariff_revenue(country, out));
        }
    }
    assert!(crowded > 0, "no link was ever crowded");
}

#[test]
fn every_market_number_names_who_offers_and_who_orders() {
    for defs in [scenario_defs(), one_market_defs()].map(Arc::new) {
        let mut world = World::new(defs.clone(), 42);
        for days in [0, 7, 4, 59, 300] {
            run(&mut world, days);
            let state = world.state();
            for node in state.nodes.owner.ids() {
                let market = &state.nodes.market[node];
                for good in defs.goods.ids() {
                    assert_explained(market.supply[good], |out| {
                        world.explain_supply(node, good, out)
                    });
                    assert_explained(market.demand[good], |out| {
                        world.explain_demand(node, good, out)
                    });
                    let normal = defs.goods[good].base_price * market.level;
                    assert_explained(market.price[good] / normal - 1.0, |out| {
                        world.explain_price_over_normal(node, good, out)
                    });
                    let here = state
                        .buildings
                        .node
                        .ids()
                        .filter(|b| state.buildings.node[*b] == node);
                    let local: f64 = here.map(|b| state.buildings.outputs[b][good]).sum();
                    let depot = state.nodes.depot[node]
                        .iter()
                        .filter(|((g, _), _)| *g == good);
                    let stock = local + depot.map(|(_, amount)| amount).sum::<f64>();
                    assert_explained(stock, |out| world.explain_stock(node, good, out));

                    let mut terms = Vec::new();
                    world.explain_supply(node, good, Some(&mut terms));
                    world.explain_demand(node, good, Some(&mut terms));
                    let gap = terms.iter().any(|term| term.cause == Cause::Unrecorded);
                    assert!(!gap, "a new campaign writes everything down: {terms:?}");
                }
            }
        }
    }
}

#[test]
fn supply_and_demand_are_split_by_maker_and_by_purpose() {
    // Week 1 at Wigan: 150 coal from the mine. Only the ironworks can pay for any: 44 units.
    let mut world = world(staff_the_ironworks);
    weeks(&mut world, 1);
    let mut terms = Vec::new();
    world.explain_supply(WIGAN, COAL, Some(&mut terms));
    assert_eq!(terms.len(), 1);
    assert_eq!(terms[0].cause, Cause::Building(WIGAN_MINE));
    assert_close(terms[0].amount, 150.0);
    assert_eq!(world.top_supplier(WIGAN, COAL), Some(WIGAN_MINE));
    assert_eq!(world.top_supplier(WIGAN, GRAIN), None);

    terms.clear();
    let demand = world.explain_demand(WIGAN, COAL, Some(&mut terms));
    assert_eq!(terms.len(), 1);
    assert_eq!(terms[0].cause, Cause::OrdersForInputs);
    assert_close(demand, 44.0);

    terms.clear();
    world.explain_demand(WIGAN, GRAIN, Some(&mut terms));
    assert_eq!(terms.len(), 1);
    assert_eq!(terms[0].cause, Cause::OrdersForNeeds);
}

#[test]
fn every_number_about_buildings_and_sites_is_explained_by_its_terms() {
    let defs = Arc::new(scenario_defs());
    let mut world = World::new(defs.clone(), 42);
    for site in &defs.scenario.buildings {
        let _refused_abroad = world.submit(build(site.node, site.building));
    }
    let mut seen = 0;
    for days in [0, 7, 30, 40, 300] {
        run(&mut world, days);
        let state = world.state();
        let b = &state.buildings;
        for building in b.node.ids() {
            let level = f64::from(b.level[building]);
            assert_explained(level, |out| world.explain_building_level(building, out));
            let run = b.last_run[building].as_ref();
            let workers = run.map_or(0.0, |run| {
                let staff = defs.methods[run.method].workforce.iter();
                let jobs: u32 = staff.map(|staff| staff.workers * run.level).sum();
                f64::from(jobs) * run.staffing
            });
            assert_explained(workers, |out| world.explain_workers(building, out));
            let equipment = defs.methods[b.method[building]].equipment.iter();
            let condition = equipment
                .map(|item| b.equipment[building][item.good] / (item.amount * level))
                .fold(1.0, f64::min);
            assert_explained(condition, |out| {
                world.explain_equipment_condition(building, out)
            });
        }
        for project in state.nodes.projects.iter().flatten() {
            let defs::Work::Building {
                building_type,
                method,
            } = project.work
            else {
                panic!("only buildings were ordered")
            };
            let def = &defs.buildings[building_type];
            let done = f64::from(project.days_worked) / f64::from(def.construction_days);
            assert_explained(done, |out| world.explain_progress(project.id, out));
            let needed = def
                .construction_cost
                .iter()
                .chain(&defs.methods[method].equipment);
            let cost: f64 = needed
                .map(|item| item.amount * defs.goods[item.good].base_price)
                .sum();
            let site = &project.delivered;
            let paid: f64 = site
                .ids()
                .map(|good| site[good] * defs.goods[good].base_price)
                .sum();
            assert_explained(paid / cost, |out| world.explain_materials(project.id, out));
            seen += u32::from(paid > 0.0 && paid < cost);
        }
    }
    assert!(seen > 0, "no site was ever half supplied");
}
