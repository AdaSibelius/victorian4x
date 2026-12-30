//! Typed IDs, and the dense columns they index.

use std::iter::FromIterator;
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut, Index, IndexMut};

use serde::{Deserialize, Serialize};

/// A dense index into one kind of entity or definition.
pub trait Id: Copy + Ord {
    /// `None` when `index` does not fit the width of this ID.
    fn from_index(index: usize) -> Option<Self>;
    fn index(self) -> usize;
}

macro_rules! define_ids {
    ($($(#[$doc:meta])* $name:ident($width:ty);)*) => {$(
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        pub struct $name(pub $width);

        impl Id for $name {
            fn from_index(index: usize) -> Option<Self> {
                <$width>::try_from(index).ok().map(Self)
            }

            fn index(self) -> usize {
                self.0 as usize
            }
        }
    )*};
}

define_ids! {
    CountryId(u16);
    NodeId(u32);
    LinkId(u32);
    GoodId(u16);
    /// A building standing at a node. Its type is a [`BuildingTypeId`].
    BuildingId(u32);
    PopId(u32);
    IgId(u8);
    TechId(u16);
    /// A player-made ship class or equipment pattern, assembled from [`ComponentId`]s.
    DesignId(u32);
    FormationId(u32);
    TreatyId(u32);
    FrontId(u32);
    /// A conflict from the first demand to the peace that ends it.
    WarId(u32);
    /// A project in a construction queue. Never used twice.
    ProjectId(u32);
    /// The first ones are the carriers of the countries, in their order.
    CompanyId(u32);

    // Static definitions that ADR-004 does not name (ADR-014).
    BuildingTypeId(u16);
    MethodId(u16);
    ComponentId(u16);
    LinkModeId(u8);
    ProfessionId(u8);
    LawId(u8);
    IndustryId(u8);
}

/// A column with one `T` per `I`, readable as a slice.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    transparent,
    bound(serialize = "T: Serialize", deserialize = "T: Deserialize<'de>")
)]
pub struct IdVec<I, T> {
    items: Vec<T>,
    #[serde(skip)]
    index: PhantomData<I>,
}

impl<I: Id, T> IdVec<I, T> {
    /// `None` when `id` came from outside and names nothing here.
    pub fn get(&self, id: I) -> Option<&T> {
        self.items.get(id.index())
    }

    pub fn ids(&self) -> impl Iterator<Item = I> {
        (0..self.items.len()).map(Self::id_at)
    }

    /// Add an item, returning its ID.
    pub fn push(&mut self, item: T) -> I {
        self.items.push(item);
        Self::id_at(self.items.len() - 1)
    }

    fn id_at(index: usize) -> I {
        I::from_index(index).expect("a column holds at most as many items as its ID can number")
    }
}

impl<I, T> Default for IdVec<I, T> {
    fn default() -> Self {
        Self::from_iter([])
    }
}

impl<I, T> FromIterator<T> for IdVec<I, T> {
    fn from_iter<A: IntoIterator<Item = T>>(items: A) -> Self {
        Self {
            items: items.into_iter().collect(),
            index: PhantomData,
        }
    }
}

impl<I, T> IntoIterator for IdVec<I, T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}

impl<I, T> Deref for IdVec<I, T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        &self.items
    }
}

impl<I, T> DerefMut for IdVec<I, T> {
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.items
    }
}

impl<I: Id, T> Index<I> for IdVec<I, T> {
    type Output = T;

    fn index(&self, id: I) -> &T {
        &self.items[id.index()]
    }
}

impl<I: Id, T> IndexMut<I> for IdVec<I, T> {
    fn index_mut(&mut self, id: I) -> &mut T {
        &mut self.items[id.index()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_widths_match_adr_004() {
        fn widest<I: Id>() -> usize {
            // The largest index that fits, found from the candidates ADR-004 uses.
            [u8::MAX as usize, u16::MAX as usize, u32::MAX as usize]
                .into_iter()
                .filter(|index| I::from_index(*index).is_some())
                .max()
                .expect("every ID holds at least a u8")
        }
        let (u8_max, u16_max, u32_max) = (0xff, 0xffff, 0xffff_ffff);
        assert_eq!(widest::<IgId>(), u8_max);
        assert_eq!(widest::<LawId>(), u8_max);
        assert_eq!(widest::<CountryId>(), u16_max);
        assert_eq!(widest::<GoodId>(), u16_max);
        assert_eq!(widest::<TechId>(), u16_max);
        assert_eq!(widest::<NodeId>(), u32_max);
        assert_eq!(widest::<LinkId>(), u32_max);
        assert_eq!(widest::<BuildingId>(), u32_max);
        assert_eq!(widest::<PopId>(), u32_max);
        assert_eq!(widest::<DesignId>(), u32_max);
        assert_eq!(widest::<FormationId>(), u32_max);
        assert_eq!(widest::<TreatyId>(), u32_max);
        assert_eq!(widest::<FrontId>(), u32_max);
        assert_eq!(IgId::from_index(256), None);
    }
}
