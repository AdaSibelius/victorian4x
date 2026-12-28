//! Shape of `economy.ron`: the tunable numbers behind the rules in `crates/sim`.

use serde::{Deserialize, Serialize};

use super::check::{Entry, Keys};
use super::error::DefsError;
use super::schema::{GoodDef, ProfessionDef};
use crate::{GoodId, IdVec, ProfessionId};

pub(super) const FILE: &str = "economy.ron";
/// Used by every data directory without its own file.
pub(super) const STANDARD: &str = include_str!("economy.ron");

pub(super) type RawEconomy = EconomyDef<String, String>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EconomyDef<G = GoodId, P = ProfessionId> {
    pub market: MarketRules,
    pub industry: IndustryRules,
    pub labor: LaborRules,
    pub population: PopulationRules<P>,
    pub state: StateRules,
    pub harvest: HarvestRules<G>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarketRules {
    /// How far a total shortage or glut moves the target price, as a share of the base price.
    pub price_swing: f64,
    /// Share of the way to the target price covered each week.
    pub price_speed: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndustryRules {
    /// Extra output for each level after the first, as a share of base output.
    pub throughput_per_level: f64,
    pub throughput_bonus_max: f64,
    /// Share of installed equipment lost each month.
    pub wear_per_month: f64,
    /// Weeks of inputs a building tries to hold.
    pub input_weeks: f64,
    /// Weeks of full output a building can store. It hires fewer workers as the store fills.
    pub storage_weeks: f64,
    /// Share of the way to the wanted staff covered each week.
    pub hiring_speed: f64,
    /// Weeks of running costs a new level starts with, and keeps before it pays dividends.
    pub working_capital_weeks: f64,
    /// Share of the cash above working capital paid to owners each week.
    pub dividend_share: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LaborRules {
    /// Share of a pop that can work. The rest live on its wages.
    pub workforce_share: f64,
    /// How far a total shortage or surplus of workers moves the target wage, as a share of the
    /// reference wage.
    pub wage_swing: f64,
    /// Share of the way to the target wage covered each month.
    pub wage_speed: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PopulationRules<P = ProfessionId> {
    /// Weeks of basic needs a pop keeps in savings before it buys luxuries.
    pub savings_weeks: f64,
    /// Share of the wealth above savings offered for luxuries each week.
    pub luxury_spending: f64,
    /// Most luxury needs a pop buys in a week, as a multiple of its listed needs.
    pub luxury_baskets_max: f64,
    pub births_per_year: f64,
    pub deaths_per_year: f64,
    /// Extra deaths when none of the basic needs are met.
    pub hunger_deaths_per_year: f64,
    /// Share of a pop that leaves each month for a place with the best possible life, when
    /// its own is the worst possible.
    pub migration_per_month: f64,
    /// Professions that receive dividends.
    pub owners: Vec<P>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StateRules {
    /// Share of wages and dividends.
    pub income_tax: f64,
    /// Pounds of debt at which a state stops hiring and buying.
    pub credit_limit: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HarvestRules<G = GoodId> {
    /// Largest yearly deviation from a normal harvest.
    pub spread: f64,
    /// Goods whose output follows the harvest.
    pub crops: Vec<G>,
}

impl EconomyDef {
    /// The built-in numbers, for definitions that came without an economy. References to
    /// goods and professions that do not exist there are left out.
    pub fn standard(
        goods: &IdVec<GoodId, GoodDef>,
        professions: &IdVec<ProfessionId, ProfessionDef>,
    ) -> Self {
        let valid = "definitions and the built-in economy are valid";
        let goods = Keys::collect("goods.ron", goods).expect(valid);
        let professions = Keys::collect("professions.ron", professions).expect(valid);
        let mut raw: RawEconomy = ron::from_str(STANDARD).expect(valid);
        raw.population.owners.retain(|key| professions.has(key));
        raw.harvest.crops.retain(|key| goods.has(key));
        link(raw, &goods, &professions).expect(valid)
    }
}

pub(super) fn link(
    raw: RawEconomy,
    goods: &Keys<GoodId>,
    professions: &Keys<ProfessionId>,
) -> Result<EconomyDef, DefsError> {
    let at = |entry| Entry { file: FILE, entry };

    let market = at("market");
    market.below_one("price_swing", raw.market.price_swing)?;
    market.share("price_speed", raw.market.price_speed)?;

    let (at_industry, industry) = (at("industry"), raw.industry);
    at_industry.not_negative("throughput_per_level", industry.throughput_per_level)?;
    at_industry.not_negative("throughput_bonus_max", industry.throughput_bonus_max)?;
    at_industry.below_one("wear_per_month", industry.wear_per_month)?;
    at_industry.positive("input_weeks", industry.input_weeks)?;
    at_industry.positive("storage_weeks", industry.storage_weeks)?;
    at_industry.share("hiring_speed", industry.hiring_speed)?;
    at_industry.positive("working_capital_weeks", industry.working_capital_weeks)?;
    at_industry.share("dividend_share", industry.dividend_share)?;

    let labor = at("labor");
    labor.share("workforce_share", raw.labor.workforce_share)?;
    labor.below_one("wage_swing", raw.labor.wage_swing)?;
    labor.share("wage_speed", raw.labor.wage_speed)?;

    let (at_population, population) = (at("population"), raw.population);
    at_population.not_negative("savings_weeks", population.savings_weeks)?;
    at_population.below_one("luxury_spending", population.luxury_spending)?;
    at_population.positive("luxury_baskets_max", population.luxury_baskets_max)?;
    at_population.below_one("births_per_year", population.births_per_year)?;
    at_population.below_one("deaths_per_year", population.deaths_per_year)?;
    at_population.below_one("hunger_deaths_per_year", population.hunger_deaths_per_year)?;
    at_population.below_one("migration_per_month", population.migration_per_month)?;

    let state = at("state");
    state.below_one("income_tax", raw.state.income_tax)?;
    state.not_negative("credit_limit", raw.state.credit_limit)?;

    let harvest = at("harvest");
    harvest.below_one("spread", raw.harvest.spread)?;

    Ok(EconomyDef {
        market: raw.market,
        industry,
        labor: raw.labor,
        population: PopulationRules {
            owners: at_population.ids("owners", professions, &population.owners)?,
            savings_weeks: population.savings_weeks,
            luxury_spending: population.luxury_spending,
            luxury_baskets_max: population.luxury_baskets_max,
            births_per_year: population.births_per_year,
            deaths_per_year: population.deaths_per_year,
            hunger_deaths_per_year: population.hunger_deaths_per_year,
            migration_per_month: population.migration_per_month,
        },
        state: raw.state,
        harvest: HarvestRules {
            spread: raw.harvest.spread,
            crops: harvest.ids("crops", goods, &raw.harvest.crops)?,
        },
    })
}
