//! What the shipments of the last seven days add up to.

use std::collections::BTreeMap;

use defs::{Cause, CountryId, Defs, GoodId, IdVec, LinkId, NodeId, Term};

use super::links;
use crate::explain::Sum;
use crate::state::{Shipment, State};

/// Whether `day` is today or one of the six days before.
fn this_week(state: &State, day: u64) -> bool {
    day <= state.days_elapsed && day + 7 > state.days_elapsed
}

/// Units by the node at the other end.
type Units = BTreeMap<NodeId, f64>;
/// Pounds by country of origin and good.
type Duties = BTreeMap<(CountryId, GoodId), f64>;
type Tons = BTreeMap<GoodId, f64>;

/// What every shipment of the last seven days adds to, from one look at each.
pub(crate) struct Flows {
    arrived: IdVec<NodeId, IdVec<GoodId, Units>>,
    sent: IdVec<NodeId, IdVec<GoodId, Units>>,
    duties: IdVec<CountryId, Duties>,
    tons: IdVec<LinkId, Tons>,
}

impl Flows {
    pub(crate) fn new(state: &State, defs: &Defs) -> Self {
        let nowhere = || -> IdVec<NodeId, IdVec<GoodId, Units>> {
            let goods = || defs.goods.iter().map(|_| Units::new()).collect();
            state.nodes.owner.iter().map(|_| goods()).collect()
        };
        let countries = state.countries.treasury.iter();
        let mut flows = Self {
            arrived: nowhere(),
            sent: nowhere(),
            duties: countries.map(|_| Duties::new()).collect(),
            tons: state.links.level.iter().map(|_| Tons::new()).collect(),
        };
        for shipment in arrivals(state) {
            let units = &mut flows.arrived[shipment.to][shipment.good];
            *units.entry(shipment.from).or_insert(0.0) += shipment.amount();
        }
        for shipment in departures(state) {
            let units = &mut flows.sent[shipment.from][shipment.good];
            *units.entry(shipment.to).or_insert(0.0) += shipment.amount();
        }
        for (importer, origin, pounds) in duties(state) {
            *flows.duties[importer].entry(origin).or_insert(0.0) += pounds;
        }
        for (link, good, tons) in loads(state, defs) {
            *flows.tons[link].entry(good).or_insert(0.0) += tons;
        }
        flows
    }

    /// See [`explain_net_flow`].
    pub(crate) fn explain_net_flow(
        &self,
        node: NodeId,
        good: GoodId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        net_flow(&self.arrived[node][good], &self.sent[node][good], out)
    }

    /// See [`explain_tariff_revenue`].
    pub(crate) fn explain_tariff_revenue(
        &self,
        country: CountryId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        tariff_revenue(&self.duties[country], out)
    }

    /// See [`explain_link_load`].
    pub(crate) fn explain_link_load(
        &self,
        defs: &Defs,
        state: &State,
        link: LinkId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        load_by_good(defs, state, link, &self.tons[link], out)
    }
}

/// Shipments that arrived in the last seven days, in the order sent.
fn arrivals(state: &State) -> impl Iterator<Item = &Shipment> {
    let all = state.shipments.iter();
    all.filter(|shipment| this_week(state, shipment.arrives))
}

/// Shipments that left in the last seven days, in the order sent.
fn departures(state: &State) -> impl Iterator<Item = &Shipment> {
    let all = state.shipments.iter();
    all.filter(|shipment| this_week(state, shipment.departed))
}

/// Tariffs paid in the last weekly settlement: who received them, for goods from where, and how
/// many pounds. Goods leave on market days only, so a week holds one settlement.
fn duties(state: &State) -> impl Iterator<Item = (CountryId, (CountryId, GoodId), f64)> + '_ {
    departures(state).filter_map(|shipment| {
        let duty = shipment.duty?;
        Some((duty.importer, (duty.partner, shipment.good), duty.pounds))
    })
}

/// Tons that entered each link in the last seven days.
fn loads<'a>(state: &'a State, defs: &'a Defs) -> impl Iterator<Item = (LinkId, GoodId, f64)> + 'a {
    state.shipments.iter().flat_map(|shipment| {
        let good = shipment.good;
        let tons = shipment.amount() * defs.goods[good].tons_per_unit;
        let legs = shipment.legs.iter();
        let entered = legs.filter(|leg| this_week(state, leg.enters));
        entered.map(move |leg| (leg.link, good, tons))
    })
}

fn totals<K: Ord>(amounts: impl Iterator<Item = (K, f64)>) -> BTreeMap<K, f64> {
    let mut totals = BTreeMap::new();
    for (key, amount) in amounts {
        *totals.entry(key).or_insert(0.0) += amount;
    }
    totals
}

/// Units of `good` that arrived at a node in the last seven days, less those sent away.
pub(crate) fn explain_net_flow(
    state: &State,
    node: NodeId,
    good: GoodId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let arrived = arrivals(state).filter(|s| s.good == good && s.to == node);
    let sent = departures(state).filter(|s| s.good == good && s.from == node);
    let arrived = totals(arrived.map(|s| (s.from, s.amount())));
    net_flow(&arrived, &totals(sent.map(|s| (s.to, s.amount()))), out)
}

fn net_flow(arrived: &Units, sent: &Units, out: Option<&mut Vec<Term>>) -> f64 {
    let mut sum = Sum::new(out);
    for (from, amount) in arrived {
        sum.add(Cause::ArrivedFrom(*from), *amount);
    }
    for (to, amount) in sent {
        sum.add(Cause::SentTo(*to), -amount);
    }
    sum.total()
}

/// Pounds of tariffs a country received in the last weekly settlement.
pub(crate) fn explain_tariff_revenue(
    state: &State,
    country: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let ours = duties(state).filter(|(importer, ..)| *importer == country);
    let revenue = totals(ours.map(|(_, origin, pounds)| (origin, pounds)));
    tariff_revenue(&revenue, out)
}

fn tariff_revenue(revenue: &Duties, out: Option<&mut Vec<Term>>) -> f64 {
    let mut sum = Sum::new(out);
    for ((partner, good), pounds) in revenue {
        let (partner, good) = (*partner, *good);
        sum.add(Cause::TariffOn { partner, good }, *pounds);
    }
    sum.total()
}

/// Share of a link's capacity used by the cargo that entered it in the last seven days.
pub(crate) fn explain_link_load(
    defs: &Defs,
    state: &State,
    link: LinkId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let ours = loads(state, defs).filter(|(on, ..)| *on == link);
    let tons = totals(ours.map(|(_, good, tons)| (good, tons)));
    load_by_good(defs, state, link, &tons, out)
}

fn load_by_good(
    defs: &Defs,
    state: &State,
    link: LinkId,
    tons: &Tons,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let capacity = links::explain_link_capacity(defs, state, link, None);
    let all: f64 = tons.values().sum();
    let load = links::load(all, capacity);
    let mut sum = Sum::new(out);
    for (good, tons) in tons {
        sum.add(Cause::Cargo(*good), load * tons / all);
    }
    sum.total()
}

/// Capacity-weighted load across links touching a country's nodes, by link.
pub(crate) fn explain_national_freight_load(
    defs: &Defs,
    state: &State,
    country: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let touching: Vec<(LinkId, f64)> = state
        .links
        .level
        .ids()
        .filter_map(|link| {
            let def = &defs.scenario.links[link];
            let ours = state.nodes.owner[def.from] == Some(country)
                || state.nodes.owner[def.to] == Some(country);
            ours.then(|| (link, links::explain_link_capacity(defs, state, link, None)))
        })
        .collect();
    let total_capacity: f64 = touching.iter().map(|(_, cap)| *cap).sum();
    let mut sum = Sum::new(out);
    if total_capacity > 0.0 {
        for (link, capacity) in touching {
            let load = links::link_load(defs, state, link);
            let share = capacity * load / total_capacity;
            if share > 0.0 {
                sum.add(Cause::Link(link), share);
            }
        }
    }
    sum.total()
}
