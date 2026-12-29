//! The links of the map as a graph, and the shortest ways over it. Which links are open, and what
//! using them takes, is up to the caller.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use defs::{Defs, Id, IdVec, LinkId, NodeId};

/// A link, seen from the node at its other end.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Exit {
    pub(crate) to: NodeId,
    pub(crate) link: LinkId,
}

pub(crate) struct Graph {
    /// Where the exits of each node begin; those of the last one end with the list.
    first: Vec<usize>,
    /// Those of one node are next to each other, in the order of their links.
    exits: Vec<Exit>,
}

impl Graph {
    pub(crate) fn new(defs: &Defs) -> Self {
        let (nodes, links) = (&defs.scenario.nodes, &defs.scenario.links);
        let mut first = vec![0; nodes.len() + 1];
        for link in links.iter() {
            first[link.from.index() + 1] += 1;
            first[link.to.index() + 1] += 1;
        }
        for node in 0..nodes.len() {
            first[node + 1] += first[node];
        }
        let blank = Exit {
            to: NodeId(0),
            link: LinkId(0),
        };
        let mut exits = vec![blank; 2 * links.len()];
        let mut next = first.clone();
        for link in links.ids() {
            let def = &links[link];
            for (from, to) in [(def.from, def.to), (def.to, def.from)] {
                exits[next[from.index()]] = Exit { to, link };
                next[from.index()] += 1;
            }
        }
        Self { first, exits }
    }

    pub(crate) fn exits(&self, node: NodeId) -> &[Exit] {
        &self.exits[self.first[node.index()]..self.first[node.index() + 1]]
    }

    /// The least sum of a start's value and the lengths from there, for every node. No length is
    /// negative; links of infinite length cannot be used. Nodes that no way leads to are infinitely
    /// far.
    pub(crate) fn nearest(
        &self,
        starts: impl IntoIterator<Item = (NodeId, f64)>,
        length: impl Fn(LinkId) -> f64,
    ) -> IdVec<NodeId, f64> {
        let nodes = self.first.len() - 1;
        let mut best: IdVec<NodeId, f64> = (0..nodes).map(|_| f64::INFINITY).collect();
        let mut frontier = BinaryHeap::new();
        for (node, value) in starts {
            if value < best[node] {
                best[node] = value;
                frontier.push(Ranked {
                    rank: -value,
                    item: node,
                });
            }
        }
        while let Some(Ranked { rank, item: node }) = frontier.pop() {
            if -rank > best[node] {
                continue;
            }
            for exit in self.exits(node) {
                let there = best[node] + length(exit.link);
                if there < best[exit.to] {
                    best[exit.to] = there;
                    frontier.push(Ranked {
                        rank: -there,
                        item: exit.to,
                    });
                }
            }
        }
        best
    }
}

/// Something in a queue that serves the highest rank first, and of equal ones the first item.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ranked<T> {
    pub(crate) rank: f64,
    pub(crate) item: T,
}

impl<T: Ord> Ord for Ranked<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        let rank = self.rank.total_cmp(&other.rank);
        rank.then_with(|| other.item.cmp(&self.item))
    }
}

impl<T: Ord> PartialOrd for Ranked<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T: Ord> PartialEq for Ranked<T> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl<T: Ord> Eq for Ranked<T> {}
