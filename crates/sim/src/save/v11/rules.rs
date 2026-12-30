//! Laws and budgets as version 11 knew them. Version 10 had the same kinds of laws.

use defs::{
    AdministrationRules, AutomationRules, BankRules, BondRules, BudgetDef, ColonizationRules,
    CountryId, Defs, GovernanceDef, IdVec, LawDef, LawId, LawKind, LawSet, PoliticsRules,
    RateRules, Rates, ResearchRules, ReserveRules, SchoolRules,
};
use serde::Deserialize;

#[derive(Clone, Copy, Deserialize)]
pub(in crate::save) struct LawSetV11 {
    pub(in crate::save) trade: LawId,
    pub(in crate::save) taxation: LawId,
    pub(in crate::save) colonial: LawId,
    pub(in crate::save) land: LawId,
    pub(in crate::save) labor: LawId,
}

#[derive(Clone, Copy, Deserialize)]
pub(super) struct RatesV11<T> {
    income_tax: T,
    land_tax: T,
    comforts: T,
    necessities: T,
    port_dues: T,
    poor_relief: T,
    schools: T,
    price_goal: T,
}

#[derive(Deserialize)]
pub(super) struct GovernanceDefV11 {
    laws: IdVec<LawId, LawDef>,
    starting_laws: LawSetV11,
    politics: PoliticsRules,
    administration: AdministrationRules,
    research: ResearchRules,
    colonization: ColonizationRules,
}

#[derive(Deserialize)]
pub(super) struct BudgetDefV11 {
    rates: RatesV11<RateRules>,
    automation: AutomationRules,
    reserve: ReserveRules,
    bonds: BondRules,
    schools: SchoolRules,
    bank: BankRules,
}

/// Add the built-in laws of these kinds after those of a campaign, and let every country start with
/// the usual ones among them. State refers to laws by position, so no other one may move.
pub(in crate::save) fn add_laws(
    laws: &mut IdVec<LawId, LawDef>,
    starting_laws: &mut LawSet,
    standard: &GovernanceDef,
    kinds: &[LawKind],
) {
    for id in standard.laws.ids() {
        let law = &standard.laws[id];
        let kind = law.effect.kind();
        if kinds.contains(&kind) {
            let added = laws.push(law.clone());
            if standard.starting_laws.each().contains(&id) {
                starting_laws.enact(kind, added);
            }
        }
    }
}

impl LawSetV11 {
    pub(in crate::save) fn migrate(self, usual: LawSet) -> LawSet {
        LawSet {
            trade: self.trade,
            taxation: self.taxation,
            colonial: self.colonial,
            land: self.land,
            labor: self.labor,
            business: usual.business,
        }
    }

    /// Every country gets the usual law about companies.
    pub(in crate::save) fn migrate_all(
        old: IdVec<CountryId, Self>,
        defs: &Defs,
    ) -> IdVec<CountryId, LawSet> {
        let usual = defs.governance.starting_laws;
        old.into_iter().map(|laws| laws.migrate(usual)).collect()
    }
}

impl<T> RatesV11<T> {
    pub(super) fn migrate(self, profit_tax: T, subsidy: T) -> Rates<T> {
        Rates {
            income_tax: self.income_tax,
            land_tax: self.land_tax,
            comforts: self.comforts,
            necessities: self.necessities,
            port_dues: self.port_dues,
            poor_relief: self.poor_relief,
            schools: self.schools,
            price_goal: self.price_goal,
            profit_tax,
            subsidy,
        }
    }
}

impl GovernanceDefV11 {
    pub(super) fn migrate(self, standard: &GovernanceDef) -> GovernanceDef {
        let mut laws = self.laws;
        let mut starting_laws = self.starting_laws.migrate(standard.starting_laws);
        add_laws(
            &mut laws,
            &mut starting_laws,
            standard,
            &[LawKind::Business],
        );
        GovernanceDef {
            laws,
            starting_laws,
            politics: self.politics,
            administration: self.administration,
            research: self.research,
            colonization: self.colonization,
        }
    }
}

impl BudgetDefV11 {
    /// Treasuries that set their own rates leave the new ones alone.
    pub(super) fn migrate(self) -> BudgetDef {
        let standard = BudgetDef::standard().rates;
        BudgetDef {
            rates: self.rates.migrate(standard.profit_tax, standard.subsidy),
            automation: self.automation,
            reserve: self.reserve,
            bonds: self.bonds,
            schools: self.schools,
            bank: self.bank,
        }
    }
}
