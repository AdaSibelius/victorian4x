//! Whose goods, fleets, and armies may be where.

use std::collections::{BTreeMap, BTreeSet};

use defs::{CountryId, Defs, GoodId, IdVec, NodeId, Pact};

use super::customs::AllCustoms;
use super::Blocs;
use crate::state::{Goods, State, TreatyTerms};

/// Whether the fleets and armies of a country may stay at a node and buy supplies there.
pub(crate) fn admits(state: &State, node: NodeId, country: CountryId) -> bool {
    let blocs = Blocs::new(state);
    let holder = state.holder(node);
    holder.is_some_and(|holder| {
        lets_in(state, &blocs, holder, country) || has_treaty_port(state, node, country)
    })
}

/// The same for every node. Looked up once, because a search for a way asks for it at every link.
pub(crate) fn open_to(state: &State, country: CountryId) -> IdVec<NodeId, bool> {
    let blocs = Blocs::new(state);
    let mut hosts: BTreeMap<CountryId, bool> = BTreeMap::new();
    let mut ports = BTreeSet::new();
    for (_, treaty) in state.diplomacy.in_force() {
        if let TreatyTerms::TreatyPort(node) = treaty.terms {
            if treaty.countries[0] == country {
                ports.insert(node);
            }
        }
    }
    let nodes = state.nodes.owner.ids();
    nodes
        .map(|node| {
            let Some(holder) = state.holder(node) else {
                return false;
            };
            let host = hosts.entry(holder);
            *host.or_insert_with(|| lets_in(state, &blocs, holder, country))
                || ports.contains(&node)
        })
        .collect()
}

/// Whether fleets and armies of a country may stay with the holder of a node: at home, with those
/// on its side of a war, with one that grants passage, or with one that it protects.
fn lets_in(state: &State, blocs: &Blocs, holder: CountryId, country: CountryId) -> bool {
    let diplomacy = &state.diplomacy;
    let ours = diplomacy.role_of(country);
    holder == country
        || diplomacy.pact(holder, country, Pact::Transit).is_some()
        || blocs.patron(holder).is_some_and(|(id, _)| id == country)
        || (ours.is_some() && ours == diplomacy.role_of(holder))
}

/// Whether a country won the right to trade freely at a node of another one.
fn has_treaty_port(state: &State, node: NodeId, country: CountryId) -> bool {
    let mut treaties = state.diplomacy.in_force();
    treaties.any(|(_, t)| t.terms == TreatyTerms::TreatyPort(node) && t.countries[0] == country)
}

/// What the borders do to trade on one day: who lets whose goods through, and for how much.
/// Looked up once, because a search asks for it at every node.
pub(crate) struct Borders {
    holders: IdVec<NodeId, Option<CountryId>>,
    governors: IdVec<NodeId, Option<CountryId>>,
    /// By country of origin and the country that the goods are in or bound for.
    relations: IdVec<CountryId, IdVec<CountryId, Relation>>,
    /// Nodes where one country sells freely, though another one governs them.
    treaty_ports: BTreeSet<(NodeId, CountryId)>,
    has_treaty_ports: bool,
    is_treaty_port: IdVec<NodeId, bool>,
}

struct Relation {
    at_war: bool,
    transit: bool,
    /// Share of the price at the origin, by good.
    duty: Goods,
}

impl Borders {
    pub(crate) fn new(state: &State, defs: &Defs) -> Self {
        let diplomacy = &state.diplomacy;
        let countries = || state.countries.treasury.ids();
        let all = AllCustoms::new(state);
        let granted: BTreeSet<[CountryId; 2]> = diplomacy
            .in_force()
            .filter(|(_, treaty)| treaty.terms == TreatyTerms::Pact(Pact::Transit))
            .flat_map(|(_, treaty)| {
                let [a, b] = treaty.countries;
                [[a, b], [b, a]]
            })
            .collect();
        let relation = |origin, host| {
            let customs = all.between([host, origin]);
            let patron = all.blocs().patron(host);
            Relation {
                at_war: diplomacy.war_between(origin, host).is_some(),
                transit: granted.contains(&[origin, host])
                    || customs.is_union()
                    || patron.is_some_and(|(id, _)| id == origin),
                duty: customs.rates(state, defs),
            }
        };
        let nodes = || state.nodes.owner.ids();
        let treaty_ports: BTreeSet<(NodeId, CountryId)> = diplomacy
            .in_force()
            .filter_map(|(_, treaty)| {
                let TreatyTerms::TreatyPort(node) = treaty.terms else {
                    return None;
                };
                Some((node, treaty.countries[0]))
            })
            .collect();
        let mut is_treaty_port: IdVec<NodeId, bool> = nodes().map(|_| false).collect();
        for &(node, _) in &treaty_ports {
            is_treaty_port[node] = true;
        }
        let has_treaty_ports = !treaty_ports.is_empty();
        Self {
            holders: nodes().map(|node| state.holder(node)).collect(),
            governors: nodes().map(|node| state.governor(node)).collect(),
            relations: countries()
                .map(|origin| countries().map(|host| relation(origin, host)).collect())
                .collect(),
            treaty_ports,
            has_treaty_ports,
            is_treaty_port,
        }
    }

    pub(crate) fn countries(&self) -> impl Iterator<Item = CountryId> {
        self.relations.ids()
    }

    pub(crate) fn country_count(&self) -> usize {
        self.relations.len()
    }

    pub(crate) fn nodes(&self) -> impl Iterator<Item = NodeId> {
        self.holders.ids()
    }

    /// See [`State::holder`].
    pub(crate) fn holder(&self, node: NodeId) -> Option<CountryId> {
        self.holders[node]
    }

    pub(crate) fn governor(&self, node: NodeId) -> Option<CountryId> {
        self.governors[node]
    }

    pub(crate) fn relation_duty(&self, origin: CountryId, host: CountryId, good: GoodId) -> f64 {
        self.relations[origin][host].duty[good]
    }

    pub(crate) fn is_treaty_port(&self, node: NodeId) -> bool {
        self.has_treaty_ports && self.is_treaty_port[node]
    }

    pub(crate) fn exempt_treaty_port(&self, market: NodeId, partner: CountryId) -> bool {
        self.is_treaty_port(market) && self.treaty_ports.contains(&(market, partner))
    }

    /// Enemies do not trade with each other.
    pub(crate) fn at_war(&self, a: Option<CountryId>, b: Option<CountryId>) -> bool {
        matches!((a, b), (Some(a), Some(b)) if self.relations[a][b].at_war)
    }

    /// Whether goods from `origin` that are in the country of `host` may go on to another one: from
    /// or in a frontier, at home, inside a customs union, in countries that `origin` protects, and
    /// where theirs are granted passage. All others may only go on
    /// inside the country they have entered.
    pub(crate) fn lets_through(&self, origin: Option<CountryId>, host: Option<CountryId>) -> bool {
        let (Some(origin), Some(host)) = (origin, host) else {
            return true;
        };
        host == origin || self.relations[origin][host].transit
    }

    /// Share of the price at `from` that is charged at `to`. Countries charge tariffs on each
    /// other's goods, except at a treaty port of the seller. Frontiers and occupied nodes neither
    /// charge nor pay any.
    pub(crate) fn duty_rate(&self, good: GoodId, from: NodeId, to: NodeId) -> f64 {
        match (self.governors[from], self.governors[to]) {
            (Some(partner), Some(importer))
                if partner != importer && !self.exempt_treaty_port(to, partner) =>
            {
                self.relations[partner][importer].duty[good]
            }
            _ => 0.0,
        }
    }
}
