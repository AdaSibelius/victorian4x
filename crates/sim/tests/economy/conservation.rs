//! Goods and money come from somewhere and go somewhere, in every week of every seed.

use std::sync::Arc;

use defs::{BuildingId, Defs, DesignId, DesignStat, MethodDef, Part, Parts, WorldCommand};
use sim::{explain_design, Goods, State, World};

use crate::common::{run, BRITAIN};
use crate::setup::{one_market_defs, scenario_defs};

fn add(total: &mut Goods, amounts: impl IntoIterator<Item = (defs::GoodId, f64)>, factor: f64) {
    for (good, amount) in amounts {
        total[good] += amount * factor;
    }
}

fn listed(amounts: &[defs::Amount]) -> impl Iterator<Item = (defs::GoodId, f64)> + '_ {
    amounts.iter().map(|item| (item.good, item.amount))
}

/// Every unit in stores, machines, building sites, and yards, in depots, with fleets and armies,
/// and on its way.
fn stocks(state: &State, defs: &Defs) -> Goods {
    let mut total: Goods = defs.goods.iter().map(|_| 0.0).collect();
    let b = &state.buildings;
    let sites = state.nodes.projects.iter().flatten().map(|p| &p.delivered);
    let stores = [&b.inputs, &b.outputs, &b.equipment, &b.buffer];
    let yards = state.forces.yards.values().flatten().map(|o| &o.delivered);
    let formations = &state.forces.formations;
    let carried = formations.stores.iter().chain(formations.refit.iter());
    let forces = carried.chain(yards);
    let stores = stores.into_iter().flat_map(|s| s.iter());
    for store in stores.chain(sites).chain(forces) {
        add(&mut total, store.ids().map(|good| (good, store[good])), 1.0);
    }
    for ((good, _), amount) in state.nodes.depot.iter().flatten() {
        total[*good] += amount;
    }
    for shipment in state.in_transit() {
        total[shipment.good] += shipment.amount();
    }
    total
}

/// What the stocks should be after a weekly tick, from the rules alone.
fn expected(before: &World, after: &World) -> Goods {
    let (defs, old, new) = (before.defs(), before.state(), after.state());
    let rules = &defs.economy.industry;
    let mut total = stocks(old, defs);
    for id in new.buildings.node.ids() {
        let run = new.buildings.last_run[id].expect("every building had its weekly run");
        let method: &MethodDef = &defs.methods[run.method];
        let extra = rules.throughput_per_level * f64::from(run.level - 1);
        let work = f64::from(run.level)
            * (1.0 + extra.min(rules.throughput_bonus_max))
            * run.staffing
            * run.input_fill
            * run.equipment_factor;
        let skill = new.companies.skill.get(&id).copied().unwrap_or(0.0);
        add(&mut total, listed(&method.inputs), -work);
        for (good, amount) in listed(&method.outputs) {
            let crop = defs.economy.harvest.crops.contains(&good);
            total[good] += amount * work * (1.0 + skill) * if crop { run.harvest } else { 1.0 };
        }
        let old_level = old.buildings.level.get(id).copied().unwrap_or(0);
        if new.buildings.level[id] > old_level {
            // The materials became part of the building.
            let def = &defs.buildings[new.buildings.building_type[id]];
            add(&mut total, listed(&def.construction_cost), -1.0);
        }
    }
    let formations = &new.forces.formations;
    for id in formations.node.ids() {
        if let Some(day) = &formations.last_day[id] {
            add(&mut total, defs.goods.ids().map(|g| (g, day.used[g])), -1.0);
        }
        let strength = old.forces.formations.strength.get(id).copied();
        let gained = formations.strength[id] - strength.unwrap_or(0.0);
        if gained > 0.0 {
            // The materials became ships and arms, or replaced what was lost in battle.
            let parts = &new.forces.designs.parts[formations.design[id]];
            let count = f64::from(formations.count[id]) * gained;
            let cost = |good| explain_design(defs, parts, DesignStat::Cost(good), None);
            add(&mut total, defs.goods.ids().map(|g| (g, cost(g))), -count);
        }
    }
    for link in new.links.level.ids() {
        if new.links.level[link] > old.links.level[link] {
            let mode = &defs.link_modes[defs.scenario.links[link].mode];
            add(&mut total, listed(&mode.upgrade_cost), -1.0);
        }
    }
    // Carriers used it up to keep their links in repair.
    let supplies = new.companies.supplies.iter();
    let used = supplies.map(|((_, good), supply)| (*good, supply.used));
    add(&mut total, used, -1.0);
    for pop in new.pops.node.ids() {
        let def = &defs.professions[new.pops.profession[pop]];
        let thousands = new.pops.size[pop] / 1000.0;
        // Whoever had a plot last week ate from it, and that never came to a market.
        let workers = new.pops.size[pop] * defs.economy.labor.workforce_share;
        let on_land = old.pops.livings[pop].land / workers;
        let own = defs.livelihoods.land.share_of_needs * on_land.min(1.0);
        for (needs, bought, own) in [
            (&def.basic_needs, &new.pops.basic[pop], own),
            (&def.luxury_needs, &new.pops.luxury[pop], 0.0),
        ] {
            for ((good, amount), bought) in listed(needs).zip(bought) {
                total[good] -= amount * thousands * (bought - own);
            }
        }
    }
    total
}

/// Order a frigate at every British shipyard, and an army at every arsenal.
fn arm(world: &mut World) {
    let defs = world.defs().clone();
    let part = |key: &str, count| {
        let mut components = defs.components.ids();
        let component = components.find(|c| defs.components[*c].key == key);
        let component = component.expect("the component is in components.ron");
        Part { component, count }
    };
    let country = BRITAIN;
    let frigate = [part("wooden_frigate_hull", 1), part("full_sail_rig", 1)];
    let army = [part("line_infantry", 2), part("field_battery", 1)];
    for parts in [frigate, army] {
        let parts = Parts::new(&parts).expect("they are few");
        let save = WorldCommand::SaveDesign { country, parts };
        world.submit(save).expect("Britain can make these");
    }
    run(world, 1);
    let yards: Vec<BuildingId> = world.state().buildings.node.ids().collect();
    let mut accepted = 0;
    for building in yards {
        for design in [DesignId(0), DesignId(1)] {
            let order = WorldCommand::OrderUnits {
                country,
                building,
                design,
                count: 1,
            };
            accepted += u32::from(world.submit(order).is_ok());
        }
    }
    assert!(accepted >= 2, "Britain has a shipyard and an arsenal");
}

/// `after` is one weekly tick later than `before`, and not on the first day of a month.
pub fn assert_goods_kept(before: &World, after: &World) {
    let (defs, state) = (before.defs(), after.state());
    let (expected, actual) = (expected(before, after), stocks(state, defs));
    let when = (state.seed, state.days_elapsed);
    for good in defs.goods.ids() {
        let difference = (expected[good] - actual[good]).abs();
        assert!(
            difference < 1e-6,
            "{when:?}: {good:?} is off by {difference}"
        );
        assert!(actual[good] >= 0.0, "{when:?}: {good:?}");
    }
}

/// Run a year with orders for units, an expansion, and link upgrades under way, checking every weekly tick that
/// does not share its day with the monthly wear. Returns the number of ticks checked and how many
/// of them left goods on their way.
fn check_goods(defs: Arc<Defs>, seed: u64) -> (u32, u32) {
    let mut world = World::new(defs.clone(), seed);
    let site = &defs.scenario.buildings[0];
    world
        .submit(WorldCommand::Build {
            country: BRITAIN,
            node: site.node,
            building: site.building,
        })
        .expect("the first building stands in Britain");
    let mut upgrades = 0;
    for link in defs.scenario.links.ids() {
        let (country, node) = (BRITAIN, defs.scenario.links[link].from);
        let upgrade = WorldCommand::UpgradeLink {
            country,
            node,
            link,
        };
        upgrades += u32::from(world.submit(upgrade).is_ok());
    }
    assert!(upgrades > 0, "Britain can upgrade a link");
    let (mut checked, mut trading) = (0, 0);
    arm(&mut world);
    for day in 2..=365 {
        if day % 7 != 0 {
            world.tick_day();
            continue;
        }
        let before = world.clone();
        world.tick_day();
        if world.state().date.is_first_of_month() {
            continue;
        }
        assert_goods_kept(&before, &world);
        trading += u32::from(world.state().in_transit().count() > 0);
        checked += 1;
    }
    let formations = world.state().forces.formations.node.len();
    assert!(formations > 0, "seed {seed}: nothing was built");
    (checked, trading)
}

/// In all treasuries and purses, less the notes that banks created.
pub fn money(state: &State) -> f64 {
    let treasuries: f64 = state.countries.treasury.iter().sum();
    let firms: f64 = state.buildings.cash.iter().sum();
    let pops: f64 = state.pops.wealth.iter().sum();
    let projects = state.nodes.projects.iter().flatten();
    let owners: f64 = projects.filter_map(|project| project.purse).sum();
    let banks = state.countries.bank.iter();
    let notes: f64 = banks
        .map(|bank| bank.notes_before + bank.notes_issued)
        .sum();
    let companies: f64 = state.companies.cash.iter().sum();
    treasuries + firms + companies + pops + owners - notes
}

#[test]
fn every_good_is_made_used_or_still_in_stock() {
    let (separate, connected) = (Arc::new(scenario_defs()), Arc::new(one_market_defs()));
    for seed in 0..10 {
        let (checked, trading) = check_goods(separate.clone(), seed);
        assert!(
            checked >= 48 && trading == checked,
            "seed {seed}: {trading}"
        );
        assert!(check_goods(connected.clone(), 10 + seed).0 >= 48);
    }
}

#[test]
fn only_banks_make_money_and_none_is_lost() {
    for defs in [scenario_defs(), one_market_defs()].map(Arc::new) {
        for seed in 0..20 {
            let mut world = World::new(defs.clone(), seed);
            let start = money(world.state());
            arm(&mut world);
            // Past New Year, so the harvests differ between seeds, and until every bank has opened.
            run(&mut world, 480);
            let change = money(world.state()) - start;
            assert!(change.abs() < 1e-3, "seed {seed}: {change}");
        }
    }
}

#[test]
fn prices_stores_and_purses_stay_within_bounds() {
    for defs in [scenario_defs(), one_market_defs()].map(Arc::new) {
        for seed in 0..20 {
            let mut world = World::new(defs.clone(), seed);
            for _ in 0..60 {
                run(&mut world, 7);
                let state = world.state();
                for market in state.nodes.market.iter() {
                    for good in defs.goods.ids() {
                        // The target never leaves 25% to 175% of the normal price, which moves by a
                        // few percent a month at most.
                        let normal = defs.goods[good].base_price * market.level;
                        let share = market.price[good] / normal;
                        assert!((0.24..=1.82).contains(&share), "seed {seed}: {share}");
                        assert!(market.sold[good] <= market.supply[good] + 1e-9);
                    }
                }
                let purses = state.pops.wealth.iter().chain(state.buildings.cash.iter());
                // Also false for NaN.
                assert!(purses.copied().all(|purse| purse >= 0.0), "seed {seed}");
                assert!(
                    state.pops.size.iter().all(|size| *size > 0.0),
                    "seed {seed}"
                );
            }
        }
    }
}
