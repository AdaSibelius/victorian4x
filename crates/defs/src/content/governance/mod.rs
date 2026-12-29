//! Shape of `governance.ron`: laws, and the tunable numbers behind politics, research, state
//! administration, and colonies. See `schema.rs` for the type parameters.

mod laws;
mod link;
mod standard;

use serde::{Deserialize, Serialize};

use super::scenario::CountryDef;
use super::schema::{Amount, TechBranch};
use crate::{GoodId, IdVec, IgId, LawId, MethodId, ProfessionId, TechId};

pub use laws::{LawDef, LawEffect, LawKind, LawSet, Stance};
pub(super) use link::{link, Refs};

pub(super) const FILE: &str = "governance.ron";
/// Used by every data directory without its own file.
pub(super) const STANDARD: &str = include_str!("../governance.ron");

pub(super) type RawGovernance = GovernanceDef<String, String, String, String, String, String>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GovernanceDef<
    G = GoodId,
    P = ProfessionId,
    M = MethodId,
    T = TechId,
    I = IgId,
    L = LawId,
> {
    pub laws: IdVec<LawId, LawDef<T, I>>,
    /// In force at the start in every country that the scenario gives no others. None of them may
    /// need a tech.
    pub starting_laws: LawSet<L>,
    pub politics: PoliticsRules<G, I>,
    pub administration: AdministrationRules<P, T>,
    pub research: ResearchRules<P, M>,
    pub colonization: ColonizationRules<G, T>,
}

impl GovernanceDef {
    /// In force at the start in a country with these laws of its own.
    pub fn laws_of(&self, country: &CountryDef) -> LawSet {
        let mut laws = self.starting_laws;
        for law in &country.laws {
            laws.enact(self.laws[*law].effect.kind(), *law);
        }
        laws
    }
}

/// Approval is counted in points: 0 is indifference, below it lies discontent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PoliticsRules<G = GoodId, I = IgId> {
    /// Pounds saved per person. A person counts `sqrt(1 + savings / wealth_unit)` times.
    pub wealth_unit: f64,
    /// The standard of living that people take for granted.
    pub expected_living: f64,
    /// Points for each point of the standard of living above that, lost for each below.
    pub living_weight: f64,
    /// Points gained when wages buy far more than all needs, lost when they buy nothing.
    pub wage_weight: f64,
    /// Points lost if the state took all income.
    pub tax_weight: f64,
    /// Points below zero at which all of a group's clout turns against the state.
    pub unrest_at: f64,
    /// Unrest if everyone lived in serfdom or slavery, before what interest groups add.
    pub bondage_unrest: f64,
    pub tariff_interests: Vec<TariffInterest<G, I>>,
    /// Groups that lent to the state, and what they make of its bankruptcy.
    pub creditors: Vec<Creditor<I>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Creditor<I = IgId> {
    pub group: I,
    /// Points of approval for as long as nobody lends to the state again.
    pub approval: f64,
}

/// What a group makes of tariffs on a good, whoever they are charged on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TariffInterest<G = GoodId, I = IgId> {
    pub group: I,
    pub good: G,
    /// Points of approval at a tariff of 100%.
    pub approval: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdministrationRules<P = ProfessionId, T = TechId> {
    /// Bureaucracy that a profession provides.
    pub officials: Vec<PerThousand<P>>,
    /// Bureaucracy used up by governing 1,000 people.
    pub per_thousand_governed: f64,
    pub tech_bonuses: Vec<TechBonus<T>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PerThousand<P = ProfessionId> {
    pub profession: P,
    /// For each 1,000 people.
    pub amount: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TechBonus<T = TechId> {
    pub tech: T,
    /// Added share: 0.5 makes it half as much again.
    pub bonus: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResearchRules<P = ProfessionId, M = MethodId> {
    pub schools: Vec<School<M>>,
    /// Research points a week from people who read and write for a living.
    pub scholars: Vec<PerThousand<P>>,
    pub starting_shares: ResearchShares,
}

/// A production method that yields research points instead of goods.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct School<M = MethodId> {
    pub method: M,
    /// Points a week for each level that lacks nothing.
    pub points_per_level: f64,
}

/// How a country divides its research points. The three add up to 1.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResearchShares {
    pub industry: f64,
    pub society: f64,
    pub military: f64,
}

impl ResearchShares {
    pub fn of(&self, branch: TechBranch) -> f64 {
        match branch {
            TechBranch::Industry => self.industry,
            TechBranch::Society => self.society,
            TechBranch::Military => self.military,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ColonizationRules<G = GoodId, T = TechId> {
    /// Share of a colony's establishment that a month brings when nothing is missing.
    pub growth_per_month: f64,
    /// Bureaucracy tied up by each colony under way.
    pub bureaucracy: f64,
    /// Goods that a colony under way uses up in a month. Its own market must supply them.
    pub supplies: Vec<Amount<G>>,
    pub tech_bonuses: Vec<TechBonus<T>>,
}
