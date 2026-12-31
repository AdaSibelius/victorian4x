//! Goods on the move, the links that carry them, and how much of each week is booked.

use std::collections::{BTreeMap, VecDeque};

use defs::{BuildingId, CountryId, GoodId, IdVec, LinkId, LinkPriority, NodeId};
use serde::{Deserialize, Serialize};

/// Goods waiting at a node that is not their maker's, by good and by the building that made
/// them. They belong to that building until a buyer pays for them.
pub type Depot = BTreeMap<(GoodId, BuildingId), f64>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Links {
    pub level: IdVec<LinkId, u32>,
    pub priority: IdVec<LinkId, LinkPriority>,
    /// Share of a sea lane's capacity that blockades leave open, from 0 to 1.
    pub open: IdVec<LinkId, f64>,
    /// Tons entering the link, both ways together.
    pub traffic: IdVec<LinkId, Traffic>,
}

/// One good sent from one market to another. Kept for a week after its arrival, so that the
/// week's flows and tariffs can be explained.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shipment {
    pub good: GoodId,
    pub from: NodeId,
    pub to: NodeId,
    /// `days_elapsed` on the day it left.
    pub departed: u64,
    /// `days_elapsed` on the day its cargo reaches the market.
    pub arrives: u64,
    /// In the order travelled.
    pub legs: Vec<Leg>,
    pub cargo: Vec<Parcel>,
    /// Pounds paid to the people working the links.
    pub freight: f64,
    /// `None` within a country, and to and from frontiers.
    pub duty: Option<Duty>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Leg {
    pub link: LinkId,
    /// `days_elapsed` on the day the cargo enters the link.
    pub enters: u64,
}

/// The part of a shipment that belongs to one building.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Parcel {
    pub owner: BuildingId,
    pub amount: f64,
}

/// A tariff paid when the shipment left.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Duty {
    /// The country that received it.
    pub importer: CountryId,
    pub partner: CountryId,
    pub pounds: f64,
}

impl Shipment {
    /// Units of the good.
    pub fn amount(&self) -> f64 {
        self.cargo.iter().map(|parcel| parcel.amount).sum()
    }
}

impl Links {
    /// Links of these levels, open and without traffic.
    pub(crate) fn new(level: IdVec<LinkId, u32>) -> Self {
        Self {
            priority: level.iter().map(|_| LinkPriority::default()).collect(),
            open: level.iter().map(|_| 1.0).collect(),
            traffic: level.iter().map(|_| Traffic::default()).collect(),
            level,
        }
    }
}

const WEEK: usize = 7;
const TODAY: usize = WEEK - 1;

/// Tons per day using something with a weekly capacity: the last six days, today, and the days
/// already booked.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Traffic {
    by_day: VecDeque<f64>,
}

impl Traffic {
    /// Tons of the seven days that end today.
    pub fn this_week(&self) -> f64 {
        self.by_day
            .iter()
            .take(WEEK)
            .fold(0.0, |sum, tons| sum + tons)
    }

    /// Tons of the busiest seven days in a row that include the day `ahead` days from today.
    pub(crate) fn busiest_week(&self, ahead: usize) -> f64 {
        let len = self.by_day.len();
        if ahead >= len {
            return 0.0;
        }
        let count = len.min(ahead + TODAY + WEEK) - ahead;
        let (head, tail) = self.by_day.as_slices();
        if ahead + count <= head.len() {
            busiest_in_window(&head[ahead..ahead + count])
        } else if ahead >= head.len() {
            let t = ahead - head.len();
            busiest_in_window(&tail[t..t + count])
        } else {
            let mut window = [0.0; TODAY + WEEK];
            let h_len = head.len() - ahead;
            window[..h_len].copy_from_slice(&head[ahead..]);
            window[h_len..count].copy_from_slice(&tail[..count - h_len]);
            busiest_in_window(&window[..count])
        }
    }

    pub(crate) fn book(&mut self, ahead: usize, tons: f64) {
        let day = TODAY + ahead;
        if self.by_day.len() <= day {
            self.by_day.resize(day + 1, 0.0);
        }
        self.by_day[day] += tons;
    }

    pub(crate) fn next_day(&mut self) {
        self.by_day.pop_front();
    }
}

/// Same left-to-right sum as summing each 7-day slice directly.
fn busiest_in_window(days: &[f64]) -> f64 {
    if days.len() <= WEEK {
        let mut sum = 0.0;
        for &tons in days {
            sum += tons;
        }
        return sum;
    }
    let end_first = days.len() - WEEK;
    let mut busiest: f64 = 0.0;
    for first in 0..=end_first {
        if first < end_first && days[first] <= 0.0 {
            continue;
        }
        let mut sum = 0.0;
        for &tons in &days[first..first + WEEK] {
            sum += tons;
        }
        busiest = busiest.max(sum);
    }
    busiest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_week_of_traffic_moves_on_day_by_day() {
        let mut traffic = Traffic::default();
        traffic.book(0, 10.0);
        traffic.book(3, 5.0);
        assert_eq!(traffic.this_week(), 10.0);
        for _ in 0..3 {
            traffic.next_day();
        }
        assert_eq!(traffic.this_week(), 15.0);
        // Seven days after the first ten tons entered, only the five are left.
        for _ in 0..4 {
            traffic.next_day();
        }
        assert_eq!(traffic.this_week(), 5.0);
        for _ in 0..3 {
            traffic.next_day();
        }
        assert_eq!(traffic.this_week(), 0.0);
    }

    #[test]
    fn the_busiest_week_counts_bookings_up_to_six_days_before_and_after() {
        let mut traffic = Traffic::default();
        traffic.book(0, 10.0);
        traffic.book(8, 4.0);
        // Day 2 shares a week with day 0 and a week with day 8, but never with both.
        assert_eq!(traffic.busiest_week(2), 10.0);
        assert_eq!(traffic.busiest_week(7), 4.0);
        traffic.book(5, 1.0);
        assert_eq!(traffic.busiest_week(2), 11.0);
        assert_eq!(traffic.busiest_week(7), 5.0);
        assert_eq!(traffic.busiest_week(15), 0.0);
    }

    #[test]
    fn busiest_week_matches_naive_sums_across_wrapped_ring_buffer() {
        let mut traffic = Traffic::default();
        traffic.book(20, 1.0);
        for step in 0..80 {
            traffic.next_day();
            traffic.book(12, f64::from(step % 5 + 1));
            if step % 3 == 0 {
                traffic.book(3, 2.5);
            }
        }
        let (_, tail) = traffic.by_day.as_slices();
        assert!(!tail.is_empty(), "expected VecDeque to wrap around");
        let flat: Vec<f64> = traffic.by_day.iter().copied().collect();
        for ahead in 0..20 {
            let mut expected = 0.0f64;
            for first in ahead..=ahead + TODAY {
                if first >= flat.len() {
                    break;
                }
                let stop = (first + WEEK).min(flat.len());
                let sum = flat[first..stop].iter().fold(0.0, |acc, &x| acc + x);
                expected = expected.max(sum);
            }
            assert_eq!(
                traffic.busiest_week(ahead).to_bits(),
                expected.to_bits(),
                "ahead={ahead}"
            );
        }
    }
}
