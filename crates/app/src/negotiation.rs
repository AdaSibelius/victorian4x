//! The power the player has picked on F10, and what the player is about to demand of it.

use defs::{CountryId, Demand, Demands};

/// UI-only. Nothing in here has been ordered.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Negotiation {
    power: Option<CountryId>,
    demands: Vec<Demand>,
}

impl Negotiation {
    pub fn power(&self) -> Option<CountryId> {
        self.power
    }

    /// Demands on one power say nothing about another.
    pub fn pick(&mut self, power: CountryId) {
        if self.power != Some(power) {
            self.power = Some(power);
            self.demands.clear();
        }
    }

    pub fn is_demanded(&self, demand: Demand) -> bool {
        self.demands.contains(&demand)
    }

    pub fn is_full(&self) -> bool {
        self.demands.len() == Demands::MOST
    }

    /// Demand it, or no longer. A node is demanded only once: as a whole, or for its port.
    pub fn toggle(&mut self, demand: Demand) {
        let demanded = self.is_demanded(demand);
        let same_node = |other: &Demand| demand.node().is_some() && other.node() == demand.node();
        self.demands
            .retain(|other| *other != demand && !same_node(other));
        if !demanded && !self.is_full() {
            self.demands.push(demand);
        }
    }

    /// Drop what can no longer be demanded, because it changed hands.
    pub fn keep(&mut self, demandable: &[Demand]) {
        self.demands.retain(|demand| demandable.contains(demand));
    }

    pub fn demands(&self) -> Demands {
        Demands::new(&self.demands).expect("toggle adds no more than fit")
    }
}

#[cfg(test)]
mod tests {
    use defs::NodeId;

    use super::*;

    #[test]
    fn a_node_is_demanded_once_and_never_more_than_four_things() {
        let mut draft = Negotiation::default();
        draft.pick(CountryId(1));
        let node = NodeId(0);
        draft.toggle(Demand::Cession(node));
        draft.toggle(Demand::TreatyPort(node));
        assert!(draft.demands().iter().eq([Demand::TreatyPort(node)]));
        for node in 1..6 {
            draft.toggle(Demand::Cession(NodeId(node)));
        }
        assert_eq!(draft.demands().iter().count(), 4);
        draft.pick(CountryId(1));
        assert!(draft.is_full());
        draft.pick(CountryId(2));
        assert_eq!(draft.demands(), Demands::default());
    }
}
