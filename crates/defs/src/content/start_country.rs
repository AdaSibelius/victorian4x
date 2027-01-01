//! Checks and links the countries of the first day.

use super::check::{Entry, Keys};
use super::error::DefsError;
use super::scenario::{Control, CountryDef, NodeDef};
use super::start::Refs;
use crate::{CountryId, IdVec, NodeId};

/// Its capital, techs, laws, rates, debts, and budget have to fit together and to the rest.
pub(super) fn country(
    file: &'static str,
    raw: CountryDef<String, String, String, String>,
    countries: &Keys<CountryId>,
    nodes: &Keys<NodeId>,
    node_defs: &IdVec<NodeId, NodeDef>,
    refs: &Refs,
) -> Result<CountryDef, DefsError> {
    let entry = &raw.key;
    let at = Entry { file, entry };
    at.not_negative("treasury", raw.treasury)?;

    let capital = at.id("capital", nodes, &raw.capital)?;
    let own_id = at.id("key", countries, &raw.key)?;
    if node_defs[capital].control != Control::Country(own_id) {
        return Err(DefsError::CapitalNotControlled {
            site: at.site(),
            node: raw.capital,
        });
    }

    let techs = at.ids("techs", refs.techs, &raw.techs)?;
    for tech in techs.iter().map(|id| &refs.tech_defs[*id]) {
        if let Some(missing) = tech.requires.iter().find(|id| !techs.contains(id)) {
            return Err(DefsError::MissingPrerequisite {
                site: at.site(),
                tech: tech.key.clone(),
                missing: refs.tech_defs[*missing].key.clone(),
            });
        }
    }
    let laws = at.ids("laws", refs.laws, &raw.laws)?;
    for (law, key) in laws.iter().zip(&raw.laws) {
        if refs.governance.laws[*law].unlocked_by.is_some() {
            return Err(DefsError::NotAStartingLaw {
                site: at.site(),
                field: "laws",
                law: key.clone(),
            });
        }
    }
    let kinds = laws
        .iter()
        .map(|law| refs.governance.laws[*law].effect.kind());
    at.distinct("laws", kinds)?;
    at.distinct("rates", raw.rates.iter().map(|(rate, _)| *rate))?;
    for (rate, value) in &raw.rates {
        let rules = refs.budget.rates[*rate];
        at.not_below("rates", *value, rules.least)?;
        at.not_below("rates", rules.most, *value)?;
    }
    let lenders = raw.debts.iter().map(|(lender, _)| lender.clone());
    let lenders = at.ids("debts", countries, &lenders.collect::<Vec<_>>())?;
    for (_, pounds) in &raw.debts {
        at.positive("debts", *pounds)?;
    }
    if let Some(weekly) = raw.weekly {
        at.positive("revenue", weekly.revenue)?;
        at.positive("regular_spending", weekly.regular_spending)?;
    }
    let owed = raw.debts.iter().map(|(_, pounds)| *pounds);
    Ok(CountryDef {
        debts: lenders.into_iter().zip(owed).collect(),
        laws,
        rates: raw.rates,
        weekly: raw.weekly,
        capital,
        treasury: raw.treasury,
        techs,
        key: raw.key,
        name: raw.name,
    })
}
