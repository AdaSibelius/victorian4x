//! Why commands are refused.

use defs::TechId;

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
    #[error("there is no such law")]
    UnknownLaw,
    #[error("this law is already in force")]
    LawInForce,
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
}
