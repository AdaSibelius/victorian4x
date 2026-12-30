//! Checks `governance.ron` and links it to the other definitions.

use super::{
    AdministrationRules, ColonizationRules, Creditor, GovernanceDef, LawDef, LawEffect, LawKind,
    LawSet, PerThousand, PoliticsRules, RawGovernance, ResearchRules, ResearchShares, School,
    Stance, TariffInterest, TechBonus, FILE,
};
use crate::content::check::{Entry, Keys};
use crate::content::DefsError;
use crate::{GoodId, IdVec, IgId, LawId, MethodId, ProfessionId, TechId};

/// What governance refers to.
pub(in crate::content) struct Refs<'a> {
    pub(in crate::content) goods: &'a Keys<GoodId>,
    pub(in crate::content) professions: &'a Keys<ProfessionId>,
    pub(in crate::content) methods: &'a Keys<MethodId>,
    pub(in crate::content) techs: &'a Keys<TechId>,
    pub(in crate::content) groups: &'a Keys<IgId>,
}

fn at(entry: &str) -> Entry<'_> {
    Entry { file: FILE, entry }
}

pub(in crate::content) fn link(
    raw: RawGovernance,
    refs: &Refs,
) -> Result<GovernanceDef, DefsError> {
    let keys: Keys<LawId> = Keys::collect(FILE, &raw.laws)?;
    let laws = raw.laws.iter().map(|raw| law(at(&raw.key), raw, refs));
    let laws = laws.collect::<Result<IdVec<LawId, _>, _>>()?;
    Ok(GovernanceDef {
        starting_laws: starting_laws(&raw.starting_laws, &keys, &laws)?,
        laws,
        politics: politics(raw.politics, refs)?,
        administration: administration(raw.administration, refs)?,
        research: research(raw.research, refs)?,
        colonization: colonization(raw.colonization, refs)?,
    })
}

fn law(at: Entry, raw: &LawDef<String, String>, refs: &Refs) -> Result<LawDef, DefsError> {
    match raw.effect {
        LawEffect::Trade { least, most } => {
            at.not_negative("least", least)?;
            at.not_below("most", most, least)?;
        }
        LawEffect::Taxation { least, most } => {
            at.not_negative("least", least)?;
            at.share("most", most)?;
            at.not_below("most", most, least)?;
        }
        LawEffect::Colonial {
            growth,
            bureaucracy,
        } => {
            at.not_negative("growth", growth)?;
            at.positive("bureaucracy", bureaucracy)?;
        }
        LawEffect::Land { rent, .. } => at.below_one("rent", rent)?,
        LawEffect::Labor { .. } => {}
        LawEffect::Business {
            sites, state_share, ..
        } => {
            // A company has at least the place where it began.
            at.positive("sites", sites.unwrap_or(1).into())?;
            at.below_one("state_share", state_share)?;
        }
    }
    let stances = raw.stances.iter().map(|stance| {
        at.finite("stances", stance.approval)?;
        at.positive("stances", stance.clout)?;
        Ok(Stance {
            group: at.id("stances", refs.groups, &stance.group)?,
            approval: stance.approval,
            clout: stance.clout,
        })
    });
    let stances = stances.collect::<Result<Vec<_>, DefsError>>()?;
    at.distinct("stances", stances.iter().map(|stance| stance.group))?;
    Ok(LawDef {
        effect: raw.effect,
        stances,
        unlocked_by: at.optional_id("unlocked_by", refs.techs, raw.unlocked_by.as_ref())?,
        key: raw.key.clone(),
        name: raw.name.clone(),
    })
}

fn starting_laws(
    raw: &LawSet<String>,
    keys: &Keys<LawId>,
    laws: &IdVec<LawId, LawDef>,
) -> Result<LawSet, DefsError> {
    let at = at("starting_laws");
    let find = |field, kind: LawKind, key: &String| {
        let id = at.id(field, keys, key)?;
        let law = &laws[id];
        if law.effect.kind() != kind || law.unlocked_by.is_some() {
            return Err(DefsError::NotAStartingLaw {
                site: at.site(),
                field,
                law: key.clone(),
            });
        }
        Ok(id)
    };
    Ok(LawSet {
        trade: find("trade", LawKind::Trade, &raw.trade)?,
        taxation: find("taxation", LawKind::Taxation, &raw.taxation)?,
        colonial: find("colonial", LawKind::Colonial, &raw.colonial)?,
        land: find("land", LawKind::Land, &raw.land)?,
        labor: find("labor", LawKind::Labor, &raw.labor)?,
        business: find("business", LawKind::Business, &raw.business)?,
    })
}

fn politics(raw: PoliticsRules<String, String>, refs: &Refs) -> Result<PoliticsRules, DefsError> {
    let at = at("politics");
    at.positive("wealth_unit", raw.wealth_unit)?;
    at.not_negative("expected_living", raw.expected_living)?;
    at.not_negative("living_weight", raw.living_weight)?;
    at.not_negative("wage_weight", raw.wage_weight)?;
    at.not_negative("tax_weight", raw.tax_weight)?;
    at.positive("unrest_at", raw.unrest_at)?;
    at.not_negative("bondage_unrest", raw.bondage_unrest)?;
    let interests = raw.tariff_interests.iter().map(|interest| {
        at.finite("tariff_interests", interest.approval)?;
        Ok(TariffInterest {
            group: at.id("tariff_interests", refs.groups, &interest.group)?,
            good: at.id("tariff_interests", refs.goods, &interest.good)?,
            approval: interest.approval,
        })
    });
    let interests = interests.collect::<Result<Vec<_>, DefsError>>()?;
    let pairs = interests.iter().map(|i| (i.group, i.good));
    at.distinct("tariff_interests", pairs)?;
    let creditors = raw.creditors.iter().map(|creditor| {
        at.finite("creditors", creditor.approval)?;
        Ok(Creditor {
            group: at.id("creditors", refs.groups, &creditor.group)?,
            approval: creditor.approval,
        })
    });
    let creditors = creditors.collect::<Result<Vec<_>, DefsError>>()?;
    at.distinct("creditors", creditors.iter().map(|c| c.group))?;
    Ok(PoliticsRules {
        creditors,
        tariff_interests: interests,
        wealth_unit: raw.wealth_unit,
        expected_living: raw.expected_living,
        living_weight: raw.living_weight,
        wage_weight: raw.wage_weight,
        tax_weight: raw.tax_weight,
        unrest_at: raw.unrest_at,
        bondage_unrest: raw.bondage_unrest,
    })
}

fn administration(
    raw: AdministrationRules<String, String>,
    refs: &Refs,
) -> Result<AdministrationRules, DefsError> {
    let at = at("administration");
    at.not_negative("per_thousand_governed", raw.per_thousand_governed)?;
    Ok(AdministrationRules {
        officials: per_thousand(at, "officials", &raw.officials, refs)?,
        per_thousand_governed: raw.per_thousand_governed,
        tech_bonuses: bonuses(at, &raw.tech_bonuses, refs)?,
    })
}

fn research(raw: ResearchRules<String, String>, refs: &Refs) -> Result<ResearchRules, DefsError> {
    let at = at("research");
    let schools = raw.schools.iter().map(|school| {
        at.positive("schools", school.points_per_level)?;
        Ok(School {
            method: at.id("schools", refs.methods, &school.method)?,
            points_per_level: school.points_per_level,
        })
    });
    let schools = schools.collect::<Result<Vec<_>, DefsError>>()?;
    at.distinct("schools", schools.iter().map(|school| school.method))?;
    let shares = raw.starting_shares;
    let ResearchShares {
        industry,
        society,
        military,
    } = shares;
    for share in [industry, society, military] {
        at.not_negative("starting_shares", share)?;
    }
    at.adds_up_to_one("starting_shares", industry + society + military)?;
    Ok(ResearchRules {
        schools,
        scholars: per_thousand(at, "scholars", &raw.scholars, refs)?,
        starting_shares: shares,
    })
}

fn colonization(
    raw: ColonizationRules<String, String>,
    refs: &Refs,
) -> Result<ColonizationRules, DefsError> {
    let at = at("colonization");
    at.share("growth_per_month", raw.growth_per_month)?;
    at.positive("bureaucracy", raw.bureaucracy)?;
    Ok(ColonizationRules {
        growth_per_month: raw.growth_per_month,
        bureaucracy: raw.bureaucracy,
        supplies: at.amounts("supplies", refs.goods, &raw.supplies)?,
        tech_bonuses: bonuses(at, &raw.tech_bonuses, refs)?,
    })
}

fn per_thousand(
    at: Entry,
    field: &'static str,
    raw: &[PerThousand<String>],
    refs: &Refs,
) -> Result<Vec<PerThousand>, DefsError> {
    let rates = raw.iter().map(|rate| {
        at.positive(field, rate.amount)?;
        Ok(PerThousand {
            profession: at.id(field, refs.professions, &rate.profession)?,
            amount: rate.amount,
        })
    });
    let rates = rates.collect::<Result<Vec<_>, DefsError>>()?;
    at.distinct(field, rates.iter().map(|rate| rate.profession))?;
    Ok(rates)
}

fn bonuses(at: Entry, raw: &[TechBonus<String>], refs: &Refs) -> Result<Vec<TechBonus>, DefsError> {
    let field = "tech_bonuses";
    let bonuses = raw.iter().map(|bonus| {
        at.positive(field, bonus.bonus)?;
        Ok(TechBonus {
            tech: at.id(field, refs.techs, &bonus.tech)?,
            bonus: bonus.bonus,
        })
    });
    let bonuses = bonuses.collect::<Result<Vec<_>, DefsError>>()?;
    at.distinct(field, bonuses.iter().map(|bonus| bonus.tech))?;
    Ok(bonuses)
}
