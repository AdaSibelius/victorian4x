//! A name for every number the UI shows.

use serde::{Deserialize, Serialize};

use crate::{
    BuildingId, Cause, CountryId, DesignId, DesignStat, FormationId, GoodId, IgId, LinkId, NodeId,
    PopId, ProjectId, TechBranch, TechId, Term,
};

/// Each variant is one kind of displayed number; its arguments say whose.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Measure {
    /// Pounds per unit.
    Price(NodeId, GoodId),
    /// Distance from the base price, as a share of it.
    PriceOverBase(NodeId, GoodId),
    /// Units offered at the last market.
    Supply(NodeId, GoodId),
    /// Units ordered at the last market.
    Demand(NodeId, GoodId),
    /// Units for sale now.
    Stock(NodeId, GoodId),
    /// Units that arrived in the last seven days, less those sent away.
    NetFlow(NodeId, GoodId),

    BuildingLevel(BuildingId),
    /// Units made last week.
    Output(BuildingId, GoodId),
    /// People at work last week.
    Workers(BuildingId),
    /// Share of the needed equipment that is installed.
    EquipmentCondition(BuildingId),

    /// Share of the days of work that are done.
    Progress(ProjectId),
    /// Share of the needed goods that are on site, by value.
    Materials(ProjectId),

    LinkLevel(LinkId),
    /// Tons in any seven days.
    LinkCapacity(LinkId),
    /// Share of the capacity used in the last seven days.
    LinkLoad(LinkId),
    /// Pounds per ton.
    FreightCost(LinkId),
    /// The pounds of the freight cost that congestion adds.
    CongestionSurcharge(LinkId),
    TransitDays(LinkId),

    PopSize(PopId),
    /// Pounds saved.
    Wealth(PopId),
    /// From 0 to 20.
    StandardOfLiving(PopId),
    /// Pounds per worker and week, before tax.
    Wage(PopId),
    /// Share of the workforce that found no job last week.
    Unemployment(PopId),
    /// Share of a pop that leans to an interest group.
    Support(PopId, IgId),
    /// How many times over a pop's wage buys all its needs at local prices.
    RealWage(PopId),

    /// Population-weighted standard of living at a node, from 0 to 20.
    NodeStandardOfLiving(NodeId),

    Population(CountryId),
    AverageStandardOfLiving(CountryId),
    NationalUnemployment(CountryId),
    /// Mean price distance from base across a country's markets.
    PriceIndex(CountryId),
    /// Capacity-weighted load across links touching a country's nodes.
    NationalFreightLoad(CountryId),
    /// Pounds; negative is debt.
    Treasury(CountryId),
    /// Pounds gained or lost since the last weekly settlement began.
    WeekNet(CountryId),
    WeekPosted(CountryId, Posting),
    /// The same over up to 52 weeks, this one included.
    YearNet(CountryId),
    YearPosted(CountryId, Posting),
    Debt(CountryId),
    /// Debt at which a state stops hiring and buying.
    CreditLimit(CountryId),
    CreditLeft(CountryId),
    /// Share of wages and dividends.
    IncomeTax(CountryId),
    /// Share of the price at the origin.
    TariffRate {
        importer: CountryId,
        partner: CountryId,
        good: GoodId,
    },
    /// Mean tariff a country charges on a good across partners.
    AverageTariff(CountryId, GoodId),
    /// Share of a country's clout held by an interest group at the last monthly count.
    Clout(CountryId, IgId),
    /// Points of approval from an interest group (0 is indifference).
    Approval(CountryId, IgId),
    /// Real wage of the average follower of an interest group.
    GroupRealWage(CountryId, IgId),
    /// Standard of living of the average follower of an interest group.
    GroupLiving(CountryId, IgId),
    /// Share of a country's clout turned against its government.
    Unrest(CountryId),
    /// Research points a country earns each week.
    ResearchPoints(CountryId),
    /// Research points a week directed to one branch.
    BranchPoints(CountryId, TechBranch),
    /// Share of a tech's cost paid so far.
    TechProgress(CountryId, TechId),
    /// Bureaucracy a country has to spare.
    Bureaucracy(CountryId),

    /// Tons of ships a shipyard builds in a day, or soldiers an arsenal equips.
    YardWork(BuildingId),
    /// A derived stat or material cost of one ship or army of a saved design.
    DesignStat(DesignId, DesignStat),
    /// How fit for service a fleet or army is, from 0 to 1.
    Readiness(FormationId),
    /// Average readiness across a country's active fleets and armies, from 0 to 1.
    NationalReadiness(CountryId),
    /// Units of a good a fleet or army uses up in a week.
    Upkeep(FormationId, GoodId),
    /// Share of its stores or bunkers for a good that a fleet or army has filled.
    Stores(FormationId, GoodId),
    /// Kilometers a fleet can sail with the coal on board (0 for armies).
    Range(FormationId),
}

/// Why a treasury changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Posting {
    IncomeTax,
    PublicWages,
    PublicPurchases,
    ConstructionMaterials,
    StartupCapital,
    Tariffs,
}

impl Posting {
    /// Saves store ledger amounts in this order.
    pub const ALL: [Self; 6] = [
        Self::IncomeTax,
        Self::PublicWages,
        Self::PublicPurchases,
        Self::ConstructionMaterials,
        Self::StartupCapital,
        Self::Tariffs,
    ];

    pub fn cause(self) -> Cause {
        match self {
            Self::IncomeTax => Cause::IncomeTax,
            Self::PublicWages => Cause::PublicWages,
            Self::PublicPurchases => Cause::PublicPurchases,
            Self::ConstructionMaterials => Cause::ConstructionMaterials,
            Self::StartupCapital => Cause::StartupCapital,
            Self::Tariffs => Cause::Tariffs,
        }
    }
}

/// A displayed number with the terms that sum to it.
#[derive(Clone, Debug, PartialEq)]
pub struct Figure {
    pub value: f64,
    pub terms: Vec<Term>,
}
