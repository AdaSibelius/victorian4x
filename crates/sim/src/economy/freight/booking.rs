//! Turning a trade into a shipment: space on the way, goods from their owners, and payment.

use defs::{BuildingId, Defs, GoodId, IdVec, LinkId, NodeId};

use super::super::roster::Roster;
use super::super::settlement::spend;
use super::network::Network;
use super::outlook::Outlook;
use super::passage::Passage;
use super::trades::Trade;
use super::Takings;
use crate::state::{Duty, Parcel, Shipment, State};

/// Everything a booking needs and changes.
pub(super) struct Desk<'a> {
    pub(super) state: &'a mut State,
    pub(super) defs: &'a Defs,
    pub(super) roster: &'a Roster,
    pub(super) outlook: Outlook,
    /// What each link took in, not handed out yet.
    pub(super) takings: IdVec<LinkId, Takings>,
    pub(super) passage: Passage,
}

/// What became of a trade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Booking {
    Sent,
    /// The market has enough by the time the goods would be there.
    Unwanted,
    /// This link, or a port that it leads to, has no room.
    Full(LinkId),
    /// The room that is left costs more than the market pays.
    TooDear,
    /// The owners cannot advance the charges.
    Unpaid,
}

impl Desk<'_> {
    /// Send as much as pays, fits below `ceiling`, and has owners who can advance the charges.
    pub(super) fn book(&mut self, network: &Network, trade: &Trade, ceiling: f64) -> Booking {
        let mut passage = std::mem::take(&mut self.passage);
        passage.plan_into(self.state, network, &trade.route);
        let booking = self.book_planned(network, trade, ceiling, &passage);
        self.passage = passage;
        booking
    }

    fn book_planned(
        &mut self,
        network: &Network,
        trade: &Trade,
        ceiling: f64,
        passage: &Passage,
    ) -> Booking {
        let (good, from, to) = (trade.good, trade.from, trade.to);
        let weight = self.defs.goods[good].tons_per_unit;
        let smallest = self.defs.economy.freight.smallest_shipment;

        let mut most = self.outlook.spare(from, good);
        if let Some((room, link)) = passage.room(ceiling) {
            if room < smallest {
                return Booking::Full(link);
            }
            most = most.min(room / weight);
        }
        let charge = passage.cost(self.defs, most * weight) * weight + trade.duty;
        let price = |node: NodeId| self.outlook.prices(good)[node];
        let landed = price(from) + charge;
        if landed >= price(to) {
            return Booking::TooDear;
        }
        let market = (to, good);
        let wanted = self
            .outlook
            .wanted(self.state, self.defs, market, landed, passage.days);
        most = most.min(wanted);
        if most * weight < smallest {
            return Booking::Unwanted;
        }
        let cargo = self.offers(trade, most, charge);
        let amount: f64 = cargo.iter().map(|parcel| parcel.amount).sum();
        if amount * weight < smallest {
            return Booking::Unpaid;
        }

        // At most what the owners were asked for above, since the links get no fuller.
        let freight = passage.cost(self.defs, amount * weight) * weight;
        for parcel in &cargo {
            let store = self.state.store_at(from, good, parcel.owner);
            *store = (*store - parcel.amount).max(0.0);
            let pounds = parcel.amount * (freight + trade.duty);
            spend(&mut self.state.buildings.cash[parcel.owner], pounds);
        }
        passage.reserve(
            self.state,
            self.defs,
            network,
            amount * weight,
            &mut self.takings,
        );
        let today = self.state.days_elapsed;
        let shipment = Shipment {
            good,
            from,
            to,
            departed: today,
            arrives: today + passage.days as u64,
            legs: passage.legs(today),
            cargo,
            freight: amount * freight,
            duty: self.pay_duty(trade, amount),
        };
        self.outlook.sent(today, &shipment);
        self.state.shipments.push(shipment);
        Booking::Sent
    }

    /// Every owner of the good at the origin sends the same share of its stock, or less if it
    /// cannot pay `charge` pounds per unit.
    fn offers(&self, trade: &Trade, amount: f64, charge: f64) -> Vec<Parcel> {
        let mut parcels = self.sellers(trade.from, trade.good);
        let stock: f64 = parcels.iter().map(|parcel| parcel.amount).sum();
        let share = (amount / stock).min(1.0);
        for Parcel { owner, amount } in &mut parcels {
            *amount = (*amount * share).min(self.state.buildings.cash[*owner] / charge);
        }
        parcels.retain(|parcel| parcel.amount > 0.0);
        parcels
    }

    fn sellers(&self, node: NodeId, good: GoodId) -> Vec<Parcel> {
        let mut parcels: Vec<Parcel> = self.roster.buildings[node]
            .iter()
            .filter_map(|&owner| {
                let amount = self.state.buildings.outputs[owner][good];
                (amount > 0.0).then_some(Parcel { owner, amount })
            })
            .collect();
        let depot = &self.state.nodes.depot[node];
        if !depot.is_empty() {
            let all = (good, BuildingId(0))..=(good, BuildingId(u32::MAX));
            for (&(_, owner), &amount) in depot.range(all) {
                if amount > 0.0 {
                    parcels.push(Parcel { owner, amount });
                }
            }
        }
        parcels
    }

    fn pay_duty(&mut self, trade: &Trade, amount: f64) -> Option<Duty> {
        let (partner, importer) = (
            self.state.governor(trade.from)?,
            self.state.governor(trade.to)?,
        );
        if partner == importer {
            return None;
        }
        let pounds = amount * trade.duty;
        self.state.countries.post_tariff(importer, pounds);
        Some(Duty {
            importer,
            partner,
            pounds,
        })
    }
}
