//! A made-up world of the size that Phase 2 aims for: 2,500 nodes, 6,000 links, 50 goods, and 50
//! countries, all of it out of the definitions of `data/`. Benchmarks and tests of three crates
//! share it.
//!
//! Twenty-five continents lie five by five in the ocean, each a grid of ten by ten nodes and the
//! land of two countries. Each node is the copy of some place of the shipped scenario, and each
//! good exists in five kinds that are made and used apart from each other.

use std::path::Path;

use defs::{
    load_defs, Amount, BuildingTypeId, Control, CountryId, Defs, Id, LinkDef, LinkModeId, MethodId,
    NodeDef, NodeId, StartBuilding, StartPop,
};

pub const NODES: usize = 2_500;
pub const LINKS: usize = 6_000;

const CONTINENTS_WIDE: usize = 5;
const CONTINENTS: usize = CONTINENTS_WIDE * CONTINENTS_WIDE;
/// Nodes along each side of a continent.
const SIDE: usize = 10;
/// Kinds of each shipped good.
const KINDS: usize = 5;
/// One continent in this many has no owner yet.
const FRONTIER_EVERY: usize = 8;
/// Ports on each continent.
const PORTS: usize = 6;

/// Rivals rest: this is about freight, and their wars would close half of it.
pub fn world_scale_defs() -> Defs {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/north_atlantic");
    let mut defs = load_defs(&data).expect("data/ is valid");
    defs.ai.enabled = false;
    let kinds = Kinds::new(&defs);
    kinds.multiply(&mut defs);
    let mut dice = Dice(1836);
    place_nodes(&mut defs);
    join_nodes(&mut defs, &mut dice);
    settle(&mut defs, &kinds, &mut dice);
    defs
}

/// SplitMix64: the same numbers everywhere, and no dependency.
struct Dice(u64);

impl Dice {
    fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }
}

fn id<I: Id>(index: usize) -> I {
    I::from_index(index).expect("this world fits the IDs")
}

/// How many goods, buildings, and methods there are of each kind.
struct Kinds {
    goods: usize,
    buildings: usize,
    methods: usize,
}

impl Kinds {
    fn new(defs: &Defs) -> Self {
        Self {
            goods: defs.goods.len(),
            buildings: defs.buildings.len(),
            methods: defs.methods.len(),
        }
    }

    fn amounts(&self, kind: usize, amounts: &[Amount]) -> Vec<Amount> {
        let convert = |item: &Amount| Amount {
            good: id(item.good.index() + kind * self.goods),
            amount: item.amount,
        };
        amounts.iter().map(convert).collect()
    }

    /// Add the other kinds of all goods, and buildings that make them. People need the kind of
    /// their profession.
    fn multiply(&self, defs: &mut Defs) {
        let original = defs.clone();
        for kind in 1..KINDS {
            for good in original.goods.iter() {
                let mut good = good.clone();
                good.key = format!("{}_{kind}", good.key);
                defs.goods.push(good);
            }
            for method in original.methods.iter() {
                let mut method = method.clone();
                method.key = format!("{}_{kind}", method.key);
                method.inputs = self.amounts(kind, &method.inputs);
                method.outputs = self.amounts(kind, &method.outputs);
                method.equipment = self.amounts(kind, &method.equipment);
                defs.methods.push(method);
            }
            for building in original.buildings.iter() {
                let mut building = building.clone();
                building.key = format!("{}_{kind}", building.key);
                building.construction_cost = self.amounts(kind, &building.construction_cost);
                for method in &mut building.methods {
                    *method = id(method.index() + kind * self.methods);
                }
                defs.buildings.push(building);
            }
        }
        for (index, profession) in defs.professions.iter_mut().enumerate() {
            for needs in [&mut profession.basic_needs, &mut profession.luxury_needs] {
                *needs = self.amounts(index % KINDS, needs);
            }
        }
    }
}

fn continent(node: usize) -> usize {
    node / (SIDE * SIDE)
}

/// Column and row on its continent.
fn place(node: usize) -> (usize, usize) {
    (node % SIDE, node % (SIDE * SIDE) / SIDE)
}

fn node_at(continent: usize, (x, y): (usize, usize)) -> usize {
    continent * SIDE * SIDE + y * SIDE + x
}

/// Along the coast, some way from each other.
fn port(continent: usize, number: usize) -> usize {
    let places: [(usize, usize); PORTS] = [(0, 2), (4, 0), (9, 3), (7, 9), (2, 9), (0, 7)];
    node_at(continent, places[number])
}

fn place_nodes(defs: &mut Defs) {
    let scenario = &mut defs.scenario;
    let founders = scenario.countries.clone();
    scenario.nodes = (0..NODES)
        .map(|node| {
            let (home, (x, y)) = (continent(node), place(node));
            let country = 2 * home + usize::from(x >= SIDE / 2);
            let frontier = home % FRONTIER_EVERY == FRONTIER_EVERY - 1;
            let corner = (home % CONTINENTS_WIDE * 14, home / CONTINENTS_WIDE * 14);
            NodeDef {
                key: format!("node_{node}"),
                name: format!("Node {node}"),
                position: ((corner.0 + x) as f64, (corner.1 + y) as f64),
                control: if frontier && country % 2 == 1 {
                    Control::Frontier
                } else {
                    Control::Country(id(country))
                },
                // About half of the workers, as on the shipped map.
                plots: 1_500,
            }
        })
        .collect();
    let owned = |country: usize| {
        let nodes = scenario.nodes.ids();
        let mut nodes = nodes.filter(|node| {
            scenario.nodes[*node].control == Control::Country(id::<CountryId>(country))
        });
        nodes.next()
    };
    let countries = (0..2 * CONTINENTS).map(|country| {
        let mut def = founders[id::<CountryId>(country % founders.len())].clone();
        def.key = format!("country_{country}");
        def.name = format!("Country {country}");
        // Countries without land keep a capital abroad.
        def.capital = owned(country).unwrap_or(NodeId(0));
        def
    });
    scenario.countries = countries.collect();
}

/// Every neighbor on land by some road, canal, or railway, thirty short cuts on each continent,
/// and sea lanes for the rest: first around the world, then wherever.
fn join_nodes(defs: &mut Defs, dice: &mut Dice) {
    let modes = defs.link_modes.ids();
    let (sea, land): (Vec<LinkModeId>, Vec<_>) = modes.partition(|mode| defs.link_modes[*mode].sea);
    let mut links: Vec<LinkDef> = Vec::with_capacity(LINKS);
    let mut join = |from: usize, to: usize, mode, distance_km, level| {
        links.push(LinkDef {
            from: id(from),
            to: id(to),
            mode,
            distance_km,
            level,
        });
    };
    for home in 0..CONTINENTS {
        for node in node_at(home, (0, 0))..node_at(home, (0, SIDE)) {
            let (x, y) = place(node);
            let mut near = Vec::new();
            if x + 1 < SIDE {
                near.push(node + 1);
            }
            if y + 1 < SIDE {
                near.push(node + SIDE);
            }
            // Three of each row.
            if x % 3 == 1 {
                near.push(node_at(home, (x + 1, (y + 1) % SIDE)));
            }
            for to in near {
                let mode = land[dice.below(land.len())];
                let distance_km = 60.0 + dice.below(240) as f64;
                join(node, to, mode, distance_km, 1 + dice.below(4) as u32);
            }
        }
    }
    let mut lanes = std::collections::BTreeSet::new();
    let ports = CONTINENTS * PORTS;
    let mut number = 0;
    while lanes.len() < LINKS - CONTINENTS * 210 {
        let from = number % ports;
        let next = from + 1 + PORTS * usize::from(number >= ports) * (1 + dice.below(CONTINENTS));
        let to = next % ports;
        number += 1;
        let ends = (from.min(to), from.max(to));
        if from == to || !lanes.insert(ends) {
            continue;
        }
        let [a, b] = [from, to].map(|port_number| port(port_number / PORTS, port_number % PORTS));
        let distance_km = 500.0 + dice.below(7_500) as f64;
        join(a, b, sea[0], distance_km, 1 + dice.below(3) as u32);
    }
    defs.scenario.links = links.into_iter().collect();
}

/// The people and buildings of a random shipped place at every node, with goods of a random kind,
/// and a harbor in every port.
fn settle(defs: &mut Defs, kinds: &Kinds, dice: &mut Dice) {
    let (buildings, pops) = (
        std::mem::take(&mut defs.scenario.buildings),
        std::mem::take(&mut defs.scenario.pops),
    );
    let harbor = defs.economy.freight.berths[0].building;
    let quays = defs.buildings[harbor].methods[0];
    let mut settled: Vec<NodeId> = pops.iter().map(|pop| pop.node).collect();
    settled.dedup();
    for node in 0..NODES {
        let model = settled[dice.below(settled.len())];
        let kind = dice.below(KINDS);
        for start in buildings.iter().filter(|start| start.node == model) {
            if start.building != harbor {
                defs.scenario.buildings.push(StartBuilding {
                    node: id(node),
                    building: id::<BuildingTypeId>(start.building.index() + kind * kinds.buildings),
                    method: id::<MethodId>(start.method.index() + kind * kinds.methods),
                    level: start.level,
                });
            }
        }
        if (0..PORTS).any(|number| port(continent(node), number) == node) {
            defs.scenario.buildings.push(StartBuilding {
                node: id(node),
                building: harbor,
                method: quays,
                level: 4,
            });
        }
        let people = pops.iter().filter(|start| start.node == model);
        defs.scenario.pops.extend(people.map(|start| StartPop {
            node: id(node),
            ..start.clone()
        }));
    }
}
