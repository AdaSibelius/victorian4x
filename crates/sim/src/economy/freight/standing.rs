//! The places that goods can be in while they look for a market: a node, and what their country of
//! origin may do there.

use defs::{Id, NodeId};

use crate::diplomacy::Borders;

/// Goods of any origin that may only move on inside the country they have entered share one place
/// at each of its nodes, since the cheapest of them serves every market they could reach. Goods
/// that may go on through the country have a place for each origin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Place(pub(super) u32);

/// Countries, and one more for all frontiers.
pub(super) type Party = u16;

/// For goods that may not enter.
const SHUT: u32 = u32::MAX;

/// What matters about a place for going on from there.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spot {
    pub(super) node: NodeId,
    host: Party,
    /// Whether goods may leave the country they are in.
    pub(super) may_leave: bool,
}

pub(super) struct Standing {
    parties: usize,
    holder: Vec<Party>,
    /// The first place at each node, and the number of all. The first one is for goods that may
    /// not leave the country.
    first: Vec<u32>,
    spots: Vec<Spot>,
    /// By origin and host: which of the places at the host's nodes, or `SHUT`.
    slot: Vec<u32>,
    /// By host: the origins of the places after the first one.
    guests: Vec<Vec<Party>>,
}

impl Standing {
    pub(super) fn new(borders: &Borders) -> Self {
        let all: Vec<_> = borders.countries().map(Some).chain([None]).collect();
        let parties = all.len();
        let mut slot = vec![0; parties * parties];
        let mut guests = vec![Vec::new(); parties];
        for (host, guests) in guests.iter_mut().enumerate() {
            for origin in 0..parties {
                slot[origin * parties + host] = if borders.at_war(all[origin], all[host]) {
                    SHUT
                } else if borders.lets_through(all[origin], all[host]) {
                    guests.push(origin as Party);
                    guests.len() as u32
                } else {
                    0
                };
            }
        }
        let party = |node| borders.holder(node).map_or(parties - 1, Id::index) as Party;
        let holder: Vec<Party> = borders.nodes().map(party).collect();
        let (mut first, mut spots) = (Vec::new(), Vec::new());
        for node in borders.nodes() {
            first.push(spots.len() as u32);
            let host = holder[node.index()];
            spots.extend((0..=guests[usize::from(host)].len()).map(|slot| Spot {
                node,
                host,
                may_leave: slot > 0,
            }));
        }
        first.push(spots.len() as u32);
        Self {
            parties,
            holder,
            first,
            spots,
            slot,
            guests,
        }
    }

    pub(super) fn places(&self) -> usize {
        self.spots.len()
    }

    pub(super) fn at(&self, node: NodeId) -> impl Iterator<Item = Place> {
        (self.first[node.index()]..self.first[node.index() + 1]).map(Place)
    }

    pub(super) fn spot(&self, place: Place) -> Spot {
        self.spots[place.0 as usize]
    }

    pub(super) fn holder(&self, node: NodeId) -> Party {
        self.holder[node.index()]
    }

    fn slot(&self, origin: Party, host: Party) -> u32 {
        self.slot[usize::from(origin) * self.parties + usize::from(host)]
    }

    /// Where the goods of a seller are before they leave.
    pub(super) fn home(&self, seller: NodeId) -> Place {
        let home = self.holder(seller);
        Place(self.first[seller.index()] + self.slot(home, home))
    }

    /// Where goods of an origin come to when they go to a neighboring node, if they may.
    pub(super) fn onward(&self, origin: Party, from: Spot, to: NodeId) -> Option<Place> {
        let host = self.holder(to);
        if host != from.host && !from.may_leave {
            return None;
        }
        let slot = self.slot(origin, host);
        (slot != SHUT).then(|| Place(self.first[to.index()] + slot))
    }

    /// The places at a neighboring node from where goods may come to a place.
    pub(super) fn leading_to(&self, place: Place, near: NodeId) -> impl Iterator<Item = Place> {
        let Spot { node, host, .. } = self.spot(place);
        let there = self.holder(near);
        let slot = place.0 - self.first[node.index()];
        let (first, end) = (self.first[near.index()], self.first[near.index() + 1]);
        let range = if host == there {
            first + slot..first + slot + 1
        } else if slot == 0 {
            first + 1..end
        } else {
            let origin = self.guests[usize::from(host)][slot as usize - 1];
            match self.slot(origin, there) {
                0 | SHUT => 0..0,
                slot => first + slot..first + slot + 1,
            }
        };
        range.map(Place)
    }
}
