//! The cheapest way between any two nodes.

use defs::{IdVec, LinkId, NodeId};

const MAX_HOPS: usize = 3;

/// A link that can be used from `from` to `to`, at `cost` pounds per ton.
#[derive(Clone, Copy, Debug)]
pub(super) struct Edge {
    pub(super) from: NodeId,
    pub(super) to: NodeId,
    pub(super) link: LinkId,
    pub(super) cost: f64,
}

/// The end of a route: what the whole of it costs, and the link it arrives by.
#[derive(Clone, Copy, Debug)]
struct Arrival {
    cost: f64,
    last: Edge,
}

type Table = IdVec<NodeId, IdVec<NodeId, Option<Arrival>>>;

pub(super) struct Routes {
    /// By origin and destination: first the routes of one link, then of up to two, and so on.
    by_hops: Vec<Table>,
}

impl Routes {
    // SLICE-ONLY: Floyd-Warshall on cost/ton (max 3 hops) for <= 50 nodes
    /// `passes` tells whether goods from its first node that reached the second may go on to the
    /// third.
    pub(super) fn new(
        nodes: usize,
        edges: &[Edge],
        passes: impl Fn(NodeId, NodeId, NodeId) -> bool,
    ) -> Self {
        let row: IdVec<NodeId, Option<Arrival>> = (0..nodes).map(|_| None).collect();
        let mut table: Table = (0..nodes).map(|_| row.clone()).collect();
        for edge in edges {
            improve(&mut table[edge.from][edge.to], edge.cost, *edge);
        }
        let mut by_hops = vec![table];
        while by_hops.len() < MAX_HOPS {
            let shorter = &by_hops[by_hops.len() - 1];
            let mut table = shorter.clone();
            for origin in shorter.ids() {
                for edge in edges {
                    let there = shorter[origin][edge.from];
                    let there = there.filter(|_| passes(origin, edge.from, edge.to));
                    if let Some(there) = there {
                        let best = &mut table[origin][edge.to];
                        improve(best, there.cost + edge.cost, *edge);
                    }
                }
            }
            by_hops.push(table);
        }
        Self { by_hops }
    }

    /// Pounds per ton. `None` when no route connects the nodes.
    pub(super) fn cost(&self, from: NodeId, to: NodeId) -> Option<f64> {
        self.by_hops[MAX_HOPS - 1][from][to].map(|arrival| arrival.cost)
    }

    /// The cheapest route, in the order travelled. Empty when there is none.
    pub(super) fn legs(&self, from: NodeId, to: NodeId) -> Vec<Edge> {
        let mut legs = Vec::with_capacity(MAX_HOPS);
        let mut at = to;
        for table in self.by_hops.iter().rev() {
            if at == from {
                break;
            }
            let Some(arrival) = table[from][at] else {
                break;
            };
            legs.push(arrival.last);
            at = arrival.last.from;
        }
        legs.reverse();
        legs
    }
}

/// Of equally cheap ways the first one found stays, so the choice does not depend on chance.
fn improve(best: &mut Option<Arrival>, cost: f64, last: Edge) {
    if best.is_none_or(|best| cost < best.cost) {
        *best = Some(Arrival { cost, last });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Links in both directions, numbered in the order given.
    fn routes(nodes: usize, links: &[(u32, u32, f64)]) -> Routes {
        routes_through(nodes, links, |_, _, _| true)
    }

    fn routes_through(
        nodes: usize,
        links: &[(u32, u32, f64)],
        passes: impl Fn(NodeId, NodeId, NodeId) -> bool,
    ) -> Routes {
        let edges: Vec<Edge> = (0..)
            .zip(links)
            .flat_map(|(link, &(a, b, cost))| {
                [(a, b), (b, a)].map(|(from, to)| Edge {
                    from: NodeId(from),
                    to: NodeId(to),
                    link: LinkId(link),
                    cost,
                })
            })
            .collect();
        Routes::new(nodes, &edges, passes)
    }

    fn links(routes: &Routes, from: u32, to: u32) -> Vec<u32> {
        let legs = routes.legs(NodeId(from), NodeId(to));
        legs.iter().map(|edge| edge.link.0).collect()
    }

    #[test]
    fn a_detour_is_taken_when_it_costs_less() {
        // 0 - 1 directly for 10, or over 2 and 3 for 2 + 3 + 4.
        let routes = routes(4, &[(0, 1, 10.0), (0, 2, 2.0), (2, 3, 3.0), (3, 1, 4.0)]);
        assert_eq!(routes.cost(NodeId(0), NodeId(1)), Some(9.0));
        assert_eq!(links(&routes, 0, 1), [1, 2, 3]);
        assert_eq!(links(&routes, 1, 0), [3, 2, 1]);
        assert_eq!(links(&routes, 0, 3), [1, 2]);
    }

    #[test]
    fn of_two_links_between_the_same_nodes_the_cheaper_is_used() {
        let routes = routes(2, &[(0, 1, 5.0), (0, 1, 3.0), (0, 1, 3.0)]);
        assert_eq!(links(&routes, 0, 1), [1]);
    }

    #[test]
    fn goods_go_around_a_node_that_does_not_let_them_pass() {
        // 0 - 1 over 2 for 2, or over 3 for 6. Goods from 0 may not pass 2; those from 1 may.
        let links_of = [(0, 2, 1.0), (2, 1, 1.0), (0, 3, 3.0), (3, 1, 3.0)];
        let passes = |origin, via, _| (origin, via) != (NodeId(0), NodeId(2));
        let routes = routes_through(4, &links_of, passes);
        assert_eq!(routes.cost(NodeId(0), NodeId(1)), Some(6.0));
        assert_eq!(links(&routes, 0, 1), [2, 3]);
        assert_eq!(links(&routes, 1, 0), [1, 0]);
    }

    #[test]
    fn a_route_has_at_most_three_links() {
        // A chain of four links, and a dear direct one between its ends.
        let chain = [(0, 1, 1.0), (1, 2, 1.0), (2, 3, 1.0), (3, 4, 1.0)];
        let chained = routes(5, &chain);
        assert_eq!(chained.cost(NodeId(0), NodeId(3)), Some(3.0));
        assert_eq!(chained.cost(NodeId(0), NodeId(4)), None);
        assert_eq!(links(&chained, 0, 4), [0_u32; 0]);
        let direct = routes(5, &[&chain[..], &[(0, 4, 50.0)]].concat());
        assert_eq!(direct.cost(NodeId(0), NodeId(4)), Some(50.0));
        assert_eq!(links(&direct, 0, 4), [4]);
    }
}
