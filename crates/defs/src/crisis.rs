//! The numbers behind who takes sides in a conflict, and what its leaders sign to avoid a war.

use serde::{Deserialize, Serialize};

use crate::{CountryId, WarId};

/// A side is named by the country that leads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CrisisMeasure {
    /// Fighting power that a country can bring to where the conflict is.
    PowerAt { war: WarId, country: CountryId },
    /// The same for all members of a side.
    PowerOfSide { war: WarId, leader: CountryId },
    /// How much `country` wants to join the side that `leader` leads. From 0 on, it does.
    Backing {
        war: WarId,
        leader: CountryId,
        country: CountryId,
    },
    /// What it is worth to a side to go home with nothing, against the odds of a war.
    Settlement { war: WarId, leader: CountryId },
    /// The same with what the other side offers. It signs from 0 on.
    Offer { war: WarId, leader: CountryId },
    /// Days that members have to agree to a deal that their leader signed.
    AnswerDays { war: WarId },
    /// How ready `country` is to give up what the leader of its side signed away.
    Agreement { war: WarId, country: CountryId },
    /// Points by which a war has worn out a side.
    Exhaustion { war: WarId, leader: CountryId },
}

impl CrisisMeasure {
    pub fn war(self) -> WarId {
        match self {
            Self::PowerAt { war, .. }
            | Self::PowerOfSide { war, .. }
            | Self::Backing { war, .. }
            | Self::Settlement { war, .. }
            | Self::Offer { war, .. }
            | Self::AnswerDays { war }
            | Self::Exhaustion { war, .. }
            | Self::Agreement { war, .. } => war,
        }
    }
}
