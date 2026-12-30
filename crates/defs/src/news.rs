//! What happened that a player may have to know about.

use serde::{Deserialize, Serialize};

use crate::{CountryId, Date, NodeId, TreatyId, WarId};

/// Something that happened, for the event log. One that the player has to know about ends
/// [`TickSpeed::RunToInterrupt`], and an urgent one pauses at every speed. Saves store the variant's position: add new variants at the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Interrupt {
    NewYear,
    PactProposed(TreatyId),
    PactSigned(TreatyId),
    /// Turned down, taken back, or left without an answer for too long.
    PactRefused(TreatyId),
    /// Broken, given up, or run out.
    TreatyEnded(TreatyId),
    DemandsMade(WarId),
    WarDeclared(WarId),
    PeaceOffered {
        war: WarId,
        by: CountryId,
    },
    /// One side gave in before the war, or both agreed on a peace.
    PeaceSigned(WarId),
    /// Taken from the enemy, or taken back.
    NodeTaken {
        node: NodeId,
        by: CountryId,
    },
    FrontierClaimed {
        node: NodeId,
        by: CountryId,
    },
    /// A colony is done, and its node belongs to the country that founded it.
    ColonyEstablished {
        node: NodeId,
        by: CountryId,
    },
    /// A country did not pay the interest on its bonds for too long.
    Bankrupt(CountryId),
    /// An ally is asked for help in a conflict.
    CalledToArms {
        war: WarId,
        ally: CountryId,
    },
    /// Refused, or left without an answer until the war began.
    CallRefused {
        war: WarId,
        by: CountryId,
    },
    SideJoined {
        war: WarId,
        by: CountryId,
    },
    DemandAdded {
        war: WarId,
        by: CountryId,
    },
    ConferenceCalled {
        war: WarId,
        by: CountryId,
    },
    DealOffered {
        war: WarId,
        by: CountryId,
    },
    /// The leaders agreed, and those who would have to give something up are asked.
    DealSigned(WarId),
    /// A member of a side did not give up what the leaders had agreed on.
    DealRefused {
        war: WarId,
        by: CountryId,
    },
}

impl Interrupt {
    /// Whether a player that it concerns should decide something before another day passes.
    pub fn is_urgent(self) -> bool {
        match self {
            Self::DemandsMade(_)
            | Self::WarDeclared(_)
            | Self::PeaceOffered { .. }
            | Self::NodeTaken { .. }
            | Self::CalledToArms { .. }
            | Self::DemandAdded { .. }
            | Self::ConferenceCalled { .. }
            | Self::DealOffered { .. }
            | Self::DealSigned(_) => true,
            Self::NewYear
            | Self::PactProposed(_)
            | Self::PactSigned(_)
            | Self::PactRefused(_)
            | Self::TreatyEnded(_)
            | Self::PeaceSigned(_)
            | Self::FrontierClaimed { .. }
            | Self::ColonyEstablished { .. }
            | Self::Bankrupt(_)
            | Self::CallRefused { .. }
            | Self::SideJoined { .. }
            | Self::DealRefused { .. } => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogEntry {
    pub date: Date,
    pub interrupt: Interrupt,
}
