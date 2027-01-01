//! A name for every number the UI shows.

use crate::{
    BuildingId, CompanyId, CountryId, CrisisMeasure, Demand, DesignId, DesignStat, FormationId,
    FrontId, GoodId, IgId, LinkId, Livelihood, NodeId, Pact, PopId, Posting, ProjectId, Rate,
    TechBranch, TechId, TreatyId, WarId,
};

/// Each variant is one kind of displayed number; its arguments say whose.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Measure {
    /// Pounds per unit.
    Price(NodeId, GoodId),
    /// Distance from the normal price, which is the base price at the price level of the country, as
    /// a share of it.
    PriceOverNormal(NodeId, GoodId),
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
    /// Pounds that its carriers took in last week, before supplies and taxes.
    LinkEarnings(LinkId),
    /// Share of its capacity that its state of repair leaves.
    LinkCondition(LinkId),

    PopSize(PopId),
    /// Pounds saved.
    Wealth(PopId),
    /// From 0 to 20.
    StandardOfLiving(PopId),
    /// Pounds per worker and week, before tax.
    Wage(PopId),
    /// Share of the workforce that had nothing to live on last week: no job, no pay, no plot, and
    /// no property.
    Unemployment(PopId),
    /// Share of a pop that leans to an interest group.
    Support(PopId, IgId),
    /// How many times over a pop's wage buys all its needs at local prices.
    RealWage(PopId),
    /// Pounds that enslaved people would have been paid for last week's work, less their keep.
    UnpaidWork(PopId),

    /// Population-weighted standard of living at a node, from 0 to 20.
    NodeStandardOfLiving(NodeId),

    Population(CountryId),
    AverageStandardOfLiving(CountryId),
    NationalUnemployment(CountryId),
    /// Share of a country's workforce with this living last week.
    LivingBy(CountryId, Livelihood),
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
    /// Pounds of bonds.
    Debt(CountryId),
    /// The debt in years of revenue.
    DebtYears(CountryId),
    /// Pounds that the state wants to have at hand.
    Reserve(CountryId),
    /// Interest that lenders ask of the state today, as a share of a loan and a year.
    InterestAsked(CountryId),
    /// Pounds of bonds of `country` in the hands of people in `lender`.
    Bonds {
        country: CountryId,
        lender: CountryId,
    },
    /// The interest on them, as a share of a year.
    BondInterest {
        country: CountryId,
        lender: CountryId,
    },
    /// The interest on them, in pounds a year.
    BondCost {
        country: CountryId,
        lender: CountryId,
    },
    /// Pounds that everyone and everything in a country has together.
    Money(CountryId),
    /// Pounds of it that the bank created.
    Notes(CountryId),
    /// Those as a share of all money in the country.
    NotesShare(CountryId),
    /// What people paid at the last markets, as a share of base prices.
    PricesPaid(CountryId),
    /// What the bank wants that to be.
    PricesWanted(CountryId),
    /// A decision of the government.
    Rate(CountryId, Rate),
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

    /// Places of business.
    Sites(CompanyId),
    /// Pounds that a company has at hand.
    CompanyCash(CompanyId),
    /// Pounds that its businesses passed on and its links earned last week, before tax.
    CompanyProfit(CompanyId),
    /// Pounds of profit tax on that.
    CompanyTax(CompanyId),
    /// Pounds: the cash and equipment of a company and all its businesses.
    CompanyWorth(CompanyId),
    /// Share of a good offered in its country, imports included.
    MarketShare(CompanyId, GoodId),
    /// Share of its output that it holds back to keep the price up.
    HeldBack(CompanyId, GoodId),
    /// Pounds that a charter costs a company.
    CharterFee(CompanyId),
    CharterDays(CompanyId),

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
    /// Fighting power of a fleet or army.
    Power(FormationId),
    /// Share of its ships or soldiers that a fleet or army has left.
    Strength(FormationId),

    /// Points, the same both ways. 0 is indifference.
    Relations(CountryId, CountryId),
    /// Fighting power of all fleets and armies.
    NationalPower(CountryId),
    /// What `partner` makes of a pact that `country` offers. It signs from 0 on.
    /// There is none for a bloc that the two could not make.
    PactAcceptance {
        country: CountryId,
        partner: CountryId,
        pact: Pact,
    },
    /// How much `country` wants to lead `partner` by such a pact. It offers it from 0 on.
    BlocWish {
        country: CountryId,
        partner: CountryId,
        pact: Pact,
    },
    /// How close `country` is to making demands of `target`, which it does from 0 on.
    Threat {
        country: CountryId,
        target: CountryId,
    },
    /// How ready `target` is to give in to `country`, before what is demanded. From 0 on, it
    /// grants the demands without a war.
    Submission {
        country: CountryId,
        target: CountryId,
    },
    /// Points that granting this to `country` costs `target`, before and in a war.
    DemandCost {
        country: CountryId,
        target: CountryId,
        demand: Demand,
    },
    /// Days until a proposal lapses or a treaty runs out.
    TreatyDays(TreatyId),
    /// Days until a diplomatic play turns into war.
    PlayDays(WarId),
    /// From 0 to 100: what a country has of the armies, fleets, and wages of the world.
    Standing(CountryId),
    /// Numbers of a conflict that has not come to war.
    Crisis(CrisisMeasure),
    /// Points that granting a demand of the side that `leader` leads costs the other one.
    Stake {
        war: WarId,
        leader: CountryId,
        demand: Demand,
    },
    /// From -100 to 100: above 0, this side is winning. 0 made the demands.
    WarScore {
        war: WarId,
        side: usize,
    },
    /// How ready a side is for a peace that changes nothing. It signs from 0 on.
    PeaceAcceptance {
        war: WarId,
        side: usize,
    },
    /// The same for what the other side offers.
    OfferAcceptance {
        war: WarId,
        side: usize,
    },
    /// From -1, where the node of side 0 falls, to 1, where that of side 1 does.
    FrontPosition(FrontId),
    /// How much that changes in a day.
    FrontAdvance(FrontId),
    /// Power with which a side attacks.
    FrontAttack {
        front: FrontId,
        side: usize,
    },
    /// Power with which a side holds its end.
    FrontDefense {
        front: FrontId,
        side: usize,
    },
    /// Share of a sea lane that enemy fleets close.
    Blockade(LinkId),

    /// Share of a colony's establishment that is done.
    ColonyProgress(NodeId),
    /// The part of it that the last month brought.
    ColonyGrowth(NodeId),
}

// The history holds millions of them (ADR-071).
const _: () = assert!(size_of::<Measure>() == 16);

impl Measure {
    /// The market that it is about, if it is one of the numbers that every market has.
    pub(crate) fn market(self) -> Option<(NodeId, GoodId)> {
        match self {
            Self::Price(node, good)
            | Self::PriceOverNormal(node, good)
            | Self::Supply(node, good)
            | Self::Demand(node, good)
            | Self::Stock(node, good)
            | Self::NetFlow(node, good) => Some((node, good)),
            _ => None,
        }
    }
}
