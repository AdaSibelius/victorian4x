//! Rules as version 10 knew them. Versions 3 to 9 had the same economy.

use defs::{
    AdministrationRules, AiDef, ArmamentRules, BudgetDef, BuildingDef, BuildingTypeId,
    CampaignRules, ColonialPlans, ColonizationRules, EconomyDef, FreightRules, GoodDef, GoodId,
    GovernanceDef, HarvestRules, IdVec, IgId, IndustryPlans, IndustryRules, InterestGroupDef,
    LaborRules, LawDef, LawId, LawKind, MarketRules, MethodDef, MethodId, PoliticsRules,
    PopulationRules, ProfessionDef, ProfessionId, Rate, ResearchRules, TariffInterest, TechDef,
    TechId,
};
use serde::Deserialize;

use crate::save::v11::{add_laws, LawSetV11};
use crate::save::v13::StatecraftRulesV13;

#[derive(Deserialize)]
pub(in crate::save) struct EconomyDefV10 {
    pub(in crate::save) market: MarketRules,
    pub(in crate::save) industry: IndustryRules,
    pub(in crate::save) labor: LaborRules,
    pub(in crate::save) population: PopulationRules,
    pub(in crate::save) state: StateRulesV10,
    pub(in crate::save) harvest: HarvestRules,
    pub(in crate::save) freight: FreightRules,
}

#[derive(Deserialize)]
pub(in crate::save) struct StateRulesV10 {
    income_tax: f64,
    /// Without lenders, there is no credit any more.
    #[serde(rename = "credit_limit")]
    _credit_limit: f64,
}

#[derive(Deserialize)]
pub(in crate::save) struct AiDefV10 {
    enabled: bool,
    /// From now on treasuries follow the rules of the budget.
    #[serde(rename = "budget")]
    _budget: BudgetRulesV10,
    industry: IndustryPlansV10,
    colonies: ColonialPlans,
    statecraft: StatecraftRulesV13,
    armament: ArmamentRules,
    campaigns: CampaignRules,
}

/// Pounds that were scarce and ample, and the step, the least, and the most of the income tax.
type BudgetRulesV10 = [f64; 5];

/// Also the shape of version 8.
#[derive(Deserialize)]
pub(in crate::save) struct IndustryPlansV10 {
    #[serde(rename = "reserve")]
    _reserve: f64,
    projects: u32,
    payback_weeks: f64,
    link_load: f64,
}

#[derive(Deserialize)]
pub(super) struct GovernanceDefV10 {
    laws: IdVec<LawId, LawDef>,
    starting_laws: LawSetV11,
    politics: PoliticsRulesV10,
    administration: AdministrationRules,
    research: ResearchRules,
    colonization: ColonizationRules,
}

#[derive(Deserialize)]
struct PoliticsRulesV10 {
    wealth_unit: f64,
    expected_living: f64,
    living_weight: f64,
    wage_weight: f64,
    tax_weight: f64,
    unrest_at: f64,
    bondage_unrest: f64,
    tariff_interests: Vec<TariffInterest>,
}

impl EconomyDefV10 {
    /// What version 2 gave campaigns that had no economy before.
    pub(in crate::save) fn standard(
        goods: &IdVec<GoodId, GoodDef>,
        professions: &IdVec<ProfessionId, ProfessionDef>,
        buildings: &IdVec<BuildingTypeId, BuildingDef>,
    ) -> Self {
        let standard = EconomyDef::standard(goods, professions, buildings);
        Self {
            market: standard.market,
            industry: standard.industry,
            labor: standard.labor,
            population: standard.population,
            state: StateRulesV10 {
                income_tax: 0.15,
                _credit_limit: 500_000.0,
            },
            harvest: standard.harvest,
            freight: standard.freight,
        }
    }

    /// The income tax stays the only tax until somebody changes that, and states spend on nothing
    /// new. Who sets the rates themselves depends on who plays (see `take_over_budgets`).
    pub(in crate::save) fn migrate(self) -> (EconomyDef, BudgetDef) {
        let mut budget = BudgetDef::standard();
        budget.automation.at_start = false;
        let taxes = &mut budget.automation.taxes;
        taxes.retain(|steps| steps.rate != Rate::ProfitTax);
        for rate in Rate::ALL {
            budget.rates[rate].start = 0.0;
        }
        budget.rates[Rate::IncomeTax].start = self.state.income_tax;
        let economy = EconomyDef {
            market: self.market,
            industry: self.industry,
            labor: self.labor,
            population: self.population,
            harvest: self.harvest,
            freight: self.freight,
        };
        (economy, budget)
    }
}

impl AiDefV10 {
    pub(in crate::save) fn migrate(self) -> AiDef {
        let standard = AiDef::standard();
        AiDef {
            enabled: self.enabled,
            industry: self.industry.migrate(),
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

impl IndustryPlansV10 {
    /// Pounds in reserve say nothing about how long they last.
    pub(in crate::save) fn migrate(self) -> IndustryPlans {
        IndustryPlans {
            reserve_weeks: AiDef::standard().industry.reserve_weeks,
            projects: self.projects,
            payback_weeks: self.payback_weeks,
            link_load: self.link_load,
        }
    }
}

impl GovernanceDefV10 {
    pub(super) fn migrate(
        self,
        goods: &IdVec<GoodId, GoodDef>,
        professions: &IdVec<ProfessionId, ProfessionDef>,
        methods: &IdVec<MethodId, MethodDef>,
        techs: &IdVec<TechId, TechDef>,
        groups: &IdVec<IgId, InterestGroupDef>,
    ) -> GovernanceDef {
        let standard = GovernanceDef::standard(goods, professions, methods, techs, groups);
        let mut laws = self.laws;
        let mut starting_laws = self.starting_laws.migrate(standard.starting_laws);
        add_laws(
            &mut laws,
            &mut starting_laws,
            &standard,
            &[LawKind::Business],
        );
        GovernanceDef {
            laws,
            starting_laws,
            politics: PoliticsRules {
                wealth_unit: self.politics.wealth_unit,
                expected_living: self.politics.expected_living,
                living_weight: self.politics.living_weight,
                wage_weight: self.politics.wage_weight,
                tax_weight: self.politics.tax_weight,
                unrest_at: self.politics.unrest_at,
                bondage_unrest: self.politics.bondage_unrest,
                tariff_interests: self.politics.tariff_interests,
                creditors: standard.politics.creditors,
            },
            administration: self.administration,
            research: self.research,
            colonization: self.colonization,
        }
    }
}
