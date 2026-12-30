//! Free frontiers, and to whom they are the nearest.

use std::collections::BTreeMap;

use defs::{CountryId, Defs, LinkId, NodeId};

use crate::government;
use crate::state::State;

pub(super) struct Frontiers {
    free: Vec<NodeId>,
    /// For each country that could claim any today, how far each of these is from the places that
    /// it could set out from, on the map and squared.
    distances: BTreeMap<CountryId, Vec<f64>>,
}

impl Frontiers {
    pub(super) fn new(state: &State, defs: &Defs, joined: &[(LinkId, bool)]) -> Self {
        let nodes = state.nodes.owner.ids();
        let is_free = |node: &NodeId| {
            state.nodes.owner[*node].is_none() && state.nodes.colony[*node].is_none()
        };
        let free: Vec<NodeId> = nodes.filter(is_free).collect();
        let mut bases: BTreeMap<CountryId, Vec<NodeId>> = BTreeMap::new();
        for (link, _) in joined {
            let def = &defs.scenario.links[*link];
            for (base, there) in [(def.from, def.to), (def.to, def.from)] {
                let country = state.governor(base).filter(|_| is_free(&there));
                let country = country.filter(|country| {
                    government::allows_colonies(defs, state.countries.laws[*country])
                });
                if let Some(country) = country {
                    bases.entry(country).or_default().push(base);
                }
            }
        }
        let place = |node: NodeId| defs.scenario.nodes[node].position;
        let nearest = |node: NodeId, bases: &[NodeId]| {
            let (x, y) = place(node);
            let each = bases.iter().map(|base| {
                let (east, south) = place(*base);
                (x - east).powi(2) + (y - south).powi(2)
            });
            each.fold(f64::INFINITY, f64::min)
        };
        let distances = bases.into_iter().map(|(country, mut bases)| {
            bases.sort_unstable();
            bases.dedup();
            let all = free.iter().map(|node| nearest(*node, &bases));
            (country, all.collect())
        });
        Self {
            distances: distances.collect(),
            free,
        }
    }

    pub(super) fn is_open_to(&self, country: CountryId) -> bool {
        self.distances.contains_key(&country)
    }

    /// Each free frontier, and the nearer of two countries that could both claim some. As near as
    /// the other is enough for the one with the lower ID.
    pub(super) fn divide(&self, [a, b]: [CountryId; 2]) -> Vec<(NodeId, CountryId)> {
        let (first, second) = (a.min(b), a.max(b));
        let (Some(ours), Some(theirs)) = (self.distances.get(&first), self.distances.get(&second))
        else {
            return Vec::new();
        };
        let both = ours.iter().zip(theirs);
        let nearer = both.map(|(ours, theirs)| if ours <= theirs { first } else { second });
        self.free.iter().copied().zip(nearer).collect()
    }

    /// Share of them that a partition would leave to `country`.
    pub(super) fn share(&self, country: CountryId, other: CountryId) -> f64 {
        let divided = self.divide([country, other]);
        let ours = divided.iter().filter(|(_, to)| *to == country).count();
        if divided.is_empty() {
            0.0
        } else {
            ours as f64 / divided.len() as f64
        }
    }
}
