//! The list of shipments, with a calendar of their arrivals.

use std::collections::BTreeMap;
use std::ops::Deref;

use serde::{Deserialize, Serialize, Serializer};

use super::Shipment;

/// Shipments in the order sent. There can be tens of thousands, so nobody should have to look at
/// all of them every day to find those that arrive.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(from = "Vec<Shipment>")]
pub struct Shipments {
    list: Vec<Shipment>,
    /// Places in the list by the day of arrival. Follows from the list, so saves leave it out.
    arrivals: BTreeMap<u64, Vec<usize>>,
}

impl Shipments {
    pub(crate) fn push(&mut self, shipment: Shipment) {
        let day = self.arrivals.entry(shipment.arrives).or_default();
        day.push(self.list.len());
        self.list.push(shipment);
    }

    pub(crate) fn retain(&mut self, keep: impl FnMut(&Shipment) -> bool) {
        let mut list = std::mem::take(&mut self.list);
        list.retain(keep);
        *self = list.into();
    }

    /// In the order sent.
    pub(crate) fn arriving(&self, day: u64) -> impl Iterator<Item = &Shipment> {
        let places = self.arrivals.get(&day).into_iter().flatten();
        places.map(|place| &self.list[*place])
    }
}

impl From<Vec<Shipment>> for Shipments {
    fn from(list: Vec<Shipment>) -> Self {
        let mut arrivals: BTreeMap<u64, Vec<usize>> = BTreeMap::new();
        for (place, shipment) in list.iter().enumerate() {
            arrivals.entry(shipment.arrives).or_default().push(place);
        }
        Self { list, arrivals }
    }
}

impl Serialize for Shipments {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.list.serialize(serializer)
    }
}

impl Deref for Shipments {
    type Target = [Shipment];

    fn deref(&self) -> &[Shipment] {
        &self.list
    }
}

impl<'a> IntoIterator for &'a Shipments {
    type Item = &'a Shipment;
    type IntoIter = std::slice::Iter<'a, Shipment>;

    fn into_iter(self) -> Self::IntoIter {
        self.list.iter()
    }
}

#[cfg(test)]
mod tests {
    use defs::{GoodId, NodeId};

    use super::*;

    fn shipment(departed: u64, arrives: u64) -> Shipment {
        Shipment {
            good: GoodId(0),
            from: NodeId(0),
            to: NodeId(1),
            departed,
            arrives,
            legs: Vec::new(),
            cargo: Vec::new(),
            freight: 0.0,
            duty: None,
        }
    }

    /// The days on which the shipments that arrive on `day` left.
    fn left(shipments: &Shipments, day: u64) -> Vec<u64> {
        let arriving = shipments.arriving(day);
        arriving.map(|shipment| shipment.departed).collect()
    }

    #[test]
    fn arrivals_stay_right_when_shipments_come_and_go_and_are_saved() {
        let mut shipments = Shipments::default();
        for (departed, arrives) in [(1, 9), (2, 5), (3, 9), (4, 5), (5, 9)] {
            shipments.push(shipment(departed, arrives));
        }
        assert_eq!(left(&shipments, 9), [1, 3, 5]);
        assert_eq!(left(&shipments, 6), []);

        shipments.retain(|shipment| shipment.departed != 3 && shipment.arrives != 5);
        assert_eq!(left(&shipments, 9), [1, 5]);
        assert_eq!(left(&shipments, 5), []);
        shipments.push(shipment(6, 9));
        assert_eq!(left(&shipments, 9), [1, 5, 6]);

        let saved = postcard::to_allocvec(&shipments).expect("shipments can be saved");
        let list: Vec<Shipment> = postcard::from_bytes(&saved).expect("saves hold a plain list");
        assert_eq!(list, shipments.to_vec());
        let loaded: Shipments = postcard::from_bytes(&saved).expect("shipments can be loaded");
        assert_eq!(left(&loaded, 9), [1, 5, 6]);
    }
}
