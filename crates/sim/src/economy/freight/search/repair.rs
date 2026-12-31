//! Invalidation and reconnection when links change or a cheaper route reaches an expanded place.

use defs::LinkId;

use super::{step_cost, Label, Search, NOTHING};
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
    fn forget(&mut self, places: &[Place]) {
        self.open.clear();
        self.lost.clear();
        self.open.extend_from_slice(places);
        while let Some(place) = self.open.pop() {
            let idx = place.0 as usize;
            if self.cost[idx].is_infinite() {
                continue;
            }
            self.cost[idx] = f64::INFINITY;
            self.set_parent(place, Place::NONE);
            self.lost.push(place);
            if std::mem::take(&mut self.led_on[idx]) {
                self.push_children(place);
            } else {
                self.frontier.remove(place);
            }
        }
    }

    pub(super) fn push_children(&mut self, place: Place) {
        let mut child = self.tree[place.0 as usize].first_child;
        while child != Place::NONE {
            let idx = child.0 as usize;
            let next = self.tree[idx].next_sibling;
            if self.cost[idx].is_finite() {
                self.open.push(child);
            }
            child = next;
        }
    }

    /// Reach lost places from the places around them, pushing each updated place once.
    fn look_around(&mut self, map: &Map, standing: &Standing, terms: &Terms) {
        let limit = terms.limit();
        for i in 0..self.lost.len() {
            let place = self.lost[i];
            let (node, host, may_leave, slot, origin_row) = standing.leading_info(place);
            let mut best = (f64::INFINITY, Place::NONE, NOTHING);
            if terms.sells(node) && standing.home(node) == place {
                let ask = terms.ask(node);
                if ask < best.0 && ask < limit {
                    best = (
                        ask,
                        place,
                        Label {
                            seller: node,
                            origin: host,
                            ..NOTHING
                        },
                    );
                }
            }
            let info = (host, slot, origin_row);
            for exit in map.network.graph.exits(node) {
                let rate = terms.rate(map, exit.link);
                if rate.is_infinite() {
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
                        (node, may_leave),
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
