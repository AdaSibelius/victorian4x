//! Why countries take sides, sign deals, count as great powers, and lead others.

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
    /// The leader of a customs union decides what its members charge.
    SetBy(CountryId),
    /// A road or a sea lane joins the two countries.
    Neighbors,
    /// The more a country earns itself, the less it needs a protector.
    SelfReliance,
    /// The one who offers a customs union already protects the other.
    Protected,
    /// Share of the wages of both that the one who offers a customs union has, in points.
    MarketSize,
    /// Free frontiers that a partition leaves to a country, in points.
    Frontiers,
    /// Two great powers build ships against each other.
    NavalRace,
    /// A country no longer pays its lenders here.
    UnpaidDebts,
    /// Neither side of a crisis is a neighbor.
    FarAway,
    /// A great power makes demands of a country that is none.
    NoGreatPower,
    /// Fleets off the coast.
    Gunboats,
    /// How tired of a war a side is.
    Exhaustion,
    /// What a side has lost in the battles of a war, whoever won them.
    OwnLosses,
    /// Days on which the enemy closed its sea lanes.
    OwnTradeStopped,
    /// What it costs to stand for another country.
    BurdenOfLeading,
    /// The same for each country that is led already.
    OtherFollowers,
}
