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
const NO_ORIGIN: Party = Party::MAX;

#[derive(Clone, Copy)]
struct NodeInfo {
    first: u32,
    holder: Party,
}

/// Compact per-good place table omitting inactive origins and unused non-leaving slots.
pub(super) struct Standing {
    parties: usize,
    /// First place offset and holder party per node, plus one sentinel entry at the end.
    nodes: Vec<NodeInfo>,
    /// Hot `node.0 | (may_leave << 31)` array (4 bytes/place).
    meta: Vec<u32>,
    /// Cold origin party per place (`NO_ORIGIN` for non-leaving slot `0`), read only on repair.
    origin: Vec<Party>,
    /// By origin and host: `slot | (may_leave << 31)`, or `SHUT`.
    slot: Vec<u32>,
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
        debug_assert!(parties < usize::from(NO_ORIGIN));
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
                    slot[origin * parties + host] =
                        (zero + guest_list.len() as u32) | MAY_LEAVE_BIT;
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
        let mut nodes = Vec::with_capacity(borders.nodes().count() + 1);
        let mut meta = Vec::new();
        let mut origin = Vec::new();
        for node in borders.nodes() {
            let host = Self::holder_of(borders, node);
            let h = usize::from(host);
            nodes.push(NodeInfo {
                first: meta.len() as u32,
                holder: host,
            });
            let zero = usize::from(has_zero[h]);
            debug_assert!(zero + guests[h].len() <= usize::from(u16::MAX));
            if has_zero[h] {
                meta.push(node.0);
                origin.push(NO_ORIGIN);
            }
            for &party in &guests[h] {
                meta.push(node.0 | MAY_LEAVE_BIT);
                origin.push(party);
            }
        }
        debug_assert!(nodes.len() <= NODE_MASK as usize);
        nodes.push(NodeInfo {
            first: meta.len() as u32,
            holder: 0,
        });
        Self {
            parties,
            nodes,
            meta,
            origin,
            slot,
            entering_zero_first,
            entering_zero_slots,
        }
    }

    pub(super) fn places(&self) -> usize {
        self.meta.len()
    }

    pub(super) fn at(&self, node: NodeId) -> impl Iterator<Item = Place> {
        (self.nodes[node.index()].first..self.nodes[node.index() + 1].first).map(Place)
    }

    pub(super) fn meta(&self, place: Place) -> (NodeId, bool) {
        let raw = self.meta[place.0 as usize];
        (NodeId(raw & NODE_MASK), (raw & MAY_LEAVE_BIT) != 0)
    }

    pub(super) fn node_of(&self, place: Place) -> NodeId {
        NodeId(self.meta[place.0 as usize] & NODE_MASK)
    }

    pub(super) fn may_leave(&self, place: Place) -> bool {
        (self.meta[place.0 as usize] & MAY_LEAVE_BIT) != 0
    }

    pub(super) fn holder(&self, node: NodeId) -> Party {
        self.nodes[node.index()].holder
    }

    fn slot(&self, origin: Party, host: Party) -> u32 {
        self.slot[usize::from(origin) * self.parties + usize::from(host)]
    }

    /// Where the goods of a seller are before they leave.
    pub(super) fn home(&self, seller: NodeId) -> Place {
        let info = self.nodes[seller.index()];
        let s = self.slot(info.holder, info.holder);
        debug_assert_ne!(s, SHUT);
        Place(info.first + (s & NODE_MASK))
    }

    /// Slot lookup row for `origin` across all hosts.
    pub(super) fn slot_row(&self, origin: Party) -> &[u32] {
        let start = usize::from(origin) * self.parties;
        &self.slot[start..start + self.parties]
    }

    /// Where goods of an origin come to when they go to a neighboring node, if they may.
    pub(super) fn onward(
        &self,
        origin: Party,
        from_host: Party,
        from_may_leave: bool,
        to: NodeId,
    ) -> Option<Place> {
        let info = self.nodes[to.index()];
        if info.holder != from_host && !from_may_leave {
            return None;
        }
        let s = self.slot(origin, info.holder);
        (s != SHUT).then(|| Place(info.first + (s & NODE_MASK)))
    }

    /// Fast onward lookup when `origin` may leave its current node and `slot_row` is hoisted.
    /// Returns `(place, may_leave)`.
    pub(super) fn onward_from_row(&self, slot_row: &[u32], to: NodeId) -> Option<(Place, bool)> {
        let info = self.nodes[to.index()];
        let raw = slot_row[usize::from(info.holder)];
        (raw != SHUT).then(|| {
            (
                Place(info.first + (raw & NODE_MASK)),
                (raw & MAY_LEAVE_BIT) != 0,
            )
        })
    }

    /// Fast onward lookup for a same-host neighbor when `place` occupies non-leaving slot `0`.
    pub(super) fn domestic_place(&self, to: NodeId) -> Place {
        Place(self.nodes[to.index()].first)
    }

    /// Pre-resolves `place`'s origin info once before scanning neighbors in `look_around`.
    pub(super) fn leading_info(&self, place: Place) -> (NodeId, Party, bool, u32, Option<&[u32]>) {
        let (node, may_leave) = self.meta(place);
        let info = self.nodes[node.index()];
        let slot = place.0 - info.first;
        let row = may_leave.then(|| self.slot_row(self.origin[place.0 as usize]));
        (node, info.holder, may_leave, slot, row)
    }

    /// Calls `visit` for each place at `near` from which goods may enter `place`.
    pub(super) fn for_each_leading_with(
        &self,
        info: (Party, u32, Option<&[u32]>),
        near: NodeId,
        mut visit: impl FnMut(Place),
    ) {
        let (host, slot, origin_row) = info;
        let near_info = self.nodes[near.index()];
        let (there, first) = (near_info.holder, near_info.first);
        if host == there {
            visit(Place(first + slot));
        } else if let Some(row) = origin_row {
            let s = row[usize::from(there)];
            if s != SHUT && (s & MAY_LEAVE_BIT) != 0 {
                visit(Place(first + (s & NODE_MASK)));
            }
        } else {
            let pair = usize::from(there) * self.parties + usize::from(host);
            let start = self.entering_zero_first[pair] as usize;
            let end = self.entering_zero_first[pair + 1] as usize;
            for &s in &self.entering_zero_slots[start..end] {
                visit(Place(first + u32::from(s)));
            }
        }
    }
}
