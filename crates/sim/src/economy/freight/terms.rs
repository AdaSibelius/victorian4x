//! What the search for suppliers of one good has to reckon with: who sells it at what price, and
//! which links it can use.

use std::collections::BTreeSet;

use defs::{Defs, GoodId, IdVec, LinkId, NodeId};

use super::network::Network;
use super::outlook::Outlook;
use super::standing::Standing;
use crate::diplomacy::Borders;

/// What the searches for all goods have in common.
pub(super) struct Map {
    pub(super) borders: Borders,
    pub(super) standing: Standing,
    pub(super) network: Network,
}

pub(super) struct Terms {
    good: GoodId,
    /// Pounds per ton.
    ask: IdVec<NodeId, f64>,
    sells: IdVec<NodeId, bool>,
    /// Links that this good is not to use for now.
    barred: BTreeSet<LinkId>,
    /// No market pays more than this per ton.
    limit: f64,
}

impl Terms {
    pub(super) fn new(defs: &Defs, outlook: &Outlook, good: GoodId, sellers: &[NodeId]) -> Self {
        let tons = defs.goods[good].tons_per_unit;
        let ask: IdVec<NodeId, f64> = outlook.prices(good).iter().map(|p| p / tons).collect();
        let mut sells: IdVec<NodeId, bool> = ask.iter().map(|_| false).collect();
        for seller in sellers {
            sells[*seller] = true;
        }
        Self {
            good,
            limit: ask.iter().copied().fold(0.0, f64::max),
            ask,
            sells,
            barred: BTreeSet::new(),
        }
    }

    pub(super) fn sells(&self, node: NodeId) -> bool {
        self.sells[node]
    }

    pub(super) fn ask(&self, node: NodeId) -> f64 {
        self.ask[node]
    }

    pub(super) fn limit(&self) -> f64 {
        self.limit
    }

    pub(super) fn sold_out(&mut self, seller: NodeId) {
        self.sells[seller] = false;
    }

    pub(super) fn bar(&mut self, link: LinkId) {
        self.barred.insert(link);
    }

    /// Bar nothing any more, and return what was barred.
    pub(super) fn unbar(&mut self) -> BTreeSet<LinkId> {
        std::mem::take(&mut self.barred)
    }

    /// Pounds per ton. Infinite for a link that this good cannot use.
    pub(super) fn rate(&self, map: &Map, link: LinkId) -> f64 {
        if !self.barred.is_empty() && self.barred.contains(&link) {
            f64::INFINITY
        } else {
            map.network.now(link)
        }
    }

    /// Pounds of tariff per ton.
    pub(super) fn duty(&self, map: &Map, seller: NodeId, market: NodeId) -> f64 {
        map.borders.duty_rate(self.good, seller, market) * self.ask[seller]
    }
}
