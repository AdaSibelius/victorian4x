//! Invalidation and reconnection when links change or a cheaper route reaches an expanded place.

use super::{step_cost, Label, Search, NOTHING};
use crate::economy::freight::standing::{Party, Place, Standing};
use crate::economy::freight::terms::{Map, Terms};

impl Search {
    /// Something about these places is not true any more. Look for other ways to them, and to
    /// everywhere that is reached through them.
    pub(in crate::economy::freight) fn replace(
        &mut self,
        map: &Map,
        standing: &Standing,
        terms: &Terms,
        places: &[Place],
    ) {
        self.forget(map, standing, places);
        self.look_around(map, standing, terms);
    }

    /// Drop some places and everywhere that is reached through them into `self.lost`.
    fn forget(&mut self, map: &Map, standing: &Standing, places: &[Place]) {
        self.open.clear();
        self.lost.clear();
        self.open.extend_from_slice(places);
        while let Some(place) = self.open.pop() {
            let idx = place.0 as usize;
            if self.cost[idx].is_infinite() {
                continue;
            }
            self.cost[idx] = f64::INFINITY;
            self.parent[idx] = Place::NONE;
            self.frontier.remove(place);
            self.lost.push(place);
            if std::mem::take(&mut self.led_on[idx]) {
                self.push_children(map, standing, place, self.labels[idx].origin);
            }
        }
    }

    pub(super) fn push_children(
        &mut self,
        map: &Map,
        standing: &Standing,
        place: Place,
        origin: Party,
    ) {
        let node = standing.node_of(place);
        let may_leave = standing.may_leave(place);
        let host = standing.holder(node);
        let exits = if may_leave {
            map.network.graph.exits(node)
        } else {
            map.network.domestic_exits(node)
        };
        for exit in exits {
            if let Some(next) = standing.onward(origin, host, may_leave, exit.to) {
                let next_idx = next.0 as usize;
                if self.parent[next_idx] == place
                    && self.labels[next_idx].link == exit.link
                    && self.cost[next_idx].is_finite()
                {
                    self.open.push(next);
                }
            }
        }
    }

    /// Reach lost places from the places around them, pushing each updated place once.
    fn look_around(&mut self, map: &Map, standing: &Standing, terms: &Terms) {
        let limit = terms.limit();
        for i in 0..self.lost.len() {
            let place = self.lost[i];
            let node = standing.node_of(place);
            let may_leave = standing.may_leave(place);
            let mut best = (f64::INFINITY, Place::NONE, NOTHING);
            if terms.sells(node) && standing.home(node) == place {
                let ask = terms.ask(node);
                if ask < best.0 && ask < limit {
                    best = (
                        ask,
                        place,
                        Label {
                            seller: node,
                            origin: standing.holder(node),
                            ..NOTHING
                        },
                    );
                }
            }
            for exit in map.network.graph.exits(node) {
                let rate = terms.rate(map, exit.link);
                if rate.is_infinite() {
                    continue;
                }
                standing.for_each_leading_to(place, exit.to, |near| {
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
                self.parent[idx] = best.1;
                self.labels[idx] = best.2;
                self.frontier.push_or_decrease(place, best.0);
            }
        }
    }
}
