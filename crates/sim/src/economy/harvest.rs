//! The yearly crop yield of each node.

use defs::Defs;

use crate::dice::uniform;
use crate::state::State;

/// The mean of two uniform draws, so that near-normal years are the most common.
pub(super) fn draw(state: &mut State, defs: &Defs) {
    let spread = defs.economy.harvest.spread;
    for node in state.nodes.harvest.ids() {
        let deviation = uniform(&mut state.rng) + uniform(&mut state.rng) - 1.0;
        state.nodes.harvest[node] = 1.0 + spread * deviation;
    }
}
