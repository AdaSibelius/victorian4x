//! The places that goods of one good's sellers can be in while looking for a market: a node, and
//! what their country of origin may do there.

use defs::{Id, NodeId};

use crate::diplomacy::Borders;

/// Goods of any origin that may only move on inside the country they have entered share one place
/// at each of its nodes, since the cheapest of them serves every market they could reach. Goods
/// that may go on through the country have a place for each origin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Place(pub(super) u32);

impl Place {
    pub(super) const NONE: Self = Self(u32::MAX);
}

/// Countries, and one more for all frontiers.
pub(super) type Party = u16;

/// For goods that may not enter.
const SHUT: u32 = u32::MAX;
const MAY_LEAVE_BIT: u32 = 1 << 31;
const NODE_MASK: u32 = !MAY_LEAVE_BIT;

/// Compact per-good place table omitting inactive origins and unused non-leaving slots.
pub(super) struct Standing {
    parties: usize,
    holder: Vec<Party>,
    /// The first place at each node, and the total number of places.
    first: Vec<u32>,
    /// `node.0 | (may_leave << 31)`.
    meta: Vec<u32>,
    /// By origin and host: slot offset inside host's nodes, or `SHUT`.
    slot: Vec<u32>,
    /// Whether `host` has a non-leaving slot at offset `0`.
    has_zero: Vec<bool>,
    /// By host: origins of the guest slots (starting at offset `u32::from(has_zero[host])`).
    guests: Vec<Vec<Party>>,
    /// CSR indexed by `there * parties + host`: guest slot offsets at `there` whose origin maps
    /// to slot `0` at `host`.
    entering_zero_first: Vec<u32>,
    entering_zero_slots: Vec<u16>,
}

impl Standing {
    pub(super) fn party_count(borders: &Borders) -> usize {
        borders.country_count() + 1
    }

    pub(super) fn holder_of(borders: &Borders, node: NodeId) -> Party {
        let frontier = borders.country_count();
        borders.holder(node).map_or(frontier, Id::index) as Party
    }

    pub(super) fn for_origins(borders: &Borders, active: &[bool]) -> Self {
        let all: Vec<_> = borders.countries().map(Some).chain([None]).collect();
        let parties = all.len();
        debug_assert_eq!(active.len(), parties);
        let mut slot = vec![SHUT; parties * parties];
        let mut has_zero = vec![false; parties];
        let mut guests = vec![Vec::new(); parties];
        for (host, guest_list) in guests.iter_mut().enumerate() {
            for origin in 0..parties {
                if active[origin]
                    && !borders.at_war(all[origin], all[host])
                    && !borders.lets_through(all[origin], all[host])
                {
                    has_zero[host] = true;
                    break;
                }
            }
            let zero = u32::from(has_zero[host]);
            for origin in 0..parties {
                if !active[origin] || borders.at_war(all[origin], all[host]) {
                    slot[origin * parties + host] = SHUT;
                } else if borders.lets_through(all[origin], all[host]) {
                    slot[origin * parties + host] = zero + guest_list.len() as u32;
                    guest_list.push(origin as Party);
                } else {
                    slot[origin * parties + host] = 0;
                }
            }
        }
        let mut entering_zero_first = Vec::with_capacity(parties * parties + 1);
        let mut entering_zero_slots = Vec::new();
        for there in 0..parties {
            let there_zero = u16::from(has_zero[there]);
            for host in 0..parties {
                entering_zero_first.push(entering_zero_slots.len() as u32);
                if there != host && has_zero[host] {
                    for (idx, &origin) in guests[there].iter().enumerate() {
                        if slot[usize::from(origin) * parties + host] == 0 {
                            entering_zero_slots.push(there_zero + idx as u16);
                        }
                    }
                }
            }
        }
        entering_zero_first.push(entering_zero_slots.len() as u32);
        let holder: Vec<Party> = borders
            .nodes()
            .map(|node| Self::holder_of(borders, node))
            .collect();
        let node_count = holder.len();
        debug_assert!(node_count <= NODE_MASK as usize);
        let mut first = Vec::with_capacity(node_count + 1);
        let mut meta = Vec::new();
        for node in borders.nodes() {
            first.push(meta.len() as u32);
            let host = holder[node.index()];
            let zero = usize::from(has_zero[usize::from(host)]);
            let total = zero + guests[usize::from(host)].len();
            meta.extend((0..total).map(|s| node.0 | if s >= zero { MAY_LEAVE_BIT } else { 0 }));
        }
        first.push(meta.len() as u32);
        Self {
            parties,
            holder,
            first,
            meta,
            slot,
            has_zero,
            guests,
            entering_zero_first,
            entering_zero_slots,
        }
    }

    pub(super) fn places(&self) -> usize {
        self.meta.len()
    }

    pub(super) fn at(&self, node: NodeId) -> impl Iterator<Item = Place> {
        (self.first[node.index()]..self.first[node.index() + 1]).map(Place)
    }

    pub(super) fn node_of(&self, place: Place) -> NodeId {
        NodeId(self.meta[place.0 as usize] & NODE_MASK)
    }

    pub(super) fn may_leave(&self, place: Place) -> bool {
        (self.meta[place.0 as usize] & MAY_LEAVE_BIT) != 0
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
        let s = self.slot(home, home);
        debug_assert_ne!(s, SHUT);
        Place(self.first[seller.index()] + s)
    }

    /// Where goods of an origin come to when they go to a neighboring node, if they may.
    pub(super) fn onward(
        &self,
        origin: Party,
        from_host: Party,
        from_may_leave: bool,
        to: NodeId,
    ) -> Option<Place> {
        let host = self.holder(to);
        if host != from_host && !from_may_leave {
            return None;
        }
        let slot = self.slot(origin, host);
        (slot != SHUT).then(|| Place(self.first[to.index()] + slot))
    }

    /// Calls `visit` for each place at `near` from which goods may enter `place`, in ascending
    /// `Place` order.
    pub(super) fn for_each_leading_to(
        &self,
        place: Place,
        near: NodeId,
        mut visit: impl FnMut(Place),
    ) {
        let meta = self.meta[place.0 as usize];
        let node = NodeId(meta & NODE_MASK);
        let may_leave = (meta & MAY_LEAVE_BIT) != 0;
        let host = self.holder[node.index()];
        let there = self.holder[near.index()];
        let slot = place.0 - self.first[node.index()];
        let first = self.first[near.index()];
        if host == there {
            visit(Place(first + slot));
        } else if !may_leave {
            let pair = usize::from(there) * self.parties + usize::from(host);
            let start = self.entering_zero_first[pair] as usize;
            let end = self.entering_zero_first[pair + 1] as usize;
            for &s in &self.entering_zero_slots[start..end] {
                visit(Place(first + u32::from(s)));
            }
        } else {
            let zero = u32::from(self.has_zero[usize::from(host)]);
            let origin = self.guests[usize::from(host)][(slot - zero) as usize];
            let s = self.slot(origin, there);
            if s != SHUT && s >= u32::from(self.has_zero[usize::from(there)]) {
                visit(Place(first + s));
            }
        }
    }
}
