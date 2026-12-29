//! Shape of `livelihoods.ron`: the numbers behind what people live on besides the jobs of buildings.

use serde::{Deserialize, Serialize};

use super::check::{Entry, Keys};
use super::error::DefsError;
use super::schema::ProfessionDef;
use crate::{IdVec, ProfessionId};

pub(super) const FILE: &str = "livelihoods.ron";
/// Used by every data directory without its own file.
pub(super) const STANDARD: &str = include_str!("livelihoods.ron");

pub(super) type RawLivelihoods = LivelihoodDef<String>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LivelihoodDef<P = ProfessionId> {
    pub land: LandRules<P>,
    pub transport: TransportRules<P>,
    pub building: BuildingRules<P>,
    pub service: ServiceRules,
    pub officials: OfficialRules<P>,
    pub soldiers: SoldierRules<P>,
    pub retraining: RetrainingRules,
    pub emigration: EmigrationRules,
    pub slavery: SlaveryRules,
    pub owners: OwnerRules,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LandRules<P = ProfessionId> {
    /// Share of its basic needs that a family on a plot provides for itself.
    pub share_of_needs: f64,
    /// Who takes a plot before any other work.
    pub professions: Vec<P>,
    /// Who receives the rent.
    pub landlords: Vec<P>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransportRules<P = ProfessionId> {
    /// Those asked first in front. Whatever a link earns beyond their wages is theirs too.
    pub professions: Vec<P>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildingRules<P = ProfessionId> {
    /// Workers at a site. Without any, projects build themselves.
    pub crew: u32,
    /// Those asked first in front.
    pub professions: Vec<P>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceRules {
    /// Share of the wealth above savings spent each week on the work of local people.
    pub spending: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OfficialRules<P = ProfessionId> {
    /// Workers that a state wants for every 1,000 people it governs.
    pub per_thousand: f64,
    /// Those asked first in front.
    pub professions: Vec<P>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SoldierRules<P = ProfessionId> {
    /// Men for every 1,000 people that a country has under arms even without an army.
    pub garrison_per_thousand: f64,
    /// Share of their usual wage.
    pub pay: f64,
    /// Those asked first in front.
    pub professions: Vec<P>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RetrainingRules {
    /// Share of those on a plot or without work who can learn another trade each month.
    pub share_per_month: f64,
    /// Share of the jobs in a trade for which people are trained beyond those needed.
    pub spare: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EmigrationRules {
    /// Share of those without a living who leave each month for a free plot abroad.
    pub share_per_month: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlaveryRules {
    /// Share of its basic needs that an enslaved family is given to live on.
    pub keep: f64,
}

/// What the owners of a country do with their savings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OwnerRules {
    /// Weeks of its running costs below which a business gets money.
    pub rescue_below_weeks: f64,
    /// Weeks of its running costs that it then has.
    pub rescue_to_weeks: f64,
    /// The most that rescues take of the owners' savings in a week.
    pub rescue_share: f64,
    /// The most that a new project may take of them.
    pub investment_share: f64,
    /// Projects of anyone in the country at which owners start no more.
    pub projects: u32,
    /// Weeks in which something new has to earn back what it cost.
    pub payback_weeks: f64,
}

impl LivelihoodDef {
    /// Of the workers of a node on the first day, how many get a plot there, for scenarios from
    /// before there were any.
    pub const PLOTS_PER_WORKER: f64 = 0.5;

    /// The built-in numbers, for definitions that came without any. Professions that do not exist
    /// there are left out.
    pub fn standard(professions: &IdVec<ProfessionId, ProfessionDef>) -> Self {
        let valid = "definitions and the built-in livelihoods are valid";
        let professions = Keys::collect("professions.ron", professions).expect(valid);
        let mut raw: RawLivelihoods = ron::from_str(STANDARD).expect(valid);
        for named in [
            &mut raw.land.professions,
            &mut raw.land.landlords,
            &mut raw.transport.professions,
            &mut raw.building.professions,
            &mut raw.officials.professions,
            &mut raw.soldiers.professions,
        ] {
            named.retain(|key| professions.has(key));
        }
        link(raw, &professions).expect(valid)
    }
}

pub(super) fn link(
    raw: RawLivelihoods,
    professions: &Keys<ProfessionId>,
) -> Result<LivelihoodDef, DefsError> {
    let at = |entry| Entry { file: FILE, entry };
    let (land, transport, building) = (at("land"), at("transport"), at("building"));
    land.below_one("share_of_needs", raw.land.share_of_needs)?;
    at("service").below_one("spending", raw.service.spending)?;
    let (officials, soldiers) = (at("officials"), at("soldiers"));
    officials.not_negative("per_thousand", raw.officials.per_thousand)?;
    let garrison = raw.soldiers.garrison_per_thousand;
    soldiers.not_negative("garrison_per_thousand", garrison)?;
    soldiers.not_negative("pay", raw.soldiers.pay)?;
    let (retraining, rules) = (at("retraining"), &raw.retraining);
    retraining.below_one("share_per_month", rules.share_per_month)?;
    retraining.not_negative("spare", rules.spare)?;
    at("emigration").below_one("share_per_month", raw.emigration.share_per_month)?;
    at("slavery").below_one("keep", raw.slavery.keep)?;
    let (owners, rules) = (at("owners"), &raw.owners);
    owners.not_negative("rescue_below_weeks", rules.rescue_below_weeks)?;
    owners.not_below(
        "rescue_to_weeks",
        rules.rescue_to_weeks,
        rules.rescue_below_weeks,
    )?;
    owners.below_one("rescue_share", rules.rescue_share)?;
    owners.below_one("investment_share", rules.investment_share)?;
    owners.positive("payback_weeks", rules.payback_weeks)?;

    Ok(LivelihoodDef {
        officials: OfficialRules {
            per_thousand: raw.officials.per_thousand,
            professions: officials.ids("professions", professions, &raw.officials.professions)?,
        },
        soldiers: SoldierRules {
            garrison_per_thousand: garrison,
            pay: raw.soldiers.pay,
            professions: soldiers.ids("professions", professions, &raw.soldiers.professions)?,
        },
        land: LandRules {
            share_of_needs: raw.land.share_of_needs,
            professions: land.ids("professions", professions, &raw.land.professions)?,
            landlords: land.ids("landlords", professions, &raw.land.landlords)?,
        },
        transport: TransportRules {
            professions: transport.ids("professions", professions, &raw.transport.professions)?,
        },
        building: BuildingRules {
            crew: raw.building.crew,
            professions: building.ids("professions", professions, &raw.building.professions)?,
        },
        emigration: raw.emigration,
        slavery: raw.slavery,
        service: raw.service,
        retraining: raw.retraining,
        owners: raw.owners,
    })
}
