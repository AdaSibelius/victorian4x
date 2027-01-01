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
    pub industry: IndustryPlans,
    pub colonies: ColonialPlans,
    pub statecraft: StatecraftRules,
    pub armament: ArmamentRules,
    pub campaigns: CampaignRules,
    pub crises: CrisisPlans,
    pub reforms: ReformPlans,
    pub companies: CompanyPlans,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndustryPlans {
    /// Weeks of regular spending that a state does not put into industry, ships, or armies.
    pub reserve_weeks: f64,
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
    /// Months between looking for new treaties, and until a tempting target faces demands: both on
    /// average, since the seed decides when a country gets to it.
    pub proposal_months: u32,
    /// Points by which a country must want a pact more than when it was refused before it offers it
    /// again.
    pub repeat_offer_at: f64,
    /// For having all the power of both sides. Even sides count for nothing.
    pub strength_weight: f64,
    /// Points of threat to a country that no longer pays its lenders here.
    pub unpaid_debts: f64,
    /// Points of threat of a great power to a country that is none.
    pub small_target: f64,
    /// Points of threat for each point of relations below 0.
    pub relations_weight: f64,
    pub risk_of_war: f64,
    /// Points of threat for each year without a war, for as many years as these at most.
    pub peace_weight: f64,
    pub peace_years: f64,
    pub pride: f64,
    /// Share of the fleets of its strongest rival at sea that a great power wants.
    pub naval_rivalry: f64,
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

/// Points for and against taking a side, and signing a deal.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrisisPlans {
    /// What a country must gain before it joins the quarrel of others.
    pub staying_out: f64,
    /// The same for a quarrel in which neither leader is a neighbor.
    pub far_away: f64,
    /// Points for each point of relations by which it prefers one leader.
    pub relations_weight: f64,
    /// For an ally who called.
    pub ally_duty: f64,
    /// For helping the weaker leader against one with all the power of both.
    pub balance_weight: f64,
    /// What a war costs either side, whoever wins.
    pub cost_of_war: f64,
    /// Days after the first demands before a leader calls a conference, so that others can join.
    pub talks_after_days: u32,
}

/// The end of serfdom and slavery in countries that nobody plays.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReformPlans {
    /// The chance at every New Year, for each point by which those against it outweigh those for it.
    pub abolition_per_point: f64,
}

/// What states do for companies, and sell to them, in countries that nobody plays.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompanyPlans {
    pub subsidy: SubsidyPlans,
    pub charters: CharterPlans,
}

/// Reserves are in times of what the treasury wants to hold, and debts in years of revenue.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SubsidyPlans {
    /// Change in a month.
    pub step: f64,
    pub most: f64,
    /// It rises from this reserve on and up to this debt.
    pub raise_at_reserve: f64,
    pub raise_at_debt: f64,
    /// It falls below this reserve or above this debt.
    pub cut_at_reserve: f64,
    pub cut_at_debt: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CharterPlans {
    /// Below so many times its reserve, a treasury sells them.
    pub sell_at_reserve: f64,
    /// Years from one that a country sells to the next.
    pub years_between: u32,
}

impl AiDef {
    /// The built-in numbers, for definitions that came without any.
    pub fn standard() -> Self {
        ron::from_str(STANDARD).expect("the built-in AI is valid")
    }

    pub(super) fn check(&self) -> Result<(), DefsError> {
        let at = |entry| Entry { file: FILE, entry };

        let (industry, plans) = (at("industry"), &self.industry);
        industry.not_negative("reserve_weeks", plans.reserve_weeks)?;
        industry.positive("payback_weeks", plans.payback_weeks)?;
        industry.share("link_load", plans.link_load)?;

        let (statecraft, rules) = (at("statecraft"), &self.statecraft);
        statecraft.positive("proposal_months", rules.proposal_months.into())?;
        statecraft.positive("repeat_offer_at", rules.repeat_offer_at)?;
        statecraft.not_negative("strength_weight", rules.strength_weight)?;
        statecraft.not_negative("relations_weight", rules.relations_weight)?;
        statecraft.not_negative("risk_of_war", rules.risk_of_war)?;
        statecraft.not_negative("peace_weight", rules.peace_weight)?;
        statecraft.not_negative("peace_years", rules.peace_years)?;
        statecraft.not_negative("pride", rules.pride)?;
        statecraft.not_negative("small_target", rules.small_target)?;
        statecraft.not_negative("unpaid_debts", rules.unpaid_debts)?;
        statecraft.not_negative("naval_rivalry", rules.naval_rivalry)?;

        let (armament, rules) = (at("armament"), &self.armament);
        armament.positive("infantry", rules.infantry.into())?;
        armament.positive("guns", rules.guns.into())?;
        armament.not_negative("soldiers_per_thousand", rules.soldiers_per_thousand)?;
        armament.not_negative("ships_per_thousand", rules.ships_per_thousand)?;
        armament.not_below("wartime", rules.wartime, 1.0)?;

        let (campaigns, rules) = (at("campaigns"), &self.campaigns);
        campaigns.positive("attack_margin", rules.attack_margin)?;
        campaigns.share("fit_to_fight", rules.fit_to_fight)?;

        let (crises, rules) = (at("crises"), &self.crises);
        crises.not_negative("staying_out", rules.staying_out)?;
        crises.not_negative("far_away", rules.far_away)?;
        crises.not_negative("relations_weight", rules.relations_weight)?;
        crises.not_negative("ally_duty", rules.ally_duty)?;
        crises.not_negative("balance_weight", rules.balance_weight)?;
        crises.not_negative("cost_of_war", rules.cost_of_war)?;

        at("reforms").not_negative("abolition_per_point", self.reforms.abolition_per_point)?;

        let (subsidy, rules) = (at("companies.subsidy"), &self.companies.subsidy);
        subsidy.positive("step", rules.step)?;
        subsidy.share("most", rules.most)?;
        subsidy.not_negative("cut_at_reserve", rules.cut_at_reserve)?;
        subsidy.not_below(
            "raise_at_reserve",
            rules.raise_at_reserve,
            rules.cut_at_reserve,
        )?;
        subsidy.not_negative("raise_at_debt", rules.raise_at_debt)?;
        subsidy.not_below("cut_at_debt", rules.cut_at_debt, rules.raise_at_debt)?;
        let (charters, rules) = (at("companies.charters"), &self.companies.charters);
        charters.not_negative("sell_at_reserve", rules.sell_at_reserve)
    }
}
