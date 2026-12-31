//! The search for suppliers, compared with a slow and simple one on random maps while sellers sell
//! out and links fill up and are opened again.

mod maps;

use std::sync::Arc;

use defs::{CountryId, Defs, GoodId, Id, LinkDef, LinkId, NodeId};
use rand_chacha::rand_core::SeedableRng;
use rand_chacha::ChaCha8Rng;

use maps::{below, random_defs, shuffle_borders};

use super::network::Network;
use super::outlook::Outlook;
use super::standing::Place;
use super::suppliers::{Answer, Hop, Offer, Suppliers};
use super::terms::Map;
use crate::diplomacy::Borders;
use crate::economy::roster::Roster;
use crate::state::State;
use crate::World;

const LINKS: usize = 26;
const GOOD: GoodId = GoodId(0);
const CEILING: f64 = 1.0;

struct Trial {
    dice: ChaCha8Rng,
    defs: Defs,
    state: State,
    map: Map,
    suppliers: Suppliers,
    sellers: Vec<NodeId>,
    barred: Vec<LinkId>,
}

impl Trial {
    fn new(seed: u64, tariffs: bool) -> Self {
        let mut dice = ChaCha8Rng::seed_from_u64(seed);
        let defs = random_defs(&mut dice);
        let mut state = World::new(Arc::new(defs.clone()), seed).state;
        shuffle_borders(&mut state, &mut dice, tariffs);
        for market in &mut *state.nodes.market {
            market.price[GOOD] = 5.0 + below(&mut dice, 100) as f64 / 10.0;
        }
        let nodes = state.nodes.owner.ids();
        let sellers = nodes.filter(|_| below(&mut dice, 2) == 0).collect();
        Self::with(defs, state, sellers, dice)
    }

    fn with(defs: Defs, state: State, sellers: Vec<NodeId>, dice: ChaCha8Rng) -> Self {
        let roster = Roster::new(&state);
        let borders = Borders::new(&state, &defs);
        let mut network = Network::new(&state, &defs, &roster, &borders);
        network.update(&state, &defs, CEILING, state.links.level.ids());
        let map = Map { borders, network };
        let outlook = Outlook::new(&state, &defs, &roster);
        let tons = defs.goods[GOOD].tons_per_unit;
        let limit = outlook
            .prices(GOOD)
            .iter()
            .map(|p| p / tons)
            .fold(0.0, f64::max);
        let suppliers = Suppliers::new(&defs, &outlook, GOOD, &sellers, &map, limit);
        Self {
            dice,
            defs,
            state,
            map,
            suppliers,
            sellers,
            barred: Vec::new(),
        }
    }

    /// Pounds per ton.
    fn price(&self, node: NodeId) -> f64 {
        self.state.nodes.market[node].price[GOOD] / self.defs.goods[GOOD].tons_per_unit
    }

    fn rate(&self, link: LinkId) -> f64 {
        if self.barred.contains(&link) {
            f64::INFINITY
        } else {
            self.map.network.now(link)
        }
    }

    /// Whether goods of a seller may go from a node to a neighboring one.
    fn may_go(&self, seller: NodeId, from: NodeId, to: NodeId) -> bool {
        let borders = &self.map.borders;
        let [origin, here, there] = [seller, from, to].map(|node| borders.holder(node));
        !borders.at_war(origin, there) && (here == there || borders.lets_through(origin, here))
    }

    /// The cheapest that a market can get, in pounds per ton: over and over, every link is tried
    /// for the goods of every seller.
    fn cheapest(&self, market: NodeId) -> f64 {
        let landed = self.sellers.iter().filter(|seller| **seller != market);
        let landed = landed.map(|seller| {
            let mut freight = vec![f64::INFINITY; self.state.nodes.owner.len()];
            freight[seller.index()] = 0.0;
            for _ in 0..freight.len() {
                for link in self.state.links.level.ids() {
                    for (from, to) in self.map.network.ends(link) {
                        let there = freight[from.index()] + self.rate(link);
                        if there < freight[to.index()] && self.may_go(*seller, from, to) {
                            freight[to.index()] = there;
                        }
                    }
                }
            }
            freight[market.index()] + self.price(*seller) * (1.0 + self.duty(*seller, market))
        });
        landed.fold(f64::INFINITY, f64::min)
    }

    fn duty(&self, seller: NodeId, market: NodeId) -> f64 {
        self.map.borders.duty_rate(GOOD, seller, market)
    }

    /// The best offer that a market ends up with, and its way, if that earns anything.
    fn offer(&mut self, market: NodeId) -> Option<(Offer, Vec<Hop>)> {
        let places: Vec<Place> = self.suppliers.standing().at(market).collect();
        let offers = places.into_iter().filter_map(|place| self.offer_at(place));
        offers.min_by(|(a, _), (b, _)| a.landed.total_cmp(&b.landed))
    }

    fn offer_at(&mut self, place: Place) -> Option<(Offer, Vec<Hop>)> {
        let pays = self.price(self.suppliers.standing().node_of(place));
        loop {
            let Answer::Offer(offer) = self.suppliers.ask(&self.map, place, 0.0) else {
                return None;
            };
            if offer.landed >= pays {
                return None;
            }
            if let Some(route) = self.suppliers.route(&self.map, &offer) {
                return Some((offer, route));
            }
        }
    }

    /// Something that happens while trades are booked, or between two rounds of them.
    fn change(&mut self) {
        let link = LinkId(below(&mut self.dice, LINKS) as u32);
        match below(&mut self.dice, 4) {
            0 if self.sellers.len() > 1 => {
                let index = below(&mut self.dice, self.sellers.len());
                self.suppliers.sold_out(self.sellers.remove(index));
            }
            1 => {
                self.barred.push(link);
                self.suppliers.bar(link);
            }
            2 => {
                self.barred.clear();
                self.suppliers.reopen(&self.map, &[]);
            }
            _ => {
                let capacity = self.defs.link_modes[self.defs.scenario.links[link].mode]
                    .capacity_per_level
                    * f64::from(self.state.links.level[link]);
                self.state.links.traffic[link].book(0, 0.4 * capacity);
                let map = &mut self.map;
                map.network.update(&self.state, &self.defs, CEILING, [link]);
            }
        }
    }

    /// Whether the offer adds up: a seller that still sells, a way that its goods may take, and
    /// what they cost at its end.
    fn check(&self, market: NodeId, offer: &Offer, route: &[Hop]) {
        assert!(self.sellers.contains(&offer.seller));
        let (mut at, mut landed) = (offer.seller, self.price(offer.seller));
        for hop in route {
            assert_eq!(hop.from, at);
            assert!(self.may_go(offer.seller, hop.from, hop.to), "{hop:?}");
            landed += self.rate(hop.link);
            at = hop.to;
        }
        assert_eq!(at, market);
        landed += self.price(offer.seller) * self.duty(offer.seller, market);
        assert!((offer.landed - landed).abs() < 1e-9, "{offer:?}: {landed}");
    }
}

#[test]
fn every_market_finds_its_cheapest_supplier_whatever_changes() {
    let (mut found, mut longest) = (0, 0);
    for seed in 0..40 {
        let mut trial = Trial::new(seed, false);
        for change in 0..12 {
            for market in trial.state.nodes.owner.ids() {
                let cheapest = trial.cheapest(market);
                match trial.offer(market) {
                    Some((offer, route)) => {
                        trial.check(market, &offer, &route);
                        let difference = (offer.landed - cheapest).abs();
                        assert!(
                            difference < 1e-9,
                            "seed {seed}, change {change}: {cheapest}"
                        );
                        found += 1;
                        longest = longest.max(route.len());
                    }
                    None => assert!(
                        cheapest > trial.price(market) - 1e-9,
                        "seed {seed}, change {change}: {market:?} gets nothing for {cheapest}"
                    ),
                }
            }
            for _ in 0..=below(&mut trial.dice, 3) {
                trial.change();
            }
        }
    }
    assert!(found > 1_000, "only {found} offers");
    assert!(longest > 3, "no way has more than {longest} links");
}

/// A cheaper seller can be the dearer one behind a border, where tariffs depend on the price. The
/// search may miss that, but what it offers has to be true.
#[test]
fn offers_add_up_when_there_are_tariffs() {
    let (mut found, mut cheapest_found) = (0, 0);
    for seed in 0..40 {
        let mut trial = Trial::new(seed, true);
        for _ in 0..12 {
            for market in trial.state.nodes.owner.ids() {
                let Some((offer, route)) = trial.offer(market) else {
                    continue;
                };
                trial.check(market, &offer, &route);
                found += 1;
                cheapest_found += u32::from(offer.landed < trial.cheapest(market) + 1e-9);
            }
            for _ in 0..=below(&mut trial.dice, 3) {
                trial.change();
            }
        }
    }
    assert!(found > 1_000, "only {found} offers");
    assert!(
        cheapest_found > found * 95 / 100,
        "{cheapest_found} of {found}"
    );
}

/// Two sellers in one country, and a market behind its border. When the seller of dearer goods gets
/// a cheap link, it becomes the cheapest one at the border, but not beyond, where a tariff of half
/// the price is due.
#[test]
fn a_new_supplier_on_the_way_changes_the_offers_behind_it() {
    let mut dice = ChaCha8Rng::seed_from_u64(0);
    let mut defs = random_defs(&mut dice);
    let road = defs.scenario.links[LinkId(0)].clone();
    defs.link_modes[road.mode].cost_per_ton_km = 0.1;
    let [cheap, dear, border, market] = [0, 1, 2, 3].map(NodeId);
    let link = |from, to, distance_km| LinkDef {
        from,
        to,
        distance_km,
        ..road.clone()
    };
    let links = [
        link(cheap, border, 200.0),
        link(dear, border, 1.0),
        link(border, market, 1.0),
    ];
    defs.scenario.links = links.into_iter().collect();
    let mut state = World::new(Arc::new(defs.clone()), 0).state;
    let [ours, theirs] = [0, 1].map(CountryId);
    state.countries.tariffs[theirs][ours][GOOD] = 0.5;
    for (node, owner, price) in [
        (cheap, ours, 10.0),
        (dear, ours, 28.0),
        (border, ours, 90.0),
        (market, theirs, 90.0),
    ] {
        state.nodes.owner[node] = Some(owner);
        state.nodes.market[node].price[GOOD] = price;
    }
    let mut trial = Trial::with(defs, state, vec![cheap, dear], dice);

    let near = LinkId(1);
    trial.barred.push(near);
    trial.suppliers.bar(near);
    for (seller, landed) in [(cheap, 10.0 + 20.0), (dear, 28.0 + 0.1)] {
        let (offer, _) = trial.offer(border).expect("it pays far more");
        assert_eq!(offer.seller, seller);
        assert!((offer.landed - landed).abs() < 1e-9, "{offer:?}");
        let (offer, route) = trial.offer(market).expect("it pays far more");
        trial.check(market, &offer, &route);
        trial.barred.clear();
        trial.suppliers.reopen(&trial.map, &[]);
    }
}
