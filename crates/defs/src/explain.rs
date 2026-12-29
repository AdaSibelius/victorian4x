//! Derivations: how a displayed number came about, as terms that add up to it.

use serde::{Deserialize, Serialize};

use crate::{
    BuildingId, ComponentId, CountryId, Date, Demand, FormationId, GoodId, IgId, LawId, LinkId,
    Livelihood, NodeId, PopId, ProfessionId, TechId, TreatyId,
};

/// One line of a derivation. The amounts of all lines sum to the explained value.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Term {
    pub cause: Cause,
    /// Set when the cause multiplies everything above it; `amount` is what that changed.
    pub factor: Option<f64>,
    pub amount: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cause {
    // The part of one thing in a total
    Building(BuildingId),
    Pop(PopId),
    Node(NodeId),
    Link(LinkId),
    Good(GoodId),
    Staff(ProfessionId),
    /// People who lean to an interest group.
    LeaningTo(IgId),
    /// Everything there is, before other terms take their part away.
    Whole,
    /// Counted or decided as it stands, with nothing behind it.
    AsSet,
    /// What an older version of the game did not write down.
    Unrecorded,

    // Production
    BaseOutput,
    Harvest,
    Throughput,
    Staffing,
    InputFill,
    EquipmentCondition,

    // Prices and wages
    BasePrice,
    ReferenceWage,
    /// What is left of last period's distance from the base price or reference wage.
    CarriedOver,
    /// Demand above supply raises a price or wage, supply above demand lowers it.
    Scarcity,

    // Demand, by who is served first
    OrdersForNeeds,
    OrdersForForces,
    OrdersForInputs,
    OrdersForConstruction,
    OrdersForLuxuries,

    // Construction
    DaysLeft,

    // Standard of living
    BasicNeed(GoodId),
    LuxuryNeed(GoodId),

    // People
    PeopleBefore,
    Births,
    Deaths,
    HungerDeaths,
    /// Moved in from, less moved out to, other places.
    Migration,
    /// Learned this trade, less those who left it for another.
    Retraining,
    /// Left for a plot abroad, or came for one.
    Emigration,
    /// Freed from slavery where they live.
    Abolition,

    // What people live on
    /// In one of these ways instead of another.
    Living(Livelihood),

    // Savings of a pop
    Wages,
    Dividends,
    FreightEarnings,
    TaxPaid,
    BasicPurchases,
    /// Paid by the state to officials and soldiers.
    StatePay,
    /// Earned by working for the people of the place.
    ServiceEarnings,
    /// Paid to them.
    ServicePurchases,
    /// Put into businesses, less what came back.
    Backing,
    LuxuryPurchases,
    /// Earned on a building site.
    BuildingEarnings,
    /// Paid for a plot, or received for it.
    Rent,
    /// What enslaved people are given to live on, or what it cost their holders.
    Keep,
    /// Wages that the work of enslaved people would have earned.
    WagesDue,

    // Treasury
    OpeningBalance,
    IncomeTax,
    PublicWages,
    /// Inputs and equipment of buildings that sell nothing, and supplies of fleets and armies.
    PublicPurchases,
    ConstructionMaterials,
    /// Working capital granted to newly built levels.
    StartupCapital,
    Tariffs,
    OfficialPay,
    SoldierPay,
    BuilderPay,
    /// The part of the tariffs charged on one good from one country.
    TariffOn {
        partner: CountryId,
        good: GoodId,
    },
    LandTax,
    ComfortExcise,
    NecessityExcise,
    PortDues,
    /// Interest that owners pay the bank for its notes.
    BankProfit,
    PoorRelief,
    Schools,
    /// On bonds.
    Interest,
    Borrowing,
    Repayment,
    ReparationsPaid,
    /// Pounds of bonds in the hands of people in a country, or paid to or by them.
    LentBy(CountryId),
    Debt,
    /// What a state spends every week, on average.
    RegularSpending,
    /// So many weeks of it.
    WeeksInReserve,
    /// What lenders ask of a state without any debt.
    UsualInterest,
    PastBankruptcies,

    // Money and prices
    /// How far normal prices are from their base.
    PriceLevel,
    Treasury,
    /// The savings of all pops of a country.
    Savings,
    /// The cash of all its businesses.
    Businesses,
    /// Set aside by owners for what they are building.
    BuildingFunds,
    /// Notes that were issued before this month.
    NotesBefore,
    /// Notes issued this month, less those called in.
    NotesIssued,
    /// Interest on loans of the bank and what was paid back, less new loans.
    BankLoans,
    /// Bonds bought, less those sold back.
    BondsBought,
    /// Interest from bonds.
    BondIncome,
    /// Paid by those who own or work a plot.
    LandTaxPaid,
    /// Paid on top of the price of purchases.
    ExcisePaid,
    ReliefReceived,
    /// The state did not pay its debts.
    Bankruptcy,
    /// The thirteen weeks that end on a day, or as many of them as were recorded.
    QuarterTo(Date),

    // Freight
    /// Moving one ton the length of a link.
    Distance,
    /// What the state of a port charges for each ton loaded or landed there.
    DuesAt(NodeId),
    /// Cargo arrives in the morning, so a part of a day counts as a whole one.
    WholeDays,
    /// The surcharge on a link that is nearly full.
    Congestion,
    LinkLevels,
    Blockade,
    /// A good's part in the load of a link.
    Cargo(GoodId),
    ArrivedFrom(NodeId),
    SentTo(NodeId),

    // Politics
    Law(LawId),
    /// What life is like, against what people take for granted.
    LivingStandard,
    /// What wages buy, against what people need.
    RealWage,
    /// The average tariff on a good.
    TariffsOn(GoodId),

    // Research, administration, and colonies
    Tech(TechId),
    /// The share of the research points that goes to a branch.
    ResearchShare,
    ResearchLeft,
    /// Governing the people at a node.
    Governing(NodeId),
    /// Setting up a colony at a node.
    ColonyAt(NodeId),
    /// What a month brings a colony that lacks nothing.
    ColonyGrowth,
    /// Share of the bureaucracy a colony needs that the state could spare.
    Bureaucracy,
    /// Share of the goods a colony needs that reached it.
    ColonySupplies,
    EarlierMonths,

    // Ships and armies
    Component(ComponentId),
    /// A fleet or an army.
    Formation(FormationId),
    /// How many ships or armies there are.
    Units,
    /// The speed that the horsepower would give a ship of one ton.
    EnginePower,
    /// Tons of a ship.
    Displacement,
    Soldiers,
    /// What a ship can sail before it must call at a port, whatever drives it.
    Provisions,
    /// Share of that for which the coal on board lasts.
    CoalAboard,
    /// Share of the coal for full steam that a ship burns in port.
    AtAnchor,
    /// The same for a ship that patrols a sea lane.
    OnPatrol,
    /// Share of its soldiers or fighting power that a fleet or army has left.
    Strength,
    /// Of a ship, or of 1,000 soldiers.
    Firepower,
    Armor,
    Readiness,
    /// Share of the supplies needed today that there were, less what can be done without.
    SuppliesAtHand,

    // Relations and treaties
    Treaty(TreatyId),
    /// What two countries charge on each other's goods.
    TariffsBetween,
    /// Demands made, pacts broken, and wars fought.
    PastDeeds,
    AtWar,
    Relations,
    /// What a pact gives or costs a country, whoever it is made with.
    PactItself,
    /// Fleets and armies of a possible ally.
    MilitaryStrength,
    /// Paid by, or to, a country after a war.
    Reparations(CountryId),

    // War
    /// People who defend their own node.
    Militia(NodeId),
    /// An army that lands from ships fights at a disadvantage.
    Landing,
    /// Share of a sea lane under the control of one side.
    SeaControl,
    /// The longer a sea lane, the more ships it takes to control it.
    LaneLength,
    Attack,
    Defense,
    /// What lies outside the range of possible values.
    Limit,
    Occupied(NodeId),
    /// Holding a node that the war is about.
    WarGoal(NodeId),
    Battles,
    /// Sea trade kept from the enemy since the war began.
    TradeStopped,
    WarScore,
    WarWeariness,
    Demanded(Demand),
    /// A war may be lost, and making demands is the way into one.
    RiskOfWar,
    /// Without a war for years, a country grows bolder.
    YearsOfPeace,
    /// What it takes to make a country give in at all.
    Pride,
}
