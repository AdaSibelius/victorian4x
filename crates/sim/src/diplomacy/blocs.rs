//! Spheres and customs unions: one country leads, and each other one follows one leader at most.

use std::collections::BTreeMap;

use defs::{CountryId, Pact, TreatyId, TreatyTerms};

use crate::state::State;
use crate::CommandRejection;

type Leaders = BTreeMap<CountryId, (CountryId, TreatyId)>;

/// Who follows whom today.
pub(crate) struct Blocs {
    /// By the country that is protected.
    patrons: Leaders,
    /// By member. The leader of a customs union is not in here.
    unions: Leaders,
}

impl Blocs {
    pub(crate) fn new(state: &State) -> Self {
        let (mut patrons, mut unions) = (Leaders::new(), Leaders::new());
        for (id, treaty) in state.diplomacy.in_force() {
            let [leader, follower] = treaty.countries;
            match treaty.terms {
                TreatyTerms::Pact(Pact::Protection) => patrons.insert(follower, (leader, id)),
                TreatyTerms::Pact(Pact::CustomsUnion) => unions.insert(follower, (leader, id)),
                _ => None,
            };
        }
        Self { patrons, unions }
    }

    /// The great power that protects a country, and the treaty.
    pub(crate) fn patron(&self, country: CountryId) -> Option<(CountryId, TreatyId)> {
        self.patrons.get(&country).copied()
    }

    /// Whose tariffs a country charges: its own, unless it joined the customs union of another.
    pub(super) fn customs(&self, country: CountryId) -> CountryId {
        self.unions.get(&country).map_or(country, |found| found.0)
    }

    /// The treaty that removes the customs border between two countries.
    pub(super) fn union(&self, a: CountryId, b: CountryId) -> Option<TreatyId> {
        if a == b || self.customs(a) != self.customs(b) {
            return None;
        }
        let treaty = self.unions.get(&a).or(self.unions.get(&b));
        treaty.map(|found| found.1)
    }

    /// How many countries follow `leader` by a pact of this kind.
    pub(super) fn followers(&self, leader: CountryId, pact: Pact) -> usize {
        let all = match pact {
            Pact::Protection => &self.patrons,
            _ => &self.unions,
        };
        all.values().filter(|found| found.0 == leader).count()
    }

    /// Whether the first country could lead the second by a pact of this kind.
    pub(super) fn can_lead(
        &self,
        [leader, follower]: [CountryId; 2],
        pact: Pact,
        is_great: impl Fn(CountryId) -> bool,
    ) -> Result<(), CommandRejection> {
        match pact {
            Pact::Protection => {
                if !is_great(leader) || self.patrons.contains_key(&leader) {
                    return Err(CommandRejection::CannotProtect);
                }
                if is_great(follower) {
                    return Err(CommandRejection::NeedsNoProtection);
                }
                match self.patrons.contains_key(&follower) {
                    true => Err(CommandRejection::HasPatron),
                    false => Ok(()),
                }
            }
            Pact::CustomsUnion => {
                let elsewhere =
                    self.unions.contains_key(&leader) || self.unions.contains_key(&follower);
                match elsewhere || self.followers(follower, pact) > 0 {
                    true => Err(CommandRejection::InAUnion),
                    false => Ok(()),
                }
            }
            Pact::Trade | Pact::Transit | Pact::Defense | Pact::Alliance | Pact::Partition => {
                Ok(())
            }
        }
    }
}
