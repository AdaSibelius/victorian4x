//! What the search for suppliers of one good has to reckon with: who sells it at what price, and
//! which links it can use.

use defs::{Defs, GoodId, Id, IdVec, LinkId, NodeId};

use super::network::Network;
use super::outlook::Outlook;
use crate::diplomacy::Borders;

/// What the searches for all goods have in common.
pub(super) struct Map {
    pub(super) borders: Borders,
    pub(super) network: Network,
}

pub(super) struct Terms {
    /// Pounds per ton.
    ask: IdVec<NodeId, f64>,
    sells: IdVec<NodeId, bool>,
    /// Links that this good is not to use for now.
    barred: IdVec<LinkId, bool>,
    barred_list: Vec<LinkId>,
    /// Flat per-good tariff rates indexed by `partner * countries + importer`.
    countries: usize,
    duty_rates: Vec<f64>,
    /// No market pays more than this per ton.
    limit: f64,
}

impl Terms {
    pub(super) fn new(
        defs: &Defs,
        outlook: &Outlook,
        good: GoodId,
        sellers: &[NodeId],
        map: &Map,
        limit: f64,
    ) -> Self {
        let tons = defs.goods[good].tons_per_unit;
        let ask: IdVec<NodeId, f64> = outlook.prices(good).iter().map(|p| p / tons).collect();
        let mut sells: IdVec<NodeId, bool> = ask.iter().map(|_| false).collect();
        for seller in sellers {
            sells[*seller] = true;
        }
        let countries = map.borders.country_count();
        let mut duty_rates = vec![0.0; countries * countries];
        for partner in map.borders.countries() {
            for importer in map.borders.countries() {
                if partner != importer {
                    duty_rates[partner.index() * countries + importer.index()] =
                        map.borders.relation_duty(partner, importer, good);
                }
            }
        }
        Self {
            ask,
            sells,
            barred: defs.scenario.links.iter().map(|_| false).collect(),
            barred_list: Vec::new(),
            countries,
            duty_rates,
            limit,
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
        if !self.barred[link] {
            self.barred[link] = true;
            self.barred_list.push(link);
        }
    }

    /// Bar nothing any more, and return what was barred in ascending `LinkId` order.
    pub(super) fn unbar(&mut self) -> Vec<LinkId> {
        let mut list = std::mem::take(&mut self.barred_list);
        for &link in &list {
            self.barred[link] = false;
        }
        list.sort_unstable();
        list
    }

    pub(super) fn has_barred(&self) -> bool {
        !self.barred_list.is_empty()
    }

    /// Pounds per ton. Infinite for a link that this good cannot use.
    pub(super) fn rate(&self, map: &Map, link: LinkId) -> f64 {
        if !self.barred_list.is_empty() && self.barred[link] {
            f64::INFINITY
        } else {
            map.network.now(link)
        }
    }

    /// Pounds of tariff per ton.
    pub(super) fn duty(&self, map: &Map, seller: NodeId, market: NodeId) -> f64 {
        match (map.borders.governor(seller), map.borders.governor(market)) {
            (Some(partner), Some(importer))
                if partner != importer && !map.borders.exempt_treaty_port(market, partner) =>
            {
                let rate = self.duty_rates[partner.index() * self.countries + importer.index()];
                rate * self.ask[seller]
            }
            _ => 0.0,
        }
    }
}
