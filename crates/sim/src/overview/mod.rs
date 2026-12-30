//! The derivations that have to search the whole world, for whoever wants all of them at once
//! (ADR-054).

mod companies;
mod crises;
mod disputes;

use std::collections::BTreeMap;
use std::ops::Deref;

use defs::{
    CountryId, GoodId, IdVec, IgId, LinkId, Livelihood, NodeId, Pact, PopId, Posting, Term,
    TreatyId, WarId,
};

use crate::diplomacy::Standing;
use crate::economy::companies::Holdings;
use crate::economy::{self, Flows, Roster};
use crate::state::State;
use crate::war::{Reach, Stakes, Standoff};
use crate::{diplomacy, government, World};

/// A world, and an index of who and what is where, whose it is, and what moved this week. Its own
/// `explain_*` give the same as those of [`World`], and all others are those of the world.
pub struct Overview<'w> {
    world: &'w World,
    roster: Roster,
    flows: Flows,
    holdings: Holdings,
    ports: IdVec<NodeId, bool>,
    nodes: IdVec<CountryId, Vec<NodeId>>,
    citizens: IdVec<CountryId, Vec<PopId>>,
    /// By importer and partner, in either order.
    trade_pacts: IdVec<CountryId, IdVec<CountryId, Option<TreatyId>>>,
    /// Fighting power.
    power: IdVec<CountryId, f64>,
    reach: Reach,
    standing: Standing,
    /// Of the conflicts that have not come to war.
    stakes: BTreeMap<WarId, Stakes>,
    /// By who makes demands or offers, and to whom.
    pairs: IdVec<CountryId, IdVec<CountryId, Pair>>,
}

struct Pair {
    relations: f64,
    standoff: Standoff,
    /// All people under the laws of those who would have to grant a demand.
    people: f64,
}

impl Deref for Overview<'_> {
    type Target = World;

    fn deref(&self) -> &World {
        self.world
    }
}

impl<'w> Overview<'w> {
    pub fn new(world: &'w World) -> Self {
        let (state, defs) = (&world.state, &world.defs);
        let countries = || state.countries.treasury.ids();
        let roster = Roster::new(state);
        let mut nodes: IdVec<_, _> = countries().map(|_| Vec::new()).collect();
        for node in state.nodes.owner.ids() {
            if let Some(owner) = state.nodes.owner[node] {
                nodes[owner].push(node);
            }
        }
        let mut citizens: IdVec<_, _> = countries().map(|_| Vec::new()).collect();
        for pop in state.pops.node.ids() {
            if let Some(owner) = state.nodes.owner[state.pops.node[pop]] {
                citizens[owner].push(pop);
            }
        }
        let trade_pact = |a, b| state.diplomacy.pact(a, b, Pact::Trade);
        // Few of the sides differ, since most countries bring the same allies against anyone.
        let mut people_of: BTreeMap<Vec<CountryId>, f64> = BTreeMap::new();
        let power: IdVec<CountryId, f64> = countries()
            .map(|country| world.explain_national_power(country, None))
            .collect();
        let reach = Reach::new(state, defs);
        let mut pair = |a, b| {
            let relations = world.explain_relations(a, b, None);
            let standoff = Standoff::new(state, defs, &reach, [a, b], relations);
            let members = &standoff.sides[1];
            let people = match people_of.get(members) {
                Some(people) => *people,
                None => {
                    let people = people_among(state, &citizens, members);
                    people_of.insert(members.clone(), people);
                    people
                }
            };
            Pair {
                relations,
                standoff,
                people,
            }
        };
        let pairs = countries()
            .map(|a| countries().map(|b| pair(a, b)).collect())
            .collect();
        Self {
            world,
            flows: Flows::new(state, defs),
            holdings: Holdings::new(state, defs),
            ports: economy::ports(defs, state, &roster),
            roster,
            nodes,
            citizens,
            trade_pacts: countries()
                .map(|a| countries().map(|b| trade_pact(a, b)).collect())
                .collect(),
            pairs,
            stakes: state
                .diplomacy
                .plays()
                .map(|war| (war, Stakes::new(state, defs, &reach, war)))
                .collect(),
            standing: Standing::new(state, defs),
            power,
            reach,
        }
    }

    pub fn explain_stock(&self, node: NodeId, good: GoodId, out: Option<&mut Vec<Term>>) -> f64 {
        let local = self.roster.buildings[node].iter().copied();
        economy::explain_stock(&self.state, node, local, good, out)
    }

    pub fn explain_net_flow(&self, node: NodeId, good: GoodId, out: Option<&mut Vec<Term>>) -> f64 {
        self.flows.explain_net_flow(node, good, out)
    }

    pub fn explain_link_load(&self, link: LinkId, out: Option<&mut Vec<Term>>) -> f64 {
        self.flows
            .explain_link_load(&self.defs, &self.state, link, out)
    }

    pub fn explain_node_standard_of_living(
        &self,
        node: NodeId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let pops = &self.roster.pops[node];
        economy::explain_node_standard_of_living(&self.state, &self.defs, pops, out)
    }

    pub fn explain_unemployment(&self, pop: PopId, out: Option<&mut Vec<Term>>) -> f64 {
        let node = self.state.pops.node[pop];
        let local = self.roster.buildings[node].iter().copied();
        let neighbors = self.roster.pops[node].iter().copied();
        economy::explain_unemployment(&self.state, &self.defs, pop, local, neighbors, out)
    }

    pub fn explain_national_unemployment(
        &self,
        country: CountryId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let citizens = &self.citizens[country];
        let unemployment = |pop| self.explain_unemployment(pop, None);
        economy::explain_national_unemployment(&self.state, &self.defs, citizens, unemployment, out)
    }

    pub fn explain_living(
        &self,
        country: CountryId,
        living: Livelihood,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let citizens = &self.citizens[country];
        economy::explain_living(&self.state, &self.defs, citizens, living, out)
    }

    pub fn explain_group_real_wage(
        &self,
        country: CountryId,
        group: IgId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let citizens = self.citizens[country].iter().copied();
        government::explain_group_real_wage(&self.state, &self.defs, citizens, group, out)
    }

    pub fn explain_group_living(
        &self,
        country: CountryId,
        group: IgId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let citizens = self.citizens[country].iter().copied();
        government::explain_group_living(&self.state, &self.defs, citizens, group, out)
    }

    pub fn explain_tariff_revenue(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        self.flows.explain_tariff_revenue(country, out)
    }

    pub fn explain_posting(
        &self,
        country: CountryId,
        posting: Posting,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        match posting {
            Posting::Tariffs => self.explain_tariff_revenue(country, out),
            _ => self.world.explain_posting(country, posting, out),
        }
    }

    pub fn explain_tariff_rate(
        &self,
        importer: CountryId,
        partner: CountryId,
        good: GoodId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let rate = self.state.countries.tariffs[importer][partner][good];
        let pact = self.trade_pacts[importer][partner];
        diplomacy::explain_after_pact(&self.defs, rate, pact, out)
    }

    pub fn explain_average_tariff(
        &self,
        country: CountryId,
        good: GoodId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let rate = |partner| self.explain_tariff_rate(country, partner, good, None);
        government::explain_average_tariff(&self.state, country, good, rate, out)
    }
}

/// All people of these countries, added up in the order of the pops, as a search does: another
/// order would round differently.
fn people_among(
    state: &State,
    citizens: &IdVec<CountryId, Vec<PopId>>,
    countries: &[CountryId],
) -> f64 {
    let pops = countries.iter().flat_map(|country| &citizens[*country]);
    let mut pops: Vec<PopId> = pops.copied().collect();
    pops.sort();
    pops.iter()
        .fold(0.0, |sum, pop| sum + state.pops.size[*pop])
}
