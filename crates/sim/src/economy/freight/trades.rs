//! One good on its way from one market to another, and what it has to wait for.

use defs::{Defs, GoodId, LinkPriority, NodeId};

use super::suppliers::Hop;
use crate::state::State;

/// Bringing one good from one market to another.
#[derive(Clone, Debug)]
pub(super) struct Trade {
    pub(super) good: GoodId,
    pub(super) from: NodeId,
    pub(super) to: NodeId,
    /// Pounds of tariff per unit.
    pub(super) duty: f64,
    /// In the order travelled.
    pub(super) route: Vec<Hop>,
}

impl Trade {
    /// Whether a link on the way is to carry other goods first.
    pub(super) fn is_held_up(&self, state: &State, defs: &Defs) -> bool {
        let mut priorities = self.route.iter().map(|hop| state.links.priority[hop.link]);
        priorities.any(|priority| !carries_first(defs, priority, self.good))
    }
}

fn carries_first(defs: &Defs, priority: LinkPriority, good: GoodId) -> bool {
    match priority {
        LinkPriority::Profit => true,
        LinkPriority::Necessities => defs
            .professions
            .iter()
            .any(|profession| profession.basic_needs.iter().any(|need| need.good == good)),
        LinkPriority::Materials => defs
            .methods
            .iter()
            .any(|method| method.inputs.iter().any(|input| input.good == good)),
    }
}
