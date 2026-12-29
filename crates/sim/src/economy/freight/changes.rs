//! Where bookings have changed something, and in which round, so that only the trades that this
//! could affect are looked for again.

use std::collections::BTreeMap;

use defs::{Defs, GoodId, IdVec, LinkId, NodeId};

use super::trades::Trade;
use crate::state::State;

pub(super) struct Changes {
    round: u32,
    /// The last round that booked a link. 0 for none, here and below.
    link: IdVec<LinkId, u32>,
    /// The last round that booked a berth.
    port: IdVec<NodeId, u32>,
    /// The last round that sent a good away, which leaves room for more of it.
    stock: BTreeMap<(NodeId, GoodId), u32>,
    /// Links booked in this round.
    links: Vec<LinkId>,
}

impl Changes {
    pub(super) fn new(state: &State) -> Self {
        Self {
            round: 0,
            link: state.links.level.iter().map(|_| 0).collect(),
            port: state.nodes.owner.iter().map(|_| 0).collect(),
            stock: BTreeMap::new(),
            links: Vec::new(),
        }
    }

    pub(super) fn start_round(&mut self) {
        self.round += 1;
        self.links.clear();
    }

    pub(super) fn round(&self) -> u32 {
        self.round
    }

    /// Write down everything that booking a trade changed.
    pub(super) fn note(&mut self, defs: &Defs, trade: &Trade) {
        self.stock.insert((trade.from, trade.good), self.round);
        for hop in &trade.route {
            if self.link[hop.link] < self.round {
                self.link[hop.link] = self.round;
                self.links.push(hop.link);
            }
            if defs.link_modes[defs.scenario.links[hop.link].mode].sea {
                self.port[hop.from] = self.round;
                self.port[hop.to] = self.round;
            }
        }
    }

    pub(super) fn links(&self) -> &[LinkId] {
        &self.links
    }

    pub(super) fn on_link(&self, link: LinkId) -> u32 {
        self.link[link]
    }

    /// At the berths of a node, or in its stock of a good.
    pub(super) fn at_node(&self, node: NodeId, good: GoodId) -> u32 {
        let stock = self.stock.get(&(node, good)).copied().unwrap_or_default();
        stock.max(self.port[node])
    }
}
