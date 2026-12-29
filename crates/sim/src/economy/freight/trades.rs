//! Which trades pay, and which of them come first.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, VecDeque};

use defs::{Defs, GoodId, LinkId, LinkPriority, NodeId};

use super::changes::Changes;
use super::search::{Hop, Search, View};

/// Few origins need more trades than this to sell out. Those that do get four times as many the
/// next time.
const FIRST_BATCH: usize = 4;

/// Bringing one good from one market to another.
#[derive(Clone, Debug)]
pub(super) struct Trade {
    pub(super) good: GoodId,
    pub(super) from: NodeId,
    pub(super) to: NodeId,
    /// Pounds of tariff per unit.
    pub(super) duty: f64,
    pub(super) profit_per_ton: f64,
    /// Whether a link on the way is to carry other goods first.
    pub(super) waits: bool,
    /// In the order travelled.
    pub(super) route: Vec<Hop>,
}

/// The best trade comes first, and of equally good ones the one with the first IDs.
impl Ord for Trade {
    fn cmp(&self, other: &Self) -> Ordering {
        let ids = |trade: &Self| (trade.good, trade.from, trade.to);
        let profit = self.profit_per_ton.total_cmp(&other.profit_per_ton);
        profit.then_with(|| ids(other).cmp(&ids(self)))
    }
}

impl PartialOrd for Trade {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Trade {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Trade {}

/// What one node has to spare of one good, and where it could go.
struct Lot {
    good: GoodId,
    from: NodeId,
    /// The next trades of this round.
    batch: VecDeque<Trade>,
    /// Trades looked up in this round, including those of `batch`.
    drawn: usize,
    /// Whether `batch` holds all that are left.
    complete: bool,
    /// The last round that looked for trades.
    round: u32,
    /// Whether a full link cut a trade short or shut one out.
    crowded: bool,
    /// Everything the trades of that round depend on: the nodes they could have led through, and
    /// the links in between.
    reached: Vec<(NodeId, LinkId)>,
}

/// Everything that is for sale to other nodes.
pub(super) struct Lots {
    lots: Vec<Lot>,
    search: Search,
}

/// Trades of a round, best first, each looked up when its turn comes.
pub(super) struct Round {
    best: BinaryHeap<(Trade, usize)>,
}

impl Lots {
    pub(super) fn new(view: View) -> Self {
        let nodes = &view.state.nodes.owner;
        let mut lots = Vec::new();
        for good in view.defs.goods.ids() {
            for from in nodes.ids() {
                if view.outlook.sends(view.state, view.defs, from, good) {
                    lots.push(Lot {
                        good,
                        from,
                        batch: VecDeque::new(),
                        drawn: 0,
                        complete: false,
                        round: 0,
                        crowded: true,
                        reached: Vec::new(),
                    });
                }
            }
        }
        Self {
            lots,
            search: Search::new(nodes.len()),
        }
    }

    /// Look for trades again wherever the result could differ from the last time: something on the
    /// way has changed since or, if there is `more_room`, a link was full.
    pub(super) fn start_round(
        &mut self,
        view: View,
        changes: &Changes,
        more_room: bool,
    ) -> Round {
        let mut best = BinaryHeap::new();
        let (state, defs) = (view.state, view.defs);
        self.lots
            .retain(|lot| view.outlook.sends(state, defs, lot.from, lot.good));
        for index in 0..self.lots.len() {
            let lot = &mut self.lots[index];
            if lot.round > 0 && !(more_room && lot.crowded) && !lot.is_affected(changes) {
                continue;
            }
            lot.round = changes.round();
            lot.batch.clear();
            (lot.drawn, lot.complete, lot.crowded) = (0, false, false);
            best.extend(self.next(view, index).map(|trade| (trade, index)));
        }
        Round { best }
    }

    /// The best trade left of a lot.
    pub(super) fn next(&mut self, view: View, index: usize) -> Option<Trade> {
        let lot = &mut self.lots[index];
        if lot.batch.is_empty() && !lot.complete {
            let count = FIRST_BATCH.max(3 * lot.drawn);
            let found = self
                .search
                .run(view, lot.good, lot.from, (lot.drawn, count));
            lot.drawn += found.trades.len();
            lot.complete = found.complete;
            lot.crowded |= found.blocked;
            lot.batch = found.trades.into();
            lot.reached.clear();
            lot.reached.extend(self.search.reached());
        }
        lot.batch.pop_front()
    }

    pub(super) fn crowd(&mut self, index: usize) {
        self.lots[index].crowded = true;
    }

    /// Whether more room on the links could bring more trade.
    pub(super) fn any_crowded(&self, view: View) -> bool {
        let mut lots = self.lots.iter();
        lots.any(|lot| lot.crowded && view.outlook.sends(view.state, view.defs, lot.from, lot.good))
    }
}

impl Lot {
    fn is_affected(&self, changes: &Changes) -> bool {
        let since = self.round;
        changes.at_node(self.from, self.good) >= since
            || self.reached.iter().any(|(node, link)| {
                changes.on_link(*link) >= since || changes.at_node(*node, self.good) >= since
            })
    }
}

impl Round {
    pub(super) fn pop(&mut self) -> Option<(Trade, usize)> {
        self.best.pop()
    }

    pub(super) fn push(&mut self, trade: Trade, index: usize) {
        self.best.push((trade, index));
    }
}

pub(super) fn carries_first(defs: &Defs, priority: LinkPriority, good: GoodId) -> bool {
    match priority {
        LinkPriority::Profit => true,
        LinkPriority::Necessities => defs
            .professions
            .iter()
            .any(|profession| profession.basic_needs.iter().any(|need| need.good == good)),
        LinkPriority::Materials => defs
            .methods
            .iter()
            .any(|method| method.inputs.iter().any(|input| input.good == good)),
    }
}
