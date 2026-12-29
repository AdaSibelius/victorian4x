//! Laws and livelihoods as version 9 knew them. Versions 5 to 8 had the same laws.

use defs::{
    AdministrationRules, ColonizationRules, CountryId, Defs, GoodDef, GoodId, GovernanceDef, IdVec,
    IgId, InterestGroupDef, LandRules, LawDef, LawId, LawKind, LawSet, LivelihoodDef, MethodDef,
    MethodId, OfficialRules, OwnerRules, PoliticsRules, ProfessionDef, ProfessionId, ResearchRules,
    RetrainingRules, ServiceRules, SoldierRules, TariffInterest, TechDef, TechId,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub(in crate::save) struct GovernanceDefV9 {
    laws: IdVec<LawId, LawDef>,
    starting_laws: LawSetV9,
    politics: PoliticsRulesV9,
    administration: AdministrationRules,
    research: ResearchRules,
    colonization: ColonizationRules,
}

#[derive(Clone, Copy, Deserialize)]
pub(in crate::save) struct LawSetV9 {
    trade: LawId,
    taxation: LawId,
    colonial: LawId,
}

#[derive(Deserialize)]
struct PoliticsRulesV9 {
    wealth_unit: f64,
    expected_living: f64,
    living_weight: f64,
    wage_weight: f64,
    tax_weight: f64,
    unrest_at: f64,
    tariff_interests: Vec<TariffInterest>,
}

#[derive(Deserialize)]
pub(super) struct LivelihoodDefV9 {
    land: LandRulesV9,
    service: ServiceRules,
    officials: OfficialRules,
    soldiers: SoldierRules,
    retraining: RetrainingRules,
    owners: OwnerRules,
}

#[derive(Deserialize)]
struct LandRulesV9 {
    share_of_needs: f64,
}

fn is_new(law: &LawDef) -> bool {
    matches!(law.effect.kind(), LawKind::Land | LawKind::Labor)
}

impl GovernanceDefV9 {
    /// The laws of a campaign, and after them the built-in ones about land and labor.
    pub(in crate::save) fn migrate(
        self,
        goods: &IdVec<GoodId, GoodDef>,
        professions: &IdVec<ProfessionId, ProfessionDef>,
        methods: &IdVec<MethodId, MethodDef>,
        techs: &IdVec<TechId, TechDef>,
        groups: &IdVec<IgId, InterestGroupDef>,
    ) -> GovernanceDef {
        let standard = GovernanceDef::standard(goods, professions, methods, techs, groups);
        let mut laws = self.laws;
        let mut starting_laws = LawSet {
            trade: self.starting_laws.trade,
            taxation: self.starting_laws.taxation,
            colonial: self.starting_laws.colonial,
            ..standard.starting_laws
        };
        for id in standard.laws.ids() {
            let law = &standard.laws[id];
            if is_new(law) {
                let added = laws.push(law.clone());
                if standard.starting_laws.each().contains(&id) {
                    starting_laws.enact(law.effect.kind(), added);
                }
            }
        }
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
                bondage_unrest: standard.politics.bondage_unrest,
                tariff_interests: self.politics.tariff_interests,
                creditors: standard.politics.creditors,
            },
            administration: self.administration,
            research: self.research,
            colonization: self.colonization,
        }
    }
}

/// What version 5 gave campaigns that had no laws before. The new laws come last.
impl From<GovernanceDef> for GovernanceDefV9 {
    fn from(standard: GovernanceDef) -> Self {
        let laws = standard.laws.into_iter();
        Self {
            laws: laws.filter(|law| !is_new(law)).collect(),
            starting_laws: LawSetV9 {
                trade: standard.starting_laws.trade,
                taxation: standard.starting_laws.taxation,
                colonial: standard.starting_laws.colonial,
            },
            politics: PoliticsRulesV9 {
                wealth_unit: standard.politics.wealth_unit,
                expected_living: standard.politics.expected_living,
                living_weight: standard.politics.living_weight,
                wage_weight: standard.politics.wage_weight,
                tax_weight: standard.politics.tax_weight,
                unrest_at: standard.politics.unrest_at,
                tariff_interests: standard.politics.tariff_interests,
            },
            administration: standard.administration,
            research: standard.research,
            colonization: standard.colonization,
        }
    }
}

impl LawSetV9 {
    /// Every country gets the usual laws about land and labor.
    pub(in crate::save) fn migrate_all(
        old: IdVec<CountryId, Self>,
        defs: &Defs,
    ) -> IdVec<CountryId, LawSet> {
        let migrate = |old: Self| LawSet {
            trade: old.trade,
            taxation: old.taxation,
            colonial: old.colonial,
            ..defs.governance.starting_laws
        };
        old.into_iter().map(migrate).collect()
    }
}

impl LivelihoodDefV9 {
    pub(super) fn migrate(self, professions: &IdVec<ProfessionId, ProfessionDef>) -> LivelihoodDef {
        let standard = LivelihoodDef::standard(professions);
        LivelihoodDef {
            land: LandRules {
                share_of_needs: self.land.share_of_needs,
                ..standard.land
            },
            service: self.service,
            officials: self.officials,
            soldiers: self.soldiers,
            retraining: self.retraining,
            owners: self.owners,
            ..standard
        }
    }
}
