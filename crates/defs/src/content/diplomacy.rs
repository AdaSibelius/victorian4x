//! Shape of `diplomacy.ron`: the tunable numbers behind relations, pacts, war, and peace.

use serde::{Deserialize, Serialize};

use super::check::Entry;
use super::error::DefsError;
use super::PressureRules;
use crate::Pact;

pub(super) const FILE: &str = "diplomacy.ron";
/// Used by every data directory without its own file.
pub(super) const STANDARD: &str = include_str!("diplomacy.ron");

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiplomacyDef {
    pub relations: RelationRules,
    pub pacts: PactRules,
    pub plays: PlayRules,
    pub fronts: FrontRules,
    pub seas: SeaRules,
    pub recovery: RecoveryRules,
    pub peace: PeaceRules,
    pub crises: CrisisRules,
    pub blocs: BlocRules,
    pub pressure: PressureRules,
}

/// Points of relations lost. 0 is indifference.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RelationRules {
    /// If both charged 100% on everything that the other makes.
    pub tariffs: f64,
    pub at_war: f64,
    pub demands_made: f64,
    pub pact_broken: f64,
    pub war_fought: f64,
    /// Share of what past deeds count for that is forgotten each month.
    pub fading_per_month: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PactRules {
    /// Days until a proposal without an answer lapses.
    pub proposal_days: u32,
    pub trade: PactTerms,
    pub transit: PactTerms,
    pub defense: PactTerms,
    pub alliance: PactTerms,
    /// Share of every tariff that a trade pact takes off.
    pub tariff_cut: f64,
    /// Points of acceptance for each point of relations.
    pub relations_weight: f64,
    /// Points for a trade pact with a country that charges 100% more than it is charged.
    pub tariffs_weight: f64,
    /// Points for a military pact with a country that has all the fleets and armies of both.
    pub strength_weight: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PactTerms {
    /// Points of acceptance, below 0 for a pact that a country is reluctant to make.
    pub appeal: f64,
    /// Points of relations while it is in force.
    pub relations: f64,
}

/// Spheres and customs unions, in which one country leads.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlocRules {
    pub protection: PactTerms,
    pub customs_union: PactTerms,
    /// Share of the tariffs of a country that its protector does not pay.
    pub client_tariff_cut: f64,
    /// Points of both for a pact with a neighbor, by road or only across a sea lane.
    pub neighbors: f64,
    pub overseas_neighbors: f64,
    /// Points of both for a customs union with the great power that protects the other.
    pub protected: f64,
    /// Points against protection by a country that earns nothing next to the protected one.
    pub self_reliance: f64,
    /// Points for a customs union with a country that earns all the wages of both.
    pub market_weight: f64,
    /// Points that it costs to lead a country, and more for each one that is led already.
    pub burden: f64,
    pub per_follower: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayRules {
    /// Days from a demand to war, if nobody gives in.
    pub days: u32,
    /// Days after a peace in which neither side may make new demands of the other.
    pub truce_days: u32,
}

/// Combat on land. Power is counted in firepower.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrontRules {
    /// Power with which 1,000 people defend their own node.
    pub militia_per_thousand: f64,
    /// Share of the way between two nodes that an attack without any resistance covers in a day.
    pub advance_per_day: f64,
    /// Share of its strength that an army would lose in a day to an infinitely stronger enemy.
    pub losses_per_day: f64,
    /// Share of its power left to a fleet or army without any supplies.
    pub power_without_supplies: f64,
    /// Share of its power that an army brings to bear when it lands from ships.
    pub landing: f64,
    /// Strength below which a fleet or army gives up its mission.
    pub withdraws_at: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeaRules {
    /// Added share of power for each point of armor.
    pub armor_weight: f64,
    /// Power that closes a sea lane of 1,000 km.
    pub power_per_1000_km: f64,
    /// Share of its strength that a fleet would lose in a day to an infinitely stronger enemy.
    pub losses_per_day: f64,
    /// Share of the fuel for full steam that a ship burns on patrol.
    pub fuel_on_patrol: f64,
}

/// How fleets and armies make up for their losses.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecoveryRules {
    /// Most of its full strength that a fleet or army regains in a week.
    pub refit_per_week: f64,
    /// Most of a node's people who join the army there in a week.
    pub recruits_per_week: f64,
}

/// Points of the war score, which runs from -100 to 100, and what demands cost in them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PeaceRules {
    /// For occupying every node of the enemy. Nodes count by their people.
    pub occupation: f64,
    /// For holding a node that was demanded before the war.
    pub war_goal: f64,
    /// For as many losses in battle as all forces of the enemy together.
    pub battles: f64,
    /// For each day on which every sea lane of the enemy was closed.
    pub trade_stopped: f64,
    /// Score at which the other side can no longer refuse terms that are worth no more.
    pub dictated_at: f64,
    /// What each month of war adds to the wish to accept any peace.
    pub weariness_per_month: f64,
    /// Cost of ceding all nodes. Each counts by its people.
    pub cession: f64,
    pub treaty_port: f64,
    pub reparations: f64,
    /// Share of the income tax paid as reparations.
    pub reparations_share: f64,
    pub reparations_weeks: u32,
}

/// Who takes part in the quarrels of others, and how far its forces reach.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrisisRules {
    /// So many countries, the strongest by forces and wages, may join any crisis.
    pub great_powers: u32,
    /// What all armies, all fleets, and all wages of the world count for in the weight of a power.
    pub armies_weight: f64,
    pub fleets_weight: f64,
    pub wages_weight: f64,
    /// Days by which a conference puts the war off.
    pub conference_days: u32,
    /// Days that members have to agree to a deal their leader signed.
    pub deal_days: u32,
    /// Points of relations with its leader that a member loses when a deal gives it nothing.
    pub left_out: f64,
    /// Days away at which a fleet or army counts for half.
    pub days_for_half: f64,
    pub soldiers_per_ship: f64,
    /// Share of its power that a fleet brings to bear on a country.
    pub fleets_on_land: f64,
}

impl DiplomacyDef {
    /// The built-in numbers, for definitions that came without any.
    pub fn standard() -> Self {
        ron::from_str(STANDARD).expect("the built-in diplomacy is valid")
    }

    pub fn terms(&self, pact: Pact) -> PactTerms {
        match pact {
            Pact::Trade => self.pacts.trade,
            Pact::Transit => self.pacts.transit,
            Pact::Defense => self.pacts.defense,
            Pact::Alliance => self.pacts.alliance,
            Pact::Protection => self.blocs.protection,
            Pact::CustomsUnion => self.blocs.customs_union,
            Pact::Partition => self.pressure.partition,
        }
    }

    pub(super) fn check(&self) -> Result<(), DefsError> {
        let at = |entry| Entry { file: FILE, entry };

        let (relations, rules) = (at("relations"), &self.relations);
        relations.not_negative("tariffs", rules.tariffs)?;
        relations.not_negative("at_war", rules.at_war)?;
        relations.not_negative("demands_made", rules.demands_made)?;
        relations.not_negative("pact_broken", rules.pact_broken)?;
        relations.not_negative("war_fought", rules.war_fought)?;
        relations.share("fading_per_month", rules.fading_per_month)?;

        let (pacts, rules) = (at("pacts"), &self.pacts);
        pacts.positive("proposal_days", rules.proposal_days.into())?;
        for pact in Pact::ALL {
            pacts.finite("appeal", self.terms(pact).appeal)?;
            pacts.finite("relations", self.terms(pact).relations)?;
        }
        pacts.share("tariff_cut", rules.tariff_cut)?;
        pacts.not_negative("relations_weight", rules.relations_weight)?;
        pacts.not_negative("tariffs_weight", rules.tariffs_weight)?;
        pacts.not_negative("strength_weight", rules.strength_weight)?;

        let (plays, rules) = (at("plays"), &self.plays);
        plays.positive("days", rules.days.into())?;
        plays.positive("truce_days", rules.truce_days.into())?;

        let (fronts, rules) = (at("fronts"), &self.fronts);
        fronts.not_negative("militia_per_thousand", rules.militia_per_thousand)?;
        fronts.share("advance_per_day", rules.advance_per_day)?;
        fronts.below_one("losses_per_day", rules.losses_per_day)?;
        fronts.share("power_without_supplies", rules.power_without_supplies)?;
        fronts.share("landing", rules.landing)?;
        fronts.below_one("withdraws_at", rules.withdraws_at)?;

        let (seas, rules) = (at("seas"), &self.seas);
        seas.not_negative("armor_weight", rules.armor_weight)?;
        seas.positive("power_per_1000_km", rules.power_per_1000_km)?;
        seas.below_one("losses_per_day", rules.losses_per_day)?;
        seas.share("fuel_on_patrol", rules.fuel_on_patrol)?;

        let (recovery, rules) = (at("recovery"), &self.recovery);
        recovery.share("refit_per_week", rules.refit_per_week)?;
        recovery.below_one("recruits_per_week", rules.recruits_per_week)?;

        let (peace, rules) = (at("peace"), &self.peace);
        peace.not_negative("occupation", rules.occupation)?;
        peace.not_negative("war_goal", rules.war_goal)?;
        peace.not_negative("battles", rules.battles)?;
        peace.not_negative("trade_stopped", rules.trade_stopped)?;
        peace.positive("dictated_at", rules.dictated_at)?;
        peace.not_negative("weariness_per_month", rules.weariness_per_month)?;
        peace.not_negative("cession", rules.cession)?;
        peace.not_negative("treaty_port", rules.treaty_port)?;
        peace.not_negative("reparations", rules.reparations)?;
        peace.share("reparations_share", rules.reparations_share)?;
        peace.positive("reparations_weeks", rules.reparations_weeks.into())?;

        let (crises, rules) = (at("crises"), &self.crises);
        crises.positive("conference_days", rules.conference_days.into())?;
        crises.positive("deal_days", rules.deal_days.into())?;
        crises.not_negative("left_out", rules.left_out)?;
        crises.positive("days_for_half", rules.days_for_half)?;
        crises.not_negative("armies_weight", rules.armies_weight)?;
        crises.not_negative("fleets_weight", rules.fleets_weight)?;
        crises.not_negative("wages_weight", rules.wages_weight)?;
        crises.positive("soldiers_per_ship", rules.soldiers_per_ship)?;
        crises.share("fleets_on_land", rules.fleets_on_land)?;

        let (blocs, rules) = (at("blocs"), &self.blocs);
        blocs.share("client_tariff_cut", rules.client_tariff_cut)?;
        blocs.not_negative("neighbors", rules.neighbors)?;
        blocs.not_negative("overseas_neighbors", rules.overseas_neighbors)?;
        blocs.not_negative("self_reliance", rules.self_reliance)?;
        blocs.not_negative("protected", rules.protected)?;
        blocs.not_negative("market_weight", rules.market_weight)?;
        blocs.not_negative("burden", rules.burden)?;
        blocs.not_negative("per_follower", rules.per_follower)?;
        self.pressure.check(at("pressure"))
    }
}
