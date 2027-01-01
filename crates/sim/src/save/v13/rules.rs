//! Rules as version 13 knew them. Versions 7 to 12 had the same diplomacy, and versions 8 to 12 the
//! same rivals.

use defs::{
    AiDef, ArmamentRules, CampaignRules, ColonialPlans, CountryId, Date, DiplomacyDef, FrontRules,
    IdVec, IndustryPlans, LinkDef, LinkId, NodeDef, NodeId, PactRules, PeaceRules, PlayRules,
    RecoveryRules, RelationRules, Scenario, SeaRules, StartBuilding, StartPop, StatecraftRules,
};
use serde::Deserialize;

use crate::save::v14::CountryDefV14;

#[derive(Deserialize)]
pub(in crate::save) struct ScenarioV13 {
    start: Date,
    player: Option<CountryId>,
    countries: IdVec<CountryId, CountryDefV14>,
    nodes: IdVec<NodeId, NodeDef>,
    links: IdVec<LinkId, LinkDef>,
    buildings: Vec<StartBuilding>,
    pops: Vec<StartPop>,
}

#[derive(Deserialize)]
pub(in crate::save) struct DiplomacyDefV13 {
    relations: RelationRules,
    pacts: PactRules,
    plays: PlayRules,
    fronts: FrontRules,
    seas: SeaRules,
    recovery: RecoveryRules,
    peace: PeaceRules,
}

#[derive(Deserialize)]
pub(in crate::save) struct AiDefV13 {
    enabled: bool,
    industry: IndustryPlans,
    colonies: ColonialPlans,
    statecraft: StatecraftRulesV13,
    armament: ArmamentRules,
    campaigns: CampaignRules,
}

#[derive(Deserialize)]
pub(in crate::save) struct StatecraftRulesV13 {
    proposal_months: u32,
    strength_weight: f64,
    relations_weight: f64,
    risk_of_war: f64,
    peace_weight: f64,
    peace_years: f64,
    pride: f64,
}

impl ScenarioV13 {
    /// Nobody had any forces on the first day.
    pub(in crate::save) fn migrate(self) -> Scenario {
        Scenario {
            start: self.start,
            player: self.player,
            countries: CountryDefV14::migrate_all(self.countries),
            nodes: self.nodes,
            links: self.links,
            buildings: self.buildings,
            pops: self.pops,
            forces: Vec::new(),
        }
    }
}

impl DiplomacyDefV13 {
    /// What version 7 gave campaigns that had no diplomacy before.
    pub(in crate::save) fn standard() -> Self {
        let standard = DiplomacyDef::standard();
        Self {
            relations: standard.relations,
            pacts: standard.pacts,
            plays: standard.plays,
            fronts: standard.fronts,
            seas: standard.seas,
            recovery: standard.recovery,
            peace: standard.peace,
        }
    }

    pub(in crate::save) fn migrate(self) -> DiplomacyDef {
        let standard = DiplomacyDef::standard();
        DiplomacyDef {
            relations: self.relations,
            pacts: self.pacts,
            plays: self.plays,
            fronts: self.fronts,
            seas: self.seas,
            recovery: self.recovery,
            peace: self.peace,
            crises: standard.crises,
            blocs: standard.blocs,
            pressure: standard.pressure,
        }
    }
}

impl AiDefV13 {
    pub(in crate::save) fn migrate(self) -> AiDef {
        let standard = AiDef::standard();
        AiDef {
            enabled: self.enabled,
            industry: self.industry,
            colonies: self.colonies,
            statecraft: self.statecraft.migrate(),
            armament: self.armament,
            campaigns: self.campaigns,
            crises: standard.crises,
            reforms: standard.reforms,
            companies: standard.companies,
        }
    }
}

impl StatecraftRulesV13 {
    pub(in crate::save) fn migrate(self) -> StatecraftRules {
        StatecraftRules {
            proposal_months: self.proposal_months,
            strength_weight: self.strength_weight,
            relations_weight: self.relations_weight,
            risk_of_war: self.risk_of_war,
            peace_weight: self.peace_weight,
            peace_years: self.peace_years,
            pride: self.pride,
            ..AiDef::standard().statecraft
        }
    }
}
