//! Why countries take sides, sign deals, and count as great powers.

use serde::{Deserialize, Serialize};

use crate::{CountryId, Demand};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Concert {
    /// A fleet or army counts for less the longer it needs to get there.
    Days,
    /// Share of the soldiers overseas whom the ships of the country can carry.
    SeaLift,
    /// What the guns of a fleet do on land, against those of an army.
    FleetsOnLand,
    /// Share of the fighting power of all armies, in points.
    ShareOfArmies,
    ShareOfFleets,
    /// Share of all wages in the world, in points.
    ShareOfWages,
    /// What a country thinks of one side, less what it thinks of the other.
    BetterRelations,
    /// An ally called for help.
    CalledByAlly,
    /// The weaker of the two leaders deserves help, so that nobody grows too strong.
    BalanceOfPower,
    /// Why anyone would rather stay out of the quarrels of others.
    StayingOut,
    /// What a side gets, or gives up, if it signs.
    Signed(Demand),
    /// The same if it fights, as likely as its share of the power of both.
    IfFought(Demand),
    /// What a war costs, whoever wins it.
    CostOfWar,
    /// What one member adds to the power of its side where the conflict is.
    PowerOf(CountryId),
}
