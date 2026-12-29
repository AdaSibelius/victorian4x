//! How much a ton of each good is worth at every node, to whoever could take it on to the best
//! market. No trade earns more, so nothing has to be searched where this is less than the price.

use defs::{Defs, GoodId, IdVec, NodeId};

use super::network::Network;
use super::outlook::Outlook;
use crate::state::State;

pub(super) struct Bids {
    /// `None` for goods that nobody has to spare.
    by_good: IdVec<GoodId, Option<IdVec<NodeId, f64>>>,
}

impl Bids {
    /// These hold for all trades of a day: prices stay as they are, and links are at their
    /// cheapest here, with whoever still has room. Tariffs and closed borders are left out.
    pub(super) fn new(state: &State, defs: &Defs, outlook: &Outlook, network: &Network) -> Self {
        let bids = |good| {
            let price = |node: NodeId| state.nodes.market[node].price[good];
            let origins = state.nodes.owner.ids();
            let origins = origins.filter(|node| outlook.sends(state, defs, *node, good));
            let lowest = origins.map(price).reduce(f64::min)?;
            let tons = defs.goods[good].tons_per_unit;
            let markets = state.nodes.owner.ids();
            let markets = markets
                .filter(|node| outlook.may_want(state, defs, (*node, good), lowest))
                .map(|node| (node, -price(node) / tons));
            let mut bids = network
                .graph
                .nearest(markets, |link| network.normal(link));
            for bid in &mut *bids {
                *bid = -*bid;
            }
            Some(bids)
        };
        Self {
            by_good: defs.goods.ids().map(bids).collect(),
        }
    }

    /// Pounds per ton. Less than anything where no market can be reached.
    pub(super) fn at(&self, node: NodeId, good: GoodId) -> f64 {
        let bids = self.by_good[good].as_ref();
        bids.map_or(f64::NEG_INFINITY, |bids| bids[node])
    }
}
