//! What a ledger groups its rows by, and which group it lists one by one.

use defs::{GoodId, NodeId};

use super::ShellState;
use crate::alerts::Part;

/// A group that can be opened. It then takes the place of the list of all groups.
pub trait Opens: Copy + 'static {
    /// Where the shell keeps which one is open.
    fn slot(shell: &mut ShellState) -> &mut Option<Self>;
}

/// Which alerts F1 lists one by one, instead of one row for each kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenProblem {
    pub kind: &'static str,
    /// Only this good or type of building, place by place.
    pub part: Option<Part>,
}

impl Opens for OpenProblem {
    fn slot(shell: &mut ShellState) -> &mut Option<Self> {
        &mut shell.open_problem
    }
}

/// What F3 has one row for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MarketsBy {
    Good,
    Place,
    /// Every good at every place.
    Nothing,
}

/// The markets that F3 lists one by one: those of a good, or those at a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OpenMarkets {
    Of(GoodId),
    At(NodeId),
}

impl Opens for OpenMarkets {
    fn slot(shell: &mut ShellState) -> &mut Option<Self> {
        &mut shell.open_markets
    }
}
