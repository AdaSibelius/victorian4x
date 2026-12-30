//! Why commands are refused.

use defs::{DesignFlaw, TechId};

/// Why the world refused a command. The world is unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CommandRejection {
    #[error("there is no such country")]
    UnknownCountry,
    #[error("there is no such tech")]
    UnknownTech,
    #[error("the country already knows this tech")]
    AlreadyKnown,
    #[error("the country must first know tech number {}", .0 .0)]
    MissingPrerequisite(TechId),
    #[error("there is no such node")]
    UnknownNode,
    #[error("there is no such building")]
    UnknownBuilding,
    #[error("there is no such building type")]
    UnknownBuildingType,
    #[error("the country does not control this node")]
    NotInControl,
    #[error("the building cannot use this method")]
    MethodNotOffered,
    #[error("this needs tech number {}", .0 .0)]
    MissingTech(TechId),
    #[error("there is no such good")]
    UnknownGood,
    #[error("a country charges no tariff on its own goods")]
    TariffOnItself,
    #[error("there is no such link")]
    UnknownLink,
    #[error("the link does not start or end at this node")]
    LinkElsewhere,
    #[error("this project is finished or was cancelled")]
    UnknownProject,
    #[error("a tax cannot take more than all of an income")]
    TaxAboveIncome,
    #[error("no country can set this rate")]
    RateOutOfRange,
    #[error("nobody lends to this country")]
    NoCredit,
    #[error("the country owes nothing")]
    NoDebt,
    #[error("there is no such company in the country")]
    UnknownCompany,
    #[error("a charter for this industry is in force")]
    Chartered,
    #[error("the company cannot pay for a charter")]
    CannotPay,
    #[error("there is no such law")]
    UnknownLaw,
    #[error("this law is already in force")]
    LawInForce,
    #[error("no country can bring back serfdom or slavery")]
    BringsBackBondage,
    #[error("a law in force does not allow this rate")]
    AgainstTheLaw,
    #[error("the shares of the branches must add up to all research points")]
    SharesDoNotAddUp,
    #[error("only a frontier can be colonized")]
    NotAFrontier,
    #[error("there is a colony on this frontier already")]
    AlreadyClaimed,
    #[error("a law in force allows no colonies")]
    ColoniesForbidden,
    #[error("no road or sea lane between ports joins this frontier to the country")]
    OutOfReach,
    #[error("the country has no colony under way here")]
    NoColony,
    #[error(transparent)]
    Flawed(#[from] DesignFlaw),
    #[error("the country has no such design")]
    UnknownDesign,
    #[error("this building builds neither ships nor armies")]
    NotAYard,
    #[error("shipyards build only ships, and arsenals equip only armies")]
    OtherYard,
    #[error("ships are built and stationed only where there is a port")]
    NoPort,
    #[error("an order needs at least one ship or army")]
    NothingOrdered,
    #[error("the country has no such fleet or army")]
    UnknownFormation,
    #[error("it is still under way")]
    UnderWay,
    #[error("it is there already")]
    AlreadyThere,
    #[error("no way that it could take leads there")]
    NoWay,
    #[error("the coal and provisions on board do not last that far")]
    OutOfRange,
    #[error("a country cannot deal with itself")]
    WithItself,
    #[error("the countries are on opposite sides of a conflict")]
    Opponents,
    #[error("such a pact is in force already")]
    AlreadyAgreed,
    #[error("such a pact is waiting for an answer already")]
    AlreadyProposed,
    #[error("only a great power that nobody protects can protect others")]
    CannotProtect,
    #[error("a great power needs no protection")]
    NeedsNoProtection,
    #[error("another great power protects the country already")]
    HasPatron,
    #[error("one of the countries is in a customs union already")]
    InAUnion,
    #[error("a partition is for two countries that can both claim frontiers")]
    NothingToDivide,
    #[error("no country here has stopped paying its lenders there")]
    NothingOwed,
    #[error("the country has no such treaty")]
    UnknownTreaty,
    #[error("a treaty in force forbids this")]
    BoundByTreaty,
    #[error("one of the countries has a part in a conflict already")]
    AlreadyEngaged,
    #[error("nothing is demanded")]
    NothingDemanded,
    #[error("the same thing is demanded twice")]
    DemandedTwice,
    #[error("the node does not belong to those it is demanded of")]
    NotTheirs,
    #[error("no country gives up its capital")]
    Capital,
    #[error("there is no such conflict, or it is over")]
    UnknownWar,
    #[error("only the leader of a side can decide this")]
    NotTheLeader,
    #[error("only great powers and those who were called may join")]
    NoGreatPower,
    #[error("nobody called the country for help in this conflict")]
    NotCalled,
    #[error("the side can demand nothing more")]
    NoRoom,
    #[error("there was a conference about this conflict already")]
    HadConference,
    #[error("the leaders do not meet at a conference")]
    NoConference,
    #[error("a deal can only be about what one side demands of the other")]
    NotDemanded,
    #[error("the leaders have signed a deal already")]
    DealSigned,
    #[error("the country is not asked to give anything up")]
    NotAsked,
    #[error("the war has begun already")]
    AtWarAlready,
    #[error("the war has not begun yet")]
    NotAtWar,
    #[error("the other side offers no peace")]
    NoOffer,
    #[error("the country has no such front")]
    UnknownFront,
    #[error("the front does not start where the army is")]
    FrontElsewhere,
    #[error("armies fight on fronts, and fleets on sea lanes")]
    WrongMission,
    #[error("it has lost too much of its strength")]
    TooWeak,
}
