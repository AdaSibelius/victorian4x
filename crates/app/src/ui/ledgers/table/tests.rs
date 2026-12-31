//! What a table does in each frame, and what it does not do again.

use std::cell::Cell as Counter;
use std::sync::Arc;

use defs::{Date, Defs, Snapshot, TickSpeed};
use runner::Projector;
use sim::World;

use super::*;
use crate::shell::ShellState;
use crate::ui::tests::earth_map::{EARTH_1836, EARTH_SNAPSHOT};

thread_local! {
    static DRAWN: Counter<usize> = const { Counter::new(0) };
}

#[test]
fn only_the_rows_in_sight_are_drawn() {
    const COLUMNS: [Column<u32>; 1] = [Column::new(
        "Row",
        100.0,
        Cell::Text(|_, row| {
            DRAWN.set(DRAWN.get() + 1);
            row.to_string()
        }),
    )];
    let defs = Arc::new(Defs::empty(Date::CAMPAIGN_START));
    let world = World::new(Arc::clone(&defs), 0);
    let snapshot = Projector::default().snapshot(&world, TickSpeed::Pause, None);
    let mut shell = ShellState::default();
    let mut view = View {
        facts: Facts {
            defs: &defs,
            snapshot: &snapshot,
        },
        shell: &mut shell,
        commands: &mut Vec::new(),
    };
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let input = egui::RawInput {
        screen_rect: Some(screen),
        ..Default::default()
    };
    let _ = egui::Context::default().run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let rows = (0..10_000).collect();
            show(ui, &mut view, "rows", &COLUMNS, |_| None, rows);
        });
    });
    // A row is at least 18 points high, so 300 points hold fewer than 20.
    let drawn = DRAWN.get();
    assert!((1..100).contains(&drawn), "{drawn} rows were drawn");
}

/// On the Earth map a ledger has up to 125,000 rows, and to read them all took 0.4 s a frame.
#[test]
fn a_sorted_list_reads_its_rows_once_for_each_snapshot() {
    const ROWS: usize = 5_000;
    const COLUMNS: [Column<usize>; 1] = [Column::new(
        "Row",
        100.0,
        Cell::Text(|_, row| {
            DRAWN.set(DRAWN.get() + 1);
            row.to_string()
        }),
    )];
    let mut snapshot = EARTH_SNAPSHOT.clone();
    let rows: Vec<usize> = (0..ROWS).collect();
    let ctx = egui::Context::default();
    let frame = |snapshot: &Snapshot, list: &str| {
        DRAWN.set(0);
        let facts = Facts {
            defs: &EARTH_1836,
            snapshot,
        };
        let mut view = View {
            facts,
            shell: &mut ShellState::default(),
            commands: &mut Vec::new(),
        };
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
        let input = egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let sort = Sort {
                    column: 0,
                    descending: true,
                };
                let id = ui.id().with(("rows", "sort"));
                ui.data_mut(|data| data.insert_temp(id, Some(sort)));
                let table = Table {
                    id: "rows",
                    list: Some(egui::Id::new(list)),
                    columns: &COLUMNS,
                    marks: Marks::These(&|_| false),
                };
                table.show(ui, &mut view, &rows);
            });
        });
        DRAWN.get() >= ROWS
    };
    assert!(frame(&snapshot, "coal"));
    assert!(!frame(&snapshot, "coal") && !frame(&snapshot, "coal"));
    assert!(frame(&snapshot, "grain"), "another list has another order");
    snapshot.days_elapsed += 1;
    assert!(frame(&snapshot, "grain"), "and so may the next day");
    assert!(!frame(&snapshot, "grain"));
}

/// More rows than one thread reads the keys of.
#[test]
fn a_very_long_list_is_sorted_as_a_whole() {
    const ROWS: usize = 70_000;
    let defs = Arc::new(Defs::empty(Date::CAMPAIGN_START));
    let world = World::new(Arc::clone(&defs), 0);
    let snapshot = Projector::default().snapshot(&world, TickSpeed::Pause, None);
    let facts = Facts {
        defs: &defs,
        snapshot: &snapshot,
    };
    let cell = Cell::Text(|_, row: &usize| format!("{row:05}"));
    let rows: Vec<usize> = (0..ROWS).rev().collect();
    let order = order::order(facts, &cell, &rows, false);
    assert!(order.into_iter().map(|index| rows[index]).eq(0..ROWS));
}
