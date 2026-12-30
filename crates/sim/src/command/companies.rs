//! What a charter requires, and what it forbids everyone else.

use defs::{BuildingTypeId, CompanyId, CountryId, Defs, NodeId};

use super::{known_country, CommandRejection};
use crate::economy::companies;
use crate::state::State;

/// Nobody but a chartered company opens new places of its industry.
pub(super) fn may_open(
    state: &State,
    defs: &Defs,
    country: CountryId,
    node: NodeId,
    building_type: BuildingTypeId,
) -> Result<(), CommandRejection> {
    let is_new = state.building_at(node, building_type).is_none();
    if is_new && companies::chartered(state, defs, country, building_type).is_some() {
        return Err(CommandRejection::Chartered);
    }
    Ok(())
}

pub(super) fn charter(
    state: &State,
    defs: &Defs,
    country: CountryId,
    company: CompanyId,
) -> Result<(), CommandRejection> {
    known_country(defs, country)?;
    let industry = state.companies.industry.get(company).copied().flatten();
    let is_ours =
        |_: &_| state.companies.is_open(company) && state.country_of(company) == Some(country);
    let industry = industry.filter(is_ours);
    let industry = industry.ok_or(CommandRejection::UnknownCompany)?;
    if companies::in_force(state, country, industry).is_some() {
        return Err(CommandRejection::Chartered);
    }
    let fee = companies::explain_charter_fee(state, defs, company, None);
    if !companies::can_raise(state, defs, company, fee) {
        return Err(CommandRejection::CannotPay);
    }
    Ok(())
}
