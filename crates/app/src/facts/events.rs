//! What happened, in words, and what it happened to.

use defs::Interrupt;

use super::Facts;
use crate::selection::Subject;

impl Facts<'_> {
    pub fn event(self, event: Interrupt) -> String {
        let (treaties, wars) = (&self.snapshot.treaties, &self.snapshot.wars);
        let pact = |id| {
            let row = &treaties[id];
            let [first, second] = row.countries.map(|country| self.country(country));
            (self.terms(row.terms).to_lowercase(), first, second)
        };
        let sides = |id| {
            let row = &wars[id];
            [0, 1].map(|side| self.members(row, side))
        };
        match event {
            Interrupt::NewYear => "A new year begins.".to_owned(),
            Interrupt::PactProposed(id) => {
                let (terms, first, second) = pact(id);
                format!("{first} offers {second} a {terms}.")
            }
            Interrupt::PactSigned(id) => {
                let (terms, first, second) = pact(id);
                format!("{first} and {second} sign a {terms}.")
            }
            Interrupt::PactRefused(id) => {
                let (terms, first, second) = pact(id);
                format!("Nothing comes of the {terms} that {first} offered {second}.")
            }
            Interrupt::TreatyEnded(id) => format!("No longer in force: {}.", self.treaty(id)),
            Interrupt::DemandsMade(id) => {
                let [first, second] = sides(id);
                let demands = self.demands(&wars[id].sides[0].demands());
                format!("{first} makes demands of {second}: {demands}.")
            }
            Interrupt::WarDeclared(id) => {
                let [first, second] = sides(id);
                format!("War between {first} and {second}.")
            }
            Interrupt::PeaceOffered { war, by } => {
                let offer = wars[war]
                    .side_of(by)
                    .and_then(|side| wars[war].sides[side].offer);
                let terms = offer.map_or_else(String::new, |offer| {
                    format!(" It asks for: {}.", self.bargain(&offer))
                });
                format!("{} offers peace.{terms}", self.country(by))
            }
            Interrupt::PeaceSigned(id) => {
                let [first, second] = sides(id);
                format!("{first} and {second} settle their conflict.")
            }
            Interrupt::CalledToArms { war, ally } => {
                let row = &wars[war];
                let caller = row.sides.iter().find(|side| side.called.contains(&ally));
                let caller = caller.map_or("An ally", |side| self.country(side.members[0]));
                format!("{caller} calls {} for help.", self.country(ally))
            }
            Interrupt::CallRefused { by, .. } => {
                format!("{} leaves its ally alone.", self.country(by))
            }
            Interrupt::SideJoined { war, by } => {
                let side = wars[war].side_of(by).unwrap_or(0);
                let leader = self.country(self.leader(war, side));
                format!("{} takes the side of {leader}.", self.country(by))
            }
            Interrupt::DemandAdded { war, by } => {
                let mut claims = wars[war].sides.iter().flat_map(|side| &side.claims);
                let theirs = claims.rfind(|claim| claim.by == by);
                let demand = theirs.map_or_else(String::new, |claim| self.demand(claim.demand));
                format!("{} demands more: {demand}.", self.country(by))
            }
            Interrupt::ConferenceCalled { by, .. } => {
                format!("{} calls a conference to avoid a war.", self.country(by))
            }
            Interrupt::DealOffered { war, by } => {
                let side = wars[war].side_of(by).unwrap_or(0);
                let offer = wars[war].sides[side].offer;
                let terms = offer.map_or_else(String::new, |offer| self.bargain(&offer));
                format!("{} would sign: {terms}.", self.country(by))
            }
            Interrupt::DealSigned(id) => {
                let [first, second] = [0, 1].map(|side| self.country(self.leader(id, side)));
                format!("{first} and {second} agree. Their allies are asked.")
            }
            Interrupt::DealRefused { by, .. } => {
                format!(
                    "{} does not give up what was signed away.",
                    self.country(by)
                )
            }
            Interrupt::NodeTaken { node, by } => {
                format!("{} takes {}.", self.country(by), self.node(node))
            }
            Interrupt::FrontierClaimed { node, by } => {
                format!(
                    "{} founds a colony at {}.",
                    self.country(by),
                    self.node(node)
                )
            }
            Interrupt::ColonyEstablished { node, by } => {
                format!("{} now belongs to {}.", self.node(node), self.country(by))
            }
            Interrupt::Bankrupt(country) => format!(
                "{} is bankrupt. Its lenders lose a part of their money.",
                self.country(country)
            ),
        }
    }

    /// `None` for what concerns nothing in particular.
    pub fn event_subject(self, event: Interrupt) -> Option<Subject> {
        Some(match event {
            Interrupt::NewYear => return None,
            Interrupt::PactProposed(id)
            | Interrupt::PactSigned(id)
            | Interrupt::PactRefused(id)
            | Interrupt::TreatyEnded(id) => Subject::Treaty(id),
            Interrupt::DemandsMade(id)
            | Interrupt::WarDeclared(id)
            | Interrupt::PeaceOffered { war: id, .. }
            | Interrupt::CalledToArms { war: id, .. }
            | Interrupt::CallRefused { war: id, .. }
            | Interrupt::SideJoined { war: id, .. }
            | Interrupt::DemandAdded { war: id, .. }
            | Interrupt::ConferenceCalled { war: id, .. }
            | Interrupt::DealOffered { war: id, .. }
            | Interrupt::DealSigned(id)
            | Interrupt::DealRefused { war: id, .. }
            | Interrupt::PeaceSigned(id) => Subject::War(id),
            Interrupt::NodeTaken { node, .. }
            | Interrupt::FrontierClaimed { node, .. }
            | Interrupt::ColonyEstablished { node, .. } => Subject::Node(node),
            Interrupt::Bankrupt(country) => Subject::Country(country),
        })
    }

    /// A pact, or the offer or end of one, in which the player has no part.
    pub fn is_foreign_pact(self, event: Interrupt) -> bool {
        let is_pact = matches!(self.event_subject(event), Some(Subject::Treaty(_)));
        is_pact && self.player().is_some() && !self.concerns_us(event)
    }

    /// Whether the player has a part in it. What concerns nothing in particular concerns everyone.
    pub fn concerns_us(self, event: Interrupt) -> bool {
        let Some(player) = self.player() else {
            return false;
        };
        let snapshot = self.snapshot;
        if let Interrupt::NodeTaken { node, by } = event {
            return by == player || self.is_ours(node);
        }
        match self.event_subject(event) {
            Some(Subject::Treaty(id)) => snapshot.treaties[id].countries.contains(&player),
            Some(Subject::War(id)) => snapshot.wars[id].side_of(player).is_some(),
            _ => true,
        }
    }
}
