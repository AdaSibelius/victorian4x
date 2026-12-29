//! Shape of `ai.ron`: the tunable numbers behind the decisions of countries that nobody plays.

use serde::{Deserialize, Serialize};

use super::check::Entry;
use super::error::DefsError;

pub(super) const FILE: &str = "ai.ron";
/// Used by every data directory without its own file.
pub(super) const STANDARD: &str = include_str!("ai.ron");

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AiDef {
    /// Whether countries that nobody plays act on their own.
    pub enabled: bool,
    pub budget: BudgetRules,
    pub industry: IndustryPlans,
    pub colonies: ColonialPlans,
    pub statecraft: StatecraftRules,
    pub armament: ArmamentRules,
    pub campaigns: CampaignRules,
}

/// How a country finds its income tax. Money that lies in a treasury buys and pays nothing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BudgetRules {
    /// Pounds in the treasury below which the tax rises.
    pub scarce: f64,
    /// Pounds above which it falls.
    pub ample: f64,
    /// Change of the rate in a month.
    pub step: f64,
    pub least_tax: f64,
    pub most_tax: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndustryPlans {
    /// Pounds that a state does not spend on industry, ships, or armies.
    pub reserve: f64,
    /// Buildings, links, and changes of method under way at the same time.
    pub projects: u32,
    /// Weeks in which something new has to earn back what it cost.
    pub payback_weeks: f64,
    /// Share of its capacity that a link carries when it needs another level.
    pub link_load: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ColonialPlans {
    /// Months from the start of the campaign in which rivals leave all frontiers to the player.
    pub head_start_months: u32,
}

/// Points for and against making demands, and giving in to them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatecraftRules {
    /// Months between looking for new treaties.
    pub proposal_months: u32,
    /// For having all the power of both sides. Even sides count for nothing.
    pub strength_weight: f64,
    /// Points of threat for each point of relations below 0.
    pub relations_weight: f64,
    pub risk_of_war: f64,
    /// Points of threat for each year without a war, for as many years as these at most.
    pub peace_weight: f64,
    pub peace_years: f64,
    pub pride: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArmamentRules {
    /// Components of one army.
    pub infantry: u16,
    pub artillery: u16,
    /// The most guns of one ship.
    pub guns: u16,
    /// What a country keeps under arms for every 1,000 people in peace.
    pub soldiers_per_thousand: f64,
    pub ships_per_thousand: f64,
    /// How many times that it raises in war.
    pub wartime: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CampaignRules {
    /// How many times the defense an attack must be before it starts.
    pub attack_margin: f64,
    /// Strength below which fleets and armies rest.
    pub fit_to_fight: f64,
    /// Months of war before a country settles for less than all it wants.
    pub patience_months: u32,
}

impl AiDef {
    /// The built-in numbers, for definitions that came without any.
    pub fn standard() -> Self {
        ron::from_str(STANDARD).expect("the built-in AI is valid")
    }

    pub(super) fn check(&self) -> Result<(), DefsError> {
        let at = |entry| Entry { file: FILE, entry };

        let (budget, rules) = (at("budget"), &self.budget);
        budget.finite("scarce", rules.scarce)?;
        budget.not_below("ample", rules.ample, rules.scarce)?;
        budget.below_one("step", rules.step)?;
        budget.below_one("least_tax", rules.least_tax)?;
        budget.below_one("most_tax", rules.most_tax)?;
        budget.not_below("most_tax", rules.most_tax, rules.least_tax)?;

        let (industry, plans) = (at("industry"), &self.industry);
        industry.not_negative("reserve", plans.reserve)?;
        industry.positive("payback_weeks", plans.payback_weeks)?;
        industry.share("link_load", plans.link_load)?;

        let (statecraft, rules) = (at("statecraft"), &self.statecraft);
        statecraft.positive("proposal_months", rules.proposal_months.into())?;
        statecraft.not_negative("strength_weight", rules.strength_weight)?;
        statecraft.not_negative("relations_weight", rules.relations_weight)?;
        statecraft.not_negative("risk_of_war", rules.risk_of_war)?;
        statecraft.not_negative("peace_weight", rules.peace_weight)?;
        statecraft.not_negative("peace_years", rules.peace_years)?;
        statecraft.not_negative("pride", rules.pride)?;

        let (armament, rules) = (at("armament"), &self.armament);
        armament.positive("infantry", rules.infantry.into())?;
        armament.positive("guns", rules.guns.into())?;
        armament.not_negative("soldiers_per_thousand", rules.soldiers_per_thousand)?;
        armament.not_negative("ships_per_thousand", rules.ships_per_thousand)?;
        armament.not_below("wartime", rules.wartime, 1.0)?;

        let (campaigns, rules) = (at("campaigns"), &self.campaigns);
        campaigns.positive("attack_margin", rules.attack_margin)?;
        campaigns.share("fit_to_fight", rules.fit_to_fight)
    }
}
