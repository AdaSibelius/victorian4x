//! What the laws in force allow.

use defs::{Cause, CountryId, Defs, GoodId, LawEffect, LawId, LawSet, Term};

use crate::explain::Sum;
use crate::state::State;

/// The least and the most a state may charge, as shares of a price or income.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Limits {
    least: f64,
    most: f64,
}

impl Limits {
    pub(crate) fn allow(self, rate: f64) -> bool {
        (self.least..=self.most).contains(&rate)
    }

    /// The allowed rate closest to `rate`.
    pub(crate) fn nearest(self, rate: f64) -> f64 {
        rate.clamp(self.least, self.most)
    }
}

pub(crate) fn tariff_limits(defs: &Defs, laws: LawSet) -> Limits {
    match defs.governance.laws[laws.trade].effect {
        LawEffect::Trade { least, most } => Limits { least, most },
        other => unreachable!("{other:?} is no trade law"),
    }
}

pub(crate) fn tax_limits(defs: &Defs, laws: LawSet) -> Limits {
    match defs.governance.laws[laws.taxation].effect {
        LawEffect::Taxation { least, most } => Limits { least, most },
        other => unreachable!("{other:?} is no taxation law"),
    }
}

/// What a colonial law multiplies the growth of colonies and their need of bureaucracy by.
pub(super) fn colonial_factors(defs: &Defs, law: LawId) -> (f64, f64) {
    match defs.governance.laws[law].effect {
        LawEffect::Colonial {
            growth,
            bureaucracy,
        } => (growth, bureaucracy),
        other => unreachable!("{other:?} is no colonial law"),
    }
}

pub(crate) fn allows_colonies(defs: &Defs, laws: LawSet) -> bool {
    colonial_factors(defs, laws.colonial).0 > 0.0
}

/// The share of what a plot yields that is owed as rent, and whether those who live on one are bound
/// to it.
pub(crate) fn land_terms(defs: &Defs, laws: LawSet) -> (f64, bool) {
    match defs.governance.laws[laws.land].effect {
        LawEffect::Land { rent, bound } => (rent, bound),
        other => unreachable!("{other:?} is no land law"),
    }
}

pub(crate) fn allows_slavery(defs: &Defs, laws: LawSet) -> bool {
    match defs.governance.laws[laws.labor].effect {
        LawEffect::Labor { slavery } => slavery,
        other => unreachable!("{other:?} is no labor law"),
    }
}

/// What a law about companies says.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BusinessTerms {
    /// Places of business that a company may have.
    pub(crate) sites: Option<u32>,
    pub(crate) holds_back: bool,
    pub(crate) state_share: f64,
}

pub(crate) fn business_terms(defs: &Defs, laws: LawSet) -> BusinessTerms {
    match defs.governance.laws[laws.business].effect {
        LawEffect::Business {
            sites,
            holds_back,
            state_share,
        } => BusinessTerms {
            sites,
            holds_back,
            state_share,
        },
        other => unreachable!("{other:?} is no law about companies"),
    }
}

/// Rates that the new law forbids move to the nearest one it allows.
pub(crate) fn enact(state: &mut State, defs: &Defs, country: CountryId, law: LawId) {
    let countries = &mut state.countries;
    let laws = &mut countries.laws[country];
    laws.enact(defs.governance.laws[law].effect.kind(), law);
    let (tariffs, tax) = (tariff_limits(defs, *laws), tax_limits(defs, *laws));
    for rate in countries.tariffs[country]
        .iter_mut()
        .flat_map(|r| r.iter_mut())
    {
        *rate = tariffs.nearest(*rate);
    }
    let rate = &mut countries.rates[country].income_tax;
    *rate = tax.nearest(*rate);
}

/// The mean of what a country charges on a good from each other country: the `rate` for each.
pub(crate) fn explain_average_tariff(
    state: &State,
    country: CountryId,
    good: GoodId,
    rate: impl Fn(CountryId) -> f64,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let countries = &state.countries.laws;
    let partners = || countries.ids().filter(|partner| *partner != country);
    let count = partners().count() as f64;
    let mut sum = Sum::new(out);
    for partner in partners() {
        sum.add(Cause::TariffOn { partner, good }, rate(partner) / count);
    }
    sum.total()
}
