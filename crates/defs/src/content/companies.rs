//! Shape of `companies.ron`: who may run what, and the numbers behind how companies grow, carry
//! freight, and rule markets.

use std::io::ErrorKind;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::check::{Entry, Keys};
use super::error::DefsError;
use super::schema::{Amount, BuildingDef, GoodDef, LinkModeDef, TechDef};
use crate::{BuildingTypeId, GoodId, IdVec, IndustryId, LinkModeId, TechId};

const FILE: &str = "companies.ron";
/// Used by every data directory without its own file, as far as it has what this refers to.
const STANDARD: &str = include_str!("companies.ron");

type RawCompanies = CompaniesDef<String, String, String, String>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompaniesDef<G = GoodId, B = BuildingTypeId, M = LinkModeId, T = TechId> {
    pub industries: IdVec<IndustryId, IndustryDef<B>>,
    pub founding: FoundingRules,
    pub growth: GrowthRules,
    pub monopoly: MonopolyRules,
    pub carriers: CarrierRules<G, M, T>,
    pub charters: CharterRules,
}

/// What a company keeps to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndustryDef<B = BuildingTypeId> {
    pub key: String,
    pub name: String,
    /// What a company calls itself after the name of its home.
    pub company: String,
    /// No building type belongs to two industries.
    pub buildings: Vec<B>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoundingRules {
    /// People who own businesses in a country, for each company that it has room for.
    pub owners_per_company: f64,
    /// The most companies of one industry in a country. Without any, nobody founds companies.
    pub rivals: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GrowthRules {
    pub payback_weeks: f64,
    /// Weeks of earnings that the owners of a business ask for on top of its cash and equipment.
    pub premium_weeks: f64,
    /// Weeks of all running costs that a company keeps at hand.
    pub reserve_weeks: f64,
    /// Added share of output for each place of business after the first.
    pub bonus_per_site: f64,
    pub most_bonus: f64,
    /// Weeks over which the earnings of a place are averaged.
    pub average_weeks: f64,
    /// Weeks of losses in a row after which a place shrinks by one level.
    pub losing_weeks: u32,
}

/// Shares are of all units of a good offered in a country.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MonopolyRules {
    /// A company with no more than this sells all it can.
    pub free_share: f64,
    /// Share of the output held back for each share of the market above that.
    pub held_per_share: f64,
    pub most_held: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CarrierRules<G = GoodId, M = LinkModeId, T = TechId> {
    /// Share of the normal fare that goes to the crews.
    pub crew_share: f64,
    /// The load from which on a link is widened.
    pub widen_at: f64,
    /// Share of the way to what the last supplies allow that the condition of a link moves in a week.
    pub condition_speed: f64,
    /// Share of its capacity that a link keeps without any supplies.
    pub least_condition: f64,
    /// Local people run links of every other mode.
    pub modes: Vec<CarriedMode<G, M, T>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CarriedMode<G = GoodId, M = LinkModeId, T = TechId> {
    pub mode: M,
    /// Used up for a million tons moved one kilometer.
    pub supplies: Vec<Amount<G>>,
    /// What a country must know before its carriers widen such links themselves.
    pub widened_with: Option<T>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CharterRules {
    pub years: u32,
    /// Paid once, as a share of what the company is worth.
    pub fee_share: f64,
}

/// What companies refer to.
pub(super) struct Refs<'a> {
    pub(super) goods: &'a Keys<GoodId>,
    pub(super) buildings: &'a Keys<BuildingTypeId>,
    pub(super) modes: &'a Keys<LinkModeId>,
    pub(super) techs: &'a Keys<TechId>,
}

impl CompaniesDef {
    /// The built-in rules, for definitions that came without any. What refers to something that does
    /// not exist there is left out.
    pub fn standard(
        goods: &IdVec<GoodId, GoodDef>,
        buildings: &IdVec<BuildingTypeId, BuildingDef>,
        modes: &IdVec<LinkModeId, LinkModeDef>,
        techs: &IdVec<TechId, TechDef>,
    ) -> Self {
        let valid = "definitions and the built-in companies are valid";
        let refs = Refs {
            goods: &Keys::collect("goods.ron", goods).expect(valid),
            buildings: &Keys::collect("buildings.ron", buildings).expect(valid),
            modes: &Keys::collect("link_modes.ron", modes).expect(valid),
            techs: &Keys::collect("techs.ron", techs).expect(valid),
        };
        let raw = ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
            .from_str(STANDARD)
            .expect(valid);
        link(known(raw, &refs), &refs).expect(valid)
    }

    pub fn industry_of(&self, building: BuildingTypeId) -> Option<IndustryId> {
        let mut ids = self.industries.ids();
        ids.find(|id| self.industries[*id].buildings.contains(&building))
    }

    /// How companies run links of a mode, or `None` if local people do.
    pub fn carried(&self, mode: LinkModeId) -> Option<&CarriedMode> {
        self.carriers.modes.iter().find(|rules| rules.mode == mode)
    }
}

pub(super) fn read(dir: &Path, refs: &Refs) -> Result<CompaniesDef, DefsError> {
    let raw = match super::read::read(dir, FILE) {
        Err(DefsError::Read { path, source }) if source.kind() == ErrorKind::NotFound => {
            known(super::read::parse(STANDARD, path)?, refs)
        }
        own => own?,
    };
    link(raw, refs)
}

/// The built-in rules without what a data directory does not have.
fn known(mut raw: RawCompanies, refs: &Refs) -> RawCompanies {
    let industries = std::mem::take(&mut raw.industries).into_iter();
    let industries = industries.map(|mut industry| {
        industry.buildings.retain(|key| refs.buildings.has(key));
        industry
    });
    raw.industries = industries.filter(|i| !i.buildings.is_empty()).collect();
    let modes = &mut raw.carriers.modes;
    modes.retain(|rules| refs.modes.has(&rules.mode));
    for rules in modes {
        rules.supplies.retain(|item| refs.goods.has(&item.good));
        rules.widened_with = rules
            .widened_with
            .take()
            .filter(|tech| refs.techs.has(tech));
    }
    raw
}

fn link(raw: RawCompanies, refs: &Refs) -> Result<CompaniesDef, DefsError> {
    let _: Keys<IndustryId> = Keys::collect(FILE, &raw.industries)?;
    let industries = raw.industries.iter().map(|raw| {
        Ok(IndustryDef {
            buildings: at(&raw.key).ids("buildings", refs.buildings, &raw.buildings)?,
            key: raw.key.clone(),
            name: raw.name.clone(),
            company: raw.company.clone(),
        })
    });
    let industries = industries.collect::<Result<IdVec<IndustryId, _>, DefsError>>()?;
    let buildings = industries.iter().flat_map(|i| i.buildings.iter().copied());
    at("industries").distinct("buildings", buildings)?;

    at("founding").positive("owners_per_company", raw.founding.owners_per_company)?;
    let (growth, rules) = (at("growth"), &raw.growth);
    growth.positive("payback_weeks", rules.payback_weeks)?;
    growth.not_negative("premium_weeks", rules.premium_weeks)?;
    growth.not_negative("reserve_weeks", rules.reserve_weeks)?;
    growth.not_negative("bonus_per_site", rules.bonus_per_site)?;
    growth.not_negative("most_bonus", rules.most_bonus)?;
    growth.not_below("average_weeks", rules.average_weeks, 1.0)?;
    growth.positive("losing_weeks", rules.losing_weeks.into())?;
    let (monopoly, rules) = (at("monopoly"), &raw.monopoly);
    monopoly.share("free_share", rules.free_share)?;
    monopoly.not_negative("held_per_share", rules.held_per_share)?;
    monopoly.below_one("most_held", rules.most_held)?;
    let charters = at("charters");
    charters.positive("years", raw.charters.years.into())?;
    charters.below_one("fee_share", raw.charters.fee_share)?;
    Ok(CompaniesDef {
        industries,
        founding: raw.founding,
        growth: raw.growth,
        monopoly: raw.monopoly,
        carriers: carriers(at("carriers"), raw.carriers, refs)?,
        charters: raw.charters,
    })
}

fn at(entry: &str) -> Entry<'_> {
    Entry { file: FILE, entry }
}

fn carriers(
    at: Entry,
    raw: CarrierRules<String, String, String>,
    refs: &Refs,
) -> Result<CarrierRules, DefsError> {
    at.share("crew_share", raw.crew_share)?;
    at.share("widen_at", raw.widen_at)?;
    at.share("condition_speed", raw.condition_speed)?;
    at.share("least_condition", raw.least_condition)?;
    let modes = raw.modes.iter().map(|rules| {
        Ok(CarriedMode {
            mode: at.id("modes", refs.modes, &rules.mode)?,
            supplies: at.amounts("supplies", refs.goods, &rules.supplies)?,
            widened_with: at.optional_id(
                "widened_with",
                refs.techs,
                rules.widened_with.as_ref(),
            )?,
        })
    });
    let modes = modes.collect::<Result<Vec<_>, DefsError>>()?;
    at.distinct("modes", modes.iter().map(|rules| rules.mode))?;
    Ok(CarrierRules {
        crew_share: raw.crew_share,
        widen_at: raw.widen_at,
        condition_speed: raw.condition_speed,
        least_condition: raw.least_condition,
        modes,
    })
}
