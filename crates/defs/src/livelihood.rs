//! The ways to make a living.

use serde::{Deserialize, Serialize};

/// What a worker's family lives on. Whoever has none of these has no living at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Livelihood {
    /// Hired by a building, whether a business or the state runs it.
    Job,
    /// Paid by the state to govern.
    Office,
    Army,
    /// Works for the people of the place: servants, repairs, small trades.
    Service,
    /// A plot of their own.
    Land,
    /// Dividends.
    Property,
    /// Moves goods on roads, rails, and ships.
    Transport,
    /// Works on a building site.
    Building,
    /// A plot for which rent is owed.
    Rented,
    /// A plot that they cannot leave, and for which dues are owed.
    Serfdom,
    /// Their keep, for work that nobody pays them for.
    Slavery,
}

impl Livelihood {
    pub const ALL: [Self; 11] = [
        Self::Job,
        Self::Office,
        Self::Army,
        Self::Service,
        Self::Land,
        Self::Property,
        Self::Transport,
        Self::Building,
        Self::Rented,
        Self::Serfdom,
        Self::Slavery,
    ];
}
