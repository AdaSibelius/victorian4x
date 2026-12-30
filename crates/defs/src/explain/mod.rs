//! Derivations: how a displayed number came about, as terms that add up to it.

mod cause;
mod concert;
mod corporate;

use serde::{Deserialize, Serialize};

pub use cause::Cause;
pub use concert::Concert;
pub use corporate::Corporate;

/// One line of a derivation. The amounts of all lines sum to the explained value.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Term {
    pub cause: Cause,
    /// Set when the cause multiplies everything above it; `amount` is what that changed.
    pub factor: Option<f64>,
    pub amount: f64,
}
