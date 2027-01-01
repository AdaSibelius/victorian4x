//! Per-snapshot summary caches for world-scale Shortage and FreightLoad map lenses.

use std::sync::Mutex;

use defs::{GoodId, Measure, NodeId};

use super::colors::{CONGESTION_THRESHOLD, SHORTAGE_THRESHOLD};
use super::lenses::worst_shortage;
use crate::facts::Facts;

type CountKey = (usize, u64, usize);
type ShortageEntry = (CountKey, Vec<Option<(GoodId, f64)>>, usize);

static SHORTAGE_TABLE: Mutex<Option<ShortageEntry>> = Mutex::new(None);
static CONGESTED_CACHE: Mutex<Option<(CountKey, usize)>> = Mutex::new(None);

fn count_key(facts: Facts<'_>) -> CountKey {
    (
        facts.snapshot as *const defs::Snapshot as usize,
        facts.snapshot.days_elapsed,
        facts.snapshot.figures.count(),
    )
}

fn ensure_shortage_table(facts: Facts<'_>) -> (Vec<Option<(GoodId, f64)>>, usize) {
    let key = count_key(facts);
    if let Ok(guard) = SHORTAGE_TABLE.lock() {
        if let Some((cached, ref table, count)) = *guard {
            if cached == key {
                return (table.clone(), count);
            }
        }
    }
    let n = facts.defs.scenario.nodes.len();
    let mut table: Vec<Option<(GoodId, f64)>> = vec![None; n];
    let start = Measure::PriceOverNormal(NodeId(0), GoodId(0));
    for (measure, val) in facts.snapshot.figures.values_from(start) {
        if let Measure::PriceOverNormal(node, good) = measure {
            if !val.is_finite() {
                continue;
            }
            let slot = &mut table[node.0 as usize];
            if slot.is_none_or(|(g, v)| val > v || (val == v && good < g)) {
                *slot = Some((good, val));
            }
        }
    }
    let count = table
        .iter()
        .filter(|entry| entry.is_some_and(|(_, v)| v >= SHORTAGE_THRESHOLD))
        .count();
    if let Ok(mut guard) = SHORTAGE_TABLE.lock() {
        *guard = Some((key, table.clone(), count));
    }
    (table, count)
}

/// Fast O(1) lookup of peak `PriceOverNormal` for `node` on large maps.
pub(super) fn fast_worst_shortage(facts: Facts<'_>, node: NodeId) -> Option<(GoodId, f64)> {
    if facts.defs.scenario.nodes.len() <= 200 {
        return worst_shortage(facts, node);
    }
    let key = count_key(facts);
    if let Ok(guard) = SHORTAGE_TABLE.lock() {
        if let Some((cached, ref table, _)) = *guard {
            if cached == key {
                return table[node.0 as usize];
            }
        }
    }
    let (table, _) = ensure_shortage_table(facts);
    table[node.0 as usize]
}

/// Count nodes with at least one good at or above `SHORTAGE_THRESHOLD`, cached per snapshot.
pub fn shortage_count(facts: Facts<'_>) -> usize {
    if facts.defs.scenario.nodes.len() <= 200 {
        return facts
            .snapshot
            .owners
            .ids()
            .filter(|node| {
                worst_shortage(facts, *node).is_some_and(|(_, v)| v >= SHORTAGE_THRESHOLD)
            })
            .count();
    }
    let key = count_key(facts);
    if let Ok(guard) = SHORTAGE_TABLE.lock() {
        if let Some((cached, _, count)) = *guard {
            if cached == key {
                return count;
            }
        }
    }
    ensure_shortage_table(facts).1
}

/// Count links at or above `CONGESTION_THRESHOLD`, cached per snapshot on large maps.
pub fn congested_count(facts: Facts<'_>) -> usize {
    if facts.defs.scenario.nodes.len() <= 200 {
        return count_congested(facts);
    }
    let key = count_key(facts);
    if let Ok(guard) = CONGESTED_CACHE.lock() {
        if let Some((cached, count)) = *guard {
            if cached == key {
                return count;
            }
        }
    }
    let count = count_congested(facts);
    if let Ok(mut guard) = CONGESTED_CACHE.lock() {
        *guard = Some((key, count));
    }
    count
}

fn count_congested(facts: Facts<'_>) -> usize {
    let loads = facts
        .snapshot
        .figures
        .values_from(Measure::LinkLoad(defs::LinkId(0)));
    loads
        .filter(|(_, load)| *load >= CONGESTION_THRESHOLD)
        .count()
}

/// Count sea lanes with a positive blockade figure using a contiguous range scan.
pub(super) fn closed_sea_lanes_count(facts: Facts<'_>) -> usize {
    let blockades = facts
        .snapshot
        .figures
        .values_from(Measure::Blockade(defs::LinkId(0)));
    blockades.filter(|(_, share)| *share > 0.0).count()
}
