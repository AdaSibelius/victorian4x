//! The yearly crop yield of each node.

use defs::Defs;
use rand_chacha::rand_core::Rng;
use rand_chacha::ChaCha8Rng;

use crate::state::State;

/// The mean of two uniform draws, so that near-normal years are the most common.
pub(super) fn draw(state: &mut State, defs: &Defs) {
    let spread = defs.economy.harvest.spread;
    for node in state.nodes.harvest.ids() {
        let deviation = uniform(&mut state.rng) + uniform(&mut state.rng) - 1.0;
        state.nodes.harvest[node] = 1.0 + spread * deviation;
    }
}

/// From 0 up to but excluding 1, in steps of 2^-53: the precision of an f64.
fn uniform(rng: &mut ChaCha8Rng) -> f64 {
    const STEPS: f64 = (1_u64 << 53) as f64;
    (rng.next_u64() >> 11) as f64 / STEPS
}
