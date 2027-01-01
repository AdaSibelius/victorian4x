//! A screen that lists its rows group by group, those of one opened group, or all one by one.

use std::hash::Hash;
use std::sync::Arc;

use defs::NodeId;

use super::grouped::{self, Group};
use super::kept;
use super::table::{Column, Marks, Table};
use crate::facts::Facts;
use crate::selection::Subject;
use crate::shell::{Opens, Scope, ShellState};
use crate::ui::view::View;

/// The columns of a table, and what egui keeps their widths and their order under.
pub type Columns<R> = (&'static str, &'static [Column<R>]);
pub type GroupOf<L> = Group<<L as Listing>::Open, <L as Listing>::Details>;

pub trait Listing: Sized + 'static {
    type Row: Send + Sync;
    /// What the rows can be grouped by.
    type By: Copy + PartialEq + Send + Sync + 'static;
    /// Which group a row belongs to. Groups are listed in this order.
    type Open: Opens + Ord + Hash + Send + Sync;
    /// What a row for a group says beside its title and its extent.
    type Details: Send + Sync;

    /// Tells it from the other ledgers.
    const NAME: &'static str;
    const OPTIONS: &'static [(Self::By, &'static str)];
    /// The option for a list of all rows.
    const NOTHING: Self::By;

    fn by(shell: &mut ShellState) -> &mut Self::By;
    fn rows(facts: Facts<'_>, scope: Scope) -> impl Iterator<Item = Self::Row>;
    /// `None` when nothing is grouped.
    fn group_of(facts: Facts<'_>, by: Self::By, row: &Self::Row) -> Option<Self::Open>;
    fn groups(facts: Facts<'_>, scope: Scope, by: Self::By) -> Vec<GroupOf<Self>>;

    fn subject(row: &Self::Row) -> Subject;
    /// The group that the selected subject stands for, or belongs to, if it is in scope.
    fn group_about(
        facts: Facts<'_>,
        scope: Scope,
        by: Self::By,
        chosen: Subject,
    ) -> Option<Self::Open>;

    fn columns(open: Option<Self::Open>) -> Columns<Self::Row>;
    fn group_columns(by: Self::By) -> Columns<GroupOf<Self>>;

    /// What the button back to the groups says.
    fn all_groups(by: Self::By) -> &'static str;
    fn title(facts: Facts<'_>, open: Self::Open) -> String;
    /// How far something goes in an opened group.
    fn note(facts: Facts<'_>, open: Self::Open, rows: &[Self::Row]) -> String;
}

/// Rows one by one, and for those of a group a note on them.
struct Listed<R> {
    rows: Vec<R>,
    note: String,
}

pub fn is_in(facts: Facts<'_>, scope: Scope, node: NodeId) -> bool {
    scope == Scope::World || facts.is_ours(node)
}

/// One row for each group. `sum_up` gets the rows of a group in the order of the list.
pub fn gather<L: Listing>(
    facts: Facts<'_>,
    scope: Scope,
    by: L::By,
    sum_up: impl Fn(L::Open, &[L::Row]) -> GroupOf<L>,
) -> Vec<GroupOf<L>> {
    let rows = L::rows(facts, scope);
    let mut rows: Vec<_> = rows
        .filter_map(|row| Some((L::group_of(facts, by, &row)?, row)))
        .collect();
    // Stable, so the rows of a group stay as they were.
    rows.sort_by_key(|(open, _)| *open);
    let (opens, rows): (Vec<_>, Vec<_>) = rows.into_iter().unzip();
    let mut rest = &rows[..];
    let groups = opens.chunk_by(|a, b| a == b).map(|opens| {
        let (rows, later) = rest.split_at(opens.len());
        rest = later;
        sum_up(opens[0], rows)
    });
    groups.collect()
}

pub fn show<L: Listing>(ui: &mut egui::Ui, view: &mut View<'_>) {
    let (scope, by) = (view.shell.scope, *L::by(view.shell));
    // What was open may be out of scope by now; the list of all groups then takes its place. F2
    // may also have left a group open on World, and not group its own companies.
    let open = L::Open::slot(view.shell).filter(|_| by != L::NOTHING);
    let open = open.map(|open| (open, listed::<L>(ui, view, by, Some(open))));
    let open = open.filter(|(_, listed)| !listed.rows.is_empty());
    ui.horizontal(|ui| {
        if let Some((open, listed)) = &open {
            let title = L::title(view.facts, *open);
            grouped::way_back::<L::Open>(ui, view, &[(L::all_groups(by), None)], &title);
            ui.weak(&listed.note);
        }
        if let Some(by) = grouped::choice(ui, by, L::OPTIONS) {
            *L::by(view.shell) = by;
            *L::Open::slot(view.shell) = None;
        }
    });

    let (open, listed) = match open {
        Some((open, listed)) => (Some(open), listed),
        None if by == L::NOTHING => (None, listed::<L>(ui, view, by, None)),
        None => return list_groups::<L>(ui, view, by),
    };
    let (id, columns) = L::columns(open);
    let table = Table {
        id,
        list: Some(egui::Id::new((open, scope))),
        columns,
        marks: Marks::Subjects(|row| Some(L::subject(row))),
    };
    table.show(ui, view, &listed.rows);
}

fn listed<L: Listing>(
    ui: &egui::Ui,
    view: &View<'_>,
    by: L::By,
    open: Option<L::Open>,
) -> Arc<Listed<L::Row>> {
    let (facts, scope) = (view.facts, view.shell.scope);
    let id = egui::Id::new((L::NAME, "listed"));
    kept::once(ui, facts, id, (scope, by, open), || {
        let rows = L::rows(facts, scope);
        let listed = rows.filter(|row| open.is_none() || L::group_of(facts, by, row) == open);
        // Without it, a list of all markets is copied again and again while it grows.
        let most = listed.size_hint().1;
        let mut rows = Vec::with_capacity(most.unwrap_or_default());
        rows.extend(listed);
        let note = open.map_or_else(String::new, |open| L::note(facts, open, &rows));
        Listed { rows, note }
    })
}

fn list_groups<L: Listing>(ui: &mut egui::Ui, view: &mut View<'_>, by: L::By) {
    let (facts, scope) = (view.facts, view.shell.scope);
    let id = egui::Id::new((L::NAME, "groups"));
    let groups = kept::once(ui, facts, id, (scope, by), || L::groups(facts, scope, by));
    let chosen = view.shell.selection;
    let chosen = chosen.and_then(|chosen| L::group_about(facts, scope, by, chosen.subject));
    let (id, columns) = L::group_columns(by);
    let table = Table {
        id,
        list: Some(egui::Id::new(scope)),
        columns,
        marks: Marks::These(&|group| chosen.is_some() && group.opens == chosen),
    };
    table.show(ui, view, &groups);
}
