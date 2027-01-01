//! Turns keys into IDs and checks single values, reporting where a problem is.

use std::collections::{BTreeMap, BTreeSet};

use super::companies::IndustryDef;
use super::error::{DefsError, Site};
use super::governance::LawDef;
use super::scenario::{CountryDef, NodeDef};
use super::schema::{
    Amount, BuildingDef, ComponentDef, GoodDef, InterestGroupDef, LinkModeDef, MethodDef,
    ProfessionDef, TechDef,
};
use crate::{GoodId, Id};

/// A definition that others refer to by its key.
pub(super) trait Keyed {
    fn key(&self) -> &str;
}

macro_rules! keyed {
    ($($def:ident<$($reference:ident),*>)*) => {$(
        impl<$($reference),*> Keyed for $def<$($reference),*> {
            fn key(&self) -> &str {
                &self.key
            }
        }
    )*};
}

keyed! {
    GoodDef<> BuildingDef<G, M> MethodDef<G, P, T> TechDef<T> ComponentDef<G, T>
    LinkModeDef<G, T> ProfessionDef<G> InterestGroupDef<P> CountryDef<N, T, L, C> NodeDef<C>
    LawDef<T, I> IndustryDef<B>
}

/// The keys of one list, numbered in file order.
pub(super) struct Keys<I> {
    file: &'static str,
    ids: BTreeMap<String, I>,
}

impl<I: Id> Keys<I> {
    pub(super) fn has(&self, key: &str) -> bool {
        self.ids.contains_key(key)
    }

    pub(super) fn collect(file: &'static str, defs: &[impl Keyed]) -> Result<Self, DefsError> {
        let mut ids = BTreeMap::new();
        for (index, key) in defs.iter().map(Keyed::key).enumerate() {
            if !is_well_formed(key) {
                let key = key.to_owned();
                return Err(DefsError::MalformedKey { file, key });
            }
            let id = I::from_index(index).ok_or(DefsError::TooMany { file })?;
            if ids.insert(key.to_owned(), id).is_some() {
                let site = Entry { file, entry: key }.site();
                return Err(DefsError::Duplicate { site });
            }
        }
        Ok(Self { file, ids })
    }
}

fn is_well_formed(key: &str) -> bool {
    key.starts_with(|c: char| c.is_ascii_lowercase())
        && key
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// The entry being checked.
#[derive(Clone, Copy)]
pub(super) struct Entry<'a> {
    pub(super) file: &'static str,
    pub(super) entry: &'a str,
}

impl Entry<'_> {
    pub(super) fn site(self) -> Site {
        Site {
            file: self.file,
            entry: self.entry.to_owned(),
        }
    }

    pub(super) fn id<I: Id>(
        self,
        field: &'static str,
        keys: &Keys<I>,
        key: &str,
    ) -> Result<I, DefsError> {
        keys.ids
            .get(key)
            .copied()
            .ok_or_else(|| DefsError::UnknownReference {
                site: self.site(),
                field,
                key: key.to_owned(),
                target: keys.file,
            })
    }

    /// Resolve a list in which nothing may appear twice.
    pub(super) fn ids<I: Id>(
        self,
        field: &'static str,
        keys: &Keys<I>,
        list: &[String],
    ) -> Result<Vec<I>, DefsError> {
        let ids = list
            .iter()
            .map(|key| self.id(field, keys, key))
            .collect::<Result<Vec<_>, _>>()?;
        self.distinct(field, ids.iter().copied())?;
        Ok(ids)
    }

    pub(super) fn optional_id<I: Id>(
        self,
        field: &'static str,
        keys: &Keys<I>,
        key: Option<&String>,
    ) -> Result<Option<I>, DefsError> {
        key.map(|key| self.id(field, keys, key)).transpose()
    }

    pub(super) fn amounts(
        self,
        field: &'static str,
        goods: &Keys<GoodId>,
        list: &[Amount<String>],
    ) -> Result<Vec<Amount>, DefsError> {
        let amounts = list
            .iter()
            .map(|raw| {
                self.positive(field, raw.amount)?;
                Ok(Amount {
                    good: self.id(field, goods, &raw.good)?,
                    amount: raw.amount,
                })
            })
            .collect::<Result<Vec<_>, DefsError>>()?;
        self.distinct(field, amounts.iter().map(|a| a.good))?;
        Ok(amounts)
    }

    pub(super) fn distinct<I: Ord>(
        self,
        field: &'static str,
        ids: impl Iterator<Item = I>,
    ) -> Result<(), DefsError> {
        let mut seen = BTreeSet::new();
        for id in ids {
            if !seen.insert(id) {
                let site = self.site();
                return Err(DefsError::RepeatedReference { site, field });
            }
        }
        Ok(())
    }

    pub(super) fn positive(self, field: &'static str, value: f64) -> Result<(), DefsError> {
        self.number(
            field,
            value,
            value.is_finite() && value > 0.0,
            "a finite number above 0",
        )
    }

    pub(super) fn not_negative(self, field: &'static str, value: f64) -> Result<(), DefsError> {
        self.number(
            field,
            value,
            value.is_finite() && value >= 0.0,
            "a finite number, 0 or above",
        )
    }

    pub(super) fn share(self, field: &'static str, value: f64) -> Result<(), DefsError> {
        let valid = value > 0.0 && value <= 1.0;
        self.number(field, value, valid, "above 0 and at most 1")
    }

    pub(super) fn below_one(self, field: &'static str, value: f64) -> Result<(), DefsError> {
        let valid = (0.0..1.0).contains(&value);
        self.number(field, value, valid, "0 or above, and below 1")
    }

    pub(super) fn not_below(
        self,
        field: &'static str,
        value: f64,
        least: f64,
    ) -> Result<(), DefsError> {
        let valid = value.is_finite() && value >= least;
        self.number(field, value, valid, "finite and not below `least`")
    }

    pub(super) fn adds_up_to_one(self, field: &'static str, sum: f64) -> Result<(), DefsError> {
        let valid = (sum - 1.0).abs() < 1e-9;
        self.number(field, sum, valid, "1 in total")
    }

    pub(super) fn finite(self, field: &'static str, value: f64) -> Result<(), DefsError> {
        self.number(field, value, value.is_finite(), "a finite number")
    }

    pub(super) fn era(self, field: &'static str, value: u8, max: u8) -> Result<(), DefsError> {
        let valid = (1..=max).contains(&value);
        self.number(field, f64::from(value), valid, "an era from 1 to 4")
    }

    fn number(
        self,
        field: &'static str,
        value: f64,
        valid: bool,
        expected: &'static str,
    ) -> Result<(), DefsError> {
        if valid {
            return Ok(());
        }
        Err(DefsError::BadNumber {
            site: self.site(),
            field,
            value,
            expected,
        })
    }
}
