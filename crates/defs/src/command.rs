//! Commands sent from a driver (UI, CLI) to the simulation.

use serde::{Deserialize, Serialize};

use crate::{
    Bargain, BuildingId, BuildingTypeId, CompanyId, CountryId, Demand, Demands, DesignId,
    FormationId, GoodId, LawId, LinkId, MethodId, Mission, NodeId, Pact, Parts, ProjectId, Rate,
    TechId, TreatyId, WarId,
};

/// How fast the simulation thread advances days.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TickSpeed {
    Pause,
    X1,
    X2,
    X3,
    X4,
    X5,
    /// Tick without pacing until the next interrupt, then pause.
    RunToInterrupt,
}

impl TickSpeed {
    /// The player-facing speeds 1 to 5, slowest first.
    pub const NUMBERED: [Self; 5] = [Self::X1, Self::X2, Self::X3, Self::X4, Self::X5];
}

/// What a driver may ask of the simulation thread. Pacing commands decide when days are ticked,
/// never what a tick does, so only the [`WorldCommand`] belongs in a replay log (ADR-012).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    SetSpeed(TickSpeed),
    /// Pause, or resume at the last numbered speed.
    TogglePause,
    /// Pause and advance exactly one day.
    StepDay,
    World(WorldCommand),
}

/// Which goods a link carries first when it cannot carry all. Saves store the variant's position.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LinkPriority {
    /// Whatever earns the most per ton.
    #[default]
    Profit,
    /// Goods that some profession needs to live.
    Necessities,
    /// Goods that some production method uses up.
    Materials,
}

/// Changes the world. Applied at the start of the next daily tick, and logged for replay.
/// Command logs and saves store the variant's position: add new variants at the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorldCommand {
    /// Choose the tech a country works on in the branch that the tech belongs to.
    SetResearch { country: CountryId, tech: TechId },
    /// Queue one level of a building at a node the country owns: a new building, or an
    /// expansion of the one standing there. The state pays for the materials.
    Build {
        country: CountryId,
        node: NodeId,
        building: BuildingTypeId,
    },
    /// Start buying the equipment for another method. The building switches once it has all of
    /// it. Naming the method in use calls off a switch that has not happened yet.
    SetMethod {
        country: CountryId,
        building: BuildingId,
        method: MethodId,
    },
    /// Charge `permille` thousandths of the price on imports of a good from another country.
    SetTariff {
        country: CountryId,
        partner: CountryId,
        good: GoodId,
        permille: u16,
    },
    /// Queue one more level of a link at a node at one of its ends. The state pays for the
    /// materials, which that node's market must supply.
    UpgradeLink {
        country: CountryId,
        node: NodeId,
        link: LinkId,
    },
    /// Decide what a link that starts or ends in the country carries first.
    SetLinkPriority {
        country: CountryId,
        link: LinkId,
        priority: LinkPriority,
    },
    /// Take a project or an order for ships or armies out of its queue. The goods on its site are
    /// scrapped.
    CancelProject {
        country: CountryId,
        project: ProjectId,
    },
    /// Move a project or an order for ships or armies to `place` in its queue, counted from 0, or
    /// to the end if the queue is shorter. It keeps its goods and its progress.
    MoveProject {
        country: CountryId,
        project: ProjectId,
        place: u32,
    },
    /// The same as [`Self::SetRate`] for the income tax, from before there were other rates.
    SetIncomeTax { country: CountryId, permille: u16 },
    /// Put a law in force in place of the one of its kind. Tariffs and taxes that it forbids move
    /// to the nearest rate that it allows.
    EnactLaw { country: CountryId, law: LawId },
    /// Divide research points among the branches, in thousandths that add up to 1000.
    SetResearchShares {
        country: CountryId,
        industry: u16,
        society: u16,
        military: u16,
    },
    /// Start a colony on a frontier. The state pays for its supplies.
    ClaimFrontier { country: CountryId, node: NodeId },
    /// Give up a colony under way. Its supplies are lost.
    AbandonColony { country: CountryId, node: NodeId },
    /// Keep a ship class or army pattern, so that it can be ordered. All its components must be
    /// unlocked.
    SaveDesign { country: CountryId, parts: Parts },
    /// Queue ships or armies of one design at a shipyard or arsenal. The state pays for the
    /// materials, which the market there must supply. Finished, they form one fleet or army.
    OrderUnits {
        country: CountryId,
        building: BuildingId,
        design: DesignId,
        count: u16,
    },
    /// Send a fleet to another port, or an army to another node, that is open to the country. Its
    /// mission ends.
    MoveFormation {
        country: CountryId,
        formation: FormationId,
        node: NodeId,
    },
    /// Offer another country a pact. It lapses if it is not answered in time.
    ProposePact {
        country: CountryId,
        partner: CountryId,
        pact: Pact,
    },
    /// Sign or turn down a pact that another country proposed.
    AnswerPact {
        country: CountryId,
        treaty: TreatyId,
        accept: bool,
    },
    /// Break a pact, take back a proposal, or give up a right won in a war.
    EndTreaty {
        country: CountryId,
        treaty: TreatyId,
    },
    /// Make demands that lead to war unless one side gives in. Allies join both sides.
    StartPlay {
        country: CountryId,
        target: CountryId,
        demands: Demands,
    },
    /// Go to war over a diplomatic play before its time is up.
    DeclareWar { country: CountryId, war: WarId },
    /// Give in: the country that made demands drops them before the war, and the one they were
    /// made on grants them before or during it.
    Concede { country: CountryId, war: WarId },
    /// Offer to end a war in return for `demands`, in place of any earlier offer. Without demands
    /// everything returns to its owner.
    OfferPeace {
        country: CountryId,
        war: WarId,
        demands: Demands,
    },
    /// End a war on the terms that the other side offers.
    AcceptPeace { country: CountryId, war: WarId },
    /// Assign a fleet or army to what it can reach from where it is, or to nothing.
    SetMission {
        country: CountryId,
        formation: FormationId,
        mission: Option<Mission>,
    },
    /// Set a tax or another number that a government decides on. The treasury then no longer sets
    /// the rates of the country itself.
    SetRate {
        country: CountryId,
        rate: Rate,
        /// Of a share, a pound, or a teacher.
        thousandths: i16,
    },
    /// Let the treasury of a country set its rates itself, or no longer.
    AutomateRates { country: CountryId, on: bool },
    /// Sell bonds for so many pounds, or for as many as owners at home and abroad lend.
    Borrow { country: CountryId, pounds: u32 },
    /// Buy back bonds for so many pounds, or for what is owed or at hand if that is less.
    Repay { country: CountryId, pounds: u32 },
    /// Let nobody but one company open new places of its industry in the country for some years. The
    /// company pays for it.
    GrantCharter {
        country: CountryId,
        company: CompanyId,
    },
    /// Take the side of a country in a conflict that has not come to war, with a demand of its own
    /// or without. Great powers and those who were called may do so.
    JoinSide {
        country: CountryId,
        war: WarId,
        with: CountryId,
        demand: Option<Demand>,
    },
    /// Leave an ally alone who called for help. That breaks the pact.
    RefuseCall { country: CountryId, war: WarId },
    /// Demand something more of the other side before it comes to war. A leader may do so until its
    /// side has no room for more, and everyone else once.
    AddDemand {
        country: CountryId,
        war: WarId,
        demand: Demand,
    },
    /// Invite the leader of the other side to talk, which puts the war off. Once in a conflict.
    CallConference { country: CountryId, war: WarId },
    /// Offer a mix of the demands of both sides at a conference, in place of any earlier offer.
    OfferDeal {
        country: CountryId,
        war: WarId,
        bargain: Bargain,
    },
    /// Sign the deal that the other side offers. Members who would have to give something up are
    /// asked first.
    AcceptDeal { country: CountryId, war: WarId },
    /// Give up what the leaders agreed on, or leave the side and face that demand without it.
    AnswerDeal {
        country: CountryId,
        war: WarId,
        agree: bool,
    },
}

/// What a construction project adds a level to. Saves store the variant's position.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Work {
    Building {
        building_type: BuildingTypeId,
        /// The method the new level is equipped for.
        method: MethodId,
    },
    Link(LinkId),
}
