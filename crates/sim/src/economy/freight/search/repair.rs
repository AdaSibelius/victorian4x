//! Invalidation and reconnection when links change or a cheaper route reaches an expanded place.

use defs::LinkId;

use super::{step_cost, Label, Search, EMPTY_TREE, NOTHING};
use crate::economy::freight::standing::{Place, Standing};
use crate::economy::freight::terms::{Map, Terms};

impl Search {
    /// A link can be used again.
    pub(in crate::economy::freight) fn reopen(
        &mut self,
        map: &Map,
        standing: &Standing,
        terms: &Terms,
        link: LinkId,
    ) {
        let rate = terms.rate(map, link);
        let limit = terms.limit();
        for (from, to) in map.network.ends(link) {
            let from_host = standing.holder(from);
            let domestic = from_host == standing.holder(to);
            for place in standing.at(from) {
                let idx = place.0 as usize;
                let may_leave = standing.may_leave(place);
                if !self.led_on[idx] || (!domestic && !may_leave) {
                    continue;
                }
                let freight = self.cost[idx] + rate;
                if freight >= limit {
                    continue;
                }
                let label = self.labels[idx];
                let Some(next) = standing.onward(label.origin, from_host, may_leave, to) else {
                    continue;
                };
                if freight >= self.cost[next.0 as usize] {
                    continue;
                }
                let (next_cost, next_label) = step_cost(
                    map,
                    terms,
                    &label,
                    freight,
                    (to, standing.may_leave(next)),
                    (link, rate),
                );
                self.improve(map, standing, terms, (next, place), next_cost, next_label);
            }
        }
    }

    /// Maintain `parent` and the intrusive child list of each parent in O(1).
    pub(super) fn set_parent(&mut self, place: Place, new_parent: Place) {
        let idx = place.0 as usize;
        let old_parent = self.tree[idx].parent;
        if old_parent == new_parent {
            return;
        }
        if old_parent != Place::NONE && old_parent != place {
            let prev = self.tree[idx].prev_sibling;
            let next = self.tree[idx].next_sibling;
            if prev != Place::NONE {
                self.tree[prev.0 as usize].next_sibling = next;
            } else {
                self.tree[old_parent.0 as usize].first_child = next;
            }
            if next != Place::NONE {
                self.tree[next.0 as usize].prev_sibling = prev;
            }
            self.tree[idx].prev_sibling = Place::NONE;
            self.tree[idx].next_sibling = Place::NONE;
        }
        self.tree[idx].parent = new_parent;
        if new_parent != Place::NONE && new_parent != place {
            let np = new_parent.0 as usize;
            let head = self.tree[np].first_child;
            self.tree[idx].next_sibling = head;
            if head != Place::NONE {
                self.tree[head.0 as usize].prev_sibling = place;
            }
            self.tree[np].first_child = place;
        }
    }

    /// Something about these places is not true any more. Look for other ways to them, and to
    /// everywhere that is reached through them.
    pub(in crate::economy::freight) fn replace(
        &mut self,
        map: &Map,
        standing: &Standing,
        terms: &Terms,
        places: &[Place],
    ) {
        self.forget(places);
        self.look_around(map, standing, terms);
    }

    /// Drop some places and everywhere that is reached through them into `self.lost`.
    /// Only roots are detached from surviving parents; descendants are cleared in bulk.
    fn forget(&mut self, places: &[Place]) {
        self.open.clear();
        self.lost.clear();
        for &place in places {
            if self.cost[place.0 as usize].is_finite() {
                self.set_parent(place, Place::NONE);
                self.open.push(place);
            }
        }
        while let Some(place) = self.open.pop() {
            let idx = place.0 as usize;
            if self.cost[idx].is_infinite() {
                continue;
            }
            self.cost[idx] = f64::INFINITY;
            self.lost.push(place);
            let mut child = self.tree[idx].first_child;
            self.tree[idx] = EMPTY_TREE;
            if std::mem::take(&mut self.led_on[idx]) {
                while child != Place::NONE {
                    let c_idx = child.0 as usize;
                    debug_assert!(self.cost[c_idx].is_finite());
                    self.open.push(child);
                    child = self.tree[c_idx].next_sibling;
                }
            } else {
                debug_assert_eq!(child, Place::NONE);
                self.frontier.remove(place);
            }
        }
    }

    pub(super) fn push_children(&mut self, place: Place) {
        let mut child = self.tree[place.0 as usize].first_child;
        while child != Place::NONE {
            let idx = child.0 as usize;
            debug_assert!(self.cost[idx].is_finite());
            self.open.push(child);
            child = self.tree[idx].next_sibling;
        }
    }

    /// Reach lost places from the places around them, pushing each updated place once.
    fn look_around(&mut self, map: &Map, standing: &Standing, terms: &Terms) {
        let limit = terms.limit();
        let has_barred = terms.has_barred();
        for i in 0..self.lost.len() {
            let place = self.lost[i];
            let (node, host, may_leave, slot, origin_row) = standing.leading_info(place);
            let info = (host, slot, origin_row);
            let home_ask = (terms.sells(node) && standing.home(node) == place)
                .then(|| terms.ask(node))
                .filter(|&ask| ask < limit);
            if may_leave {
                let mut best_cost = home_ask.unwrap_or(f64::INFINITY);
                let mut best_parent = if home_ask.is_some() {
                    place
                } else {
                    Place::NONE
                };
                let mut best_hop: Option<(LinkId, f64)> = None;
                for &exit in map.network.graph.exits(node) {
                    let rate = if has_barred {
                        terms.rate(map, exit.link)
                    } else {
                        map.network.now(exit.link)
                    };
                    if rate >= limit {
                        continue;
                    }
                    standing.for_each_leading_with(info, exit.to, |near| {
                        let near_idx = near.0 as usize;
                        if !self.led_on[near_idx] {
                            return;
                        }
                        let total = self.cost[near_idx] + rate;
                        if total < best_cost && total < limit {
                            best_cost = total;
                            best_parent = near;
                            best_hop = Some((exit.link, rate));
                        }
                    });
                }
                if best_cost.is_finite() {
                    let label = match best_hop {
                        Some((link, rate)) => {
                            let near_label = self.labels[best_parent.0 as usize];
                            debug_assert_eq!(near_label.toll, 0.0);
                            Label {
                                toll: 0.0,
                                rate,
                                link,
                                days: near_label.days + map.network.days(link),
                                ..near_label
                            }
                        }
                        None => Label {
                            seller: node,
                            origin: host,
                            ..NOTHING
                        },
                    };
                    let idx = place.0 as usize;
                    self.cost[idx] = best_cost;
                    self.set_parent(place, best_parent);
                    self.labels[idx] = label;
                    self.frontier.push_or_decrease(place, best_cost);
                }
            } else {
                let mut best = match home_ask {
                    Some(ask) => (
                        ask,
                        place,
                        Label {
                            seller: node,
                            origin: host,
                            ..NOTHING
                        },
                    ),
                    None => (f64::INFINITY, Place::NONE, NOTHING),
                };
                for &exit in map.network.graph.exits(node) {
                    let rate = if has_barred {
                        terms.rate(map, exit.link)
                    } else {
                        map.network.now(exit.link)
                    };
                    if rate >= limit {
                        continue;
                    }
                    standing.for_each_leading_with(info, exit.to, |near| {
                        let near_idx = near.0 as usize;
                        if !self.led_on[near_idx] {
                            return;
                        }
                        let freight = self.cost[near_idx] + rate;
                        if freight >= best.0 || freight >= limit {
                            return;
                        }
                        let (total, label) = step_cost(
                            map,
                            terms,
                            &self.labels[near_idx],
                            freight,
                            (node, false),
                            (exit.link, rate),
                        );
                        if total < best.0 && total < limit {
                            best = (total, near, label);
                        }
                    });
                }
                if best.0.is_finite() {
                    let idx = place.0 as usize;
                    self.cost[idx] = best.0;
                    self.set_parent(place, best.1);
                    self.labels[idx] = best.2;
                    self.frontier.push_or_decrease(place, best.0);
                }
            }
        }
    }
}
