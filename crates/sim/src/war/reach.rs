//! What fleets and armies are worth where a conflict is: less the longer they need to get there,
//! and overseas only as far as there are ships for them.

use std::collections::BTreeMap;

use defs::{
    Arm, Cause, Concert, CountryId, Defs, DesignStat, FormationId, IdVec, LinkId, NodeId, Term,
};

use crate::economy;
use crate::explain::Sum;
use crate::forces;
use crate::graph::Graph;
use crate::state::State;

/// Where all forces are today, and how far that is from other places.
pub(crate) struct Reach {
    forces: IdVec<CountryId, Vec<Force>>,
    /// Days of travel from some nodes to all, whoever lives on the way.
    days: BTreeMap<NodeId, IdVec<NodeId, f64>>,
    /// Nodes that are joined by land have the same number.
    lands: IdVec<NodeId, usize>,
    /// The largest place of the second country that a link joins to the first.
    borders: BTreeMap<(CountryId, CountryId), NodeId>,
}

struct Force {
    id: FormationId,
    arm: Arm,
    node: NodeId,
    power: f64,
    /// 0 for fleets.
    soldiers: f64,
    ships: f64,
}

impl Reach {
    /// Knows the way to every place from wherever there are forces.
    pub(crate) fn new(state: &State, defs: &Defs) -> Self {
        let nodes = state.forces.formations.node.iter().copied();
        Self::from(state, defs, nodes.collect())
    }

    /// Knows only how to get to the place that two countries would fight over.
    pub(crate) fn between(state: &State, defs: &Defs, countries: [CountryId; 2]) -> Self {
        let mut reach = Self::from(state, defs, Vec::new());
        let theater = reach.theater(state, defs, countries);
        let ways = Ways::new(state, defs);
        reach.days.insert(theater, ways.days(theater));
        reach
    }

    fn from(state: &State, defs: &Defs, mut places: Vec<NodeId>) -> Self {
        places.sort_unstable();
        places.dedup();
        let ways = Ways::new(state, defs);
        let formations = &state.forces.formations;
        let countries = state.countries.treasury.ids();
        let mut forces: IdVec<CountryId, Vec<Force>> = countries.map(|_| Vec::new()).collect();
        for id in formations.country.ids() {
            let parts = &state.forces.designs.parts[formations.design[id]];
            let units = f64::from(formations.count[id]) * formations.strength[id];
            let arm = forces::arm_of(state, defs, id);
            let soldiers = forces::explain_design(defs, parts, DesignStat::Soldiers, None);
            forces[formations.country[id]].push(Force {
                id,
                arm,
                node: formations.node[id],
                power: forces::explain_power(state, defs, id, None),
                soldiers: if arm == Arm::Armies {
                    units * soldiers
                } else {
                    0.0
                },
                ships: if arm == Arm::Ships { units } else { 0.0 },
            });
        }
        Self {
            forces,
            days: places
                .into_iter()
                .map(|node| (node, ways.days(node)))
                .collect(),
            borders: borders(state, defs, &ways.joined),
            lands: lands(state, defs, &ways.joined),
        }
    }

    /// Where two countries would fight: for the first thing demanded in the conflict between them,
    /// or else for the largest place of the second one that borders on the first.
    pub(crate) fn theater(&self, state: &State, defs: &Defs, countries: [CountryId; 2]) -> NodeId {
        let [country, target] = countries;
        let conflict = state.diplomacy.conflict_between(country, target);
        let claimed = conflict.and_then(|war| {
            let sides = state.diplomacy.wars[war].sides.iter();
            let mut claims = sides.flat_map(|side| &side.claims);
            claims.find_map(|claim| claim.demand.node())
        });
        let border = || self.borders.get(&(country, target)).copied();
        let capital = defs.scenario.countries[target].capital;
        claimed.or_else(border).unwrap_or(capital)
    }

    fn days(&self, a: NodeId, b: NodeId) -> f64 {
        let there = self.days.get(&a).map(|days| days[b]);
        let back = || self.days.get(&b).map(|days| days[a]);
        there.or_else(back).unwrap_or(f64::INFINITY)
    }

    /// Fighting power that a country can bring to a place.
    pub(crate) fn explain_power(
        &self,
        defs: &Defs,
        country: CountryId,
        theater: NodeId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let rules = &defs.diplomacy.crises;
        let ours = &self.forces[country];
        let mut sum = Sum::new(out);
        let overseas = |force: &&Force| self.lands[force.node] != self.lands[theater];
        let soldiers: f64 = ours
            .iter()
            .filter(overseas)
            .map(|force| force.soldiers)
            .sum();
        let berths = ours.iter().map(|force| force.ships).sum::<f64>() * rules.soldiers_per_ship;
        let lift = if soldiers > berths {
            berths / soldiers
        } else {
            1.0
        };
        let (mut far, mut waiting, mut at_sea) = (0.0, 0.0, 0.0);
        for force in ours {
            sum.add(Cause::Formation(force.id), force.power);
            let days = self.days(force.node, theater);
            let near = force.power * rules.days_for_half / (rules.days_for_half + days);
            far += force.power - near;
            match force.arm {
                Arm::Ships => at_sea += near * (1.0 - rules.fleets_on_land),
                Arm::Armies if overseas(&force) => waiting += near * (1.0 - lift),
                Arm::Armies => {}
            }
        }
        for (cause, lost) in [
            (Concert::Days, far),
            (Concert::SeaLift, waiting),
            (Concert::FleetsOnLand, at_sea),
        ] {
            if lost > 0.0 {
                sum.add(Cause::Concert(cause), -lost);
            }
        }
        sum.total().max(0.0)
    }
}

/// The links that can be used now.
struct Ways {
    graph: Graph,
    joined: Vec<(LinkId, bool)>,
    days: IdVec<LinkId, f64>,
}

impl Ways {
    fn new(state: &State, defs: &Defs) -> Self {
        let joined = economy::joined(defs, state);
        let links = state.links.level.iter();
        let mut days: IdVec<LinkId, f64> = links.map(|_| f64::INFINITY).collect();
        for (link, _) in &joined {
            days[*link] = f64::from(economy::transit_days(defs, *link));
        }
        let graph = Graph::new(defs);
        Self {
            graph,
            joined,
            days,
        }
    }

    fn days(&self, from: NodeId) -> IdVec<NodeId, f64> {
        self.graph.nearest(from, |link| self.days[link])
    }
}

/// For each node the lowest number of those that it is joined to by land.
fn lands(state: &State, defs: &Defs, joined: &[(LinkId, bool)]) -> IdVec<NodeId, usize> {
    let mut lands: IdVec<NodeId, usize> = (0..state.nodes.owner.len()).collect();
    let by_land = || joined.iter().filter(|(_, sea)| !sea);
    let mut changed = true;
    while changed {
        changed = false;
        for (link, _) in by_land() {
            let def = &defs.scenario.links[*link];
            let least = lands[def.from].min(lands[def.to]);
            for end in [def.from, def.to] {
                changed |= lands[end] != least;
                lands[end] = least;
            }
        }
    }
    lands
}

/// Borders by land come before those by sea, and then the place with the most people.
fn borders(
    state: &State,
    defs: &Defs,
    joined: &[(LinkId, bool)],
) -> BTreeMap<(CountryId, CountryId), NodeId> {
    let mut people: IdVec<NodeId, f64> = state.nodes.owner.iter().map(|_| 0.0).collect();
    for pop in state.pops.node.ids() {
        people[state.pops.node[pop]] += state.pops.size[pop];
    }
    let mut best: BTreeMap<(CountryId, CountryId), (bool, f64, NodeId)> = BTreeMap::new();
    for (link, sea) in joined {
        let def = &defs.scenario.links[*link];
        for (near, there) in [(def.from, def.to), (def.to, def.from)] {
            let owners = [near, there].map(|node| state.governor(node));
            let [Some(country), Some(target)] = owners else {
                continue;
            };
            if country == target {
                continue;
            }
            let found = (!*sea, people[there], there);
            let known = best.entry((country, target)).or_insert(found);
            let order = known.0.cmp(&found.0).then(known.1.total_cmp(&found.1));
            // Among equals the one with the lowest ID.
            if order.then(found.2.cmp(&known.2)).is_lt() {
                *known = found;
            }
        }
    }
    let nodes = best.into_iter();
    nodes.map(|(pair, (_, _, node))| (pair, node)).collect()
}
