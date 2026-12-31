//! The alerts on F1: one row for each kind of problem, which opens to its goods or places.

use super::grouped::{self, Group};
use super::table::{Cell, Column, Extent, Marks, Table};
use crate::alerts::{problems, Alert, Part, Problem};
use crate::facts::Facts;
use crate::selection::Subject;
use crate::shell::OpenProblem;
use crate::ui::view::View;

/// All alerts of one kind, or of one part of it.
type Heap = Group<OpenProblem, Worst>;

struct Worst {
    alert: Alert,
    /// The part that the worst stands for, and how far it goes.
    part: Option<(OpenProblem, String)>,
    /// Whether what is selected is among them.
    is_chosen: bool,
}

const KINDS: [Column<Heap>; 5] = heaps("Alert");
const GOODS: [Column<Heap>; 5] = heaps("Good");
const BUILDINGS: [Column<Heap>; 5] = heaps("Building");

const fn heaps(title: &'static str) -> [Column<Heap>; 5] {
    [
        Heap::title(title, 130.0),
        Heap::extent("How far", 236.0),
        Column::new("Worst", 214.0, Cell::Control(worst)),
        Column::new(
            "Value",
            52.0,
            Cell::Number(|_, heap| {
                let worst = &heap.details;
                worst.part.is_none().then_some(worst.alert.measure)
            }),
        ),
        Column::new(
            "",
            80.0,
            Cell::Control(|ui, view, heap| open_screen(ui, view, &heap.details.alert)),
        ),
    ]
}

const ALERTS: [Column<Alert>; 5] = [
    Column::new(
        "Where",
        280.0,
        Cell::Name(|facts, alert| {
            let subject = Subject::of(alert.measure);
            Some((facts.subject(subject), subject))
        }),
    ),
    Column::new("Size", 75.0, Cell::Number(|_, alert| alert.size())),
    Column::new(
        "Because of",
        190.0,
        Cell::Text(|facts, alert| facts.measure(alert.measure)),
    ),
    Column::new("Value", 75.0, Cell::Number(|_, alert| Some(alert.measure))),
    Column::new("", 90.0, Cell::Control(open_screen)),
];

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    let all = problems(view.facts);
    if all.is_empty() {
        crate::ui::empty_state(ui, "Nothing needs your attention.");
        return;
    }
    let facts = view.facts;
    let chosen = view.shell.selection.map(|selection| selection.subject);
    // What was open may be over by now; the list of all kinds then takes its place.
    let open = view.shell.groups.open_problem;
    let problem = open.and_then(|open| all.iter().find(|problem| problem.kind == open.kind));
    let Some(problem) = problem else {
        let heaps = all.iter().map(|problem| of_kind(facts, problem, chosen));
        list(ui, view, ("alerts", &KINDS), None, heaps.collect());
        return;
    };

    let kind = problem.kind;
    let part = open.and_then(|open| open.part);
    let part = problem.parts(facts).find(|(known, _)| Some(*known) == part);
    ui.horizontal(|ui| match part {
        None => grouped::way_back::<OpenProblem>(ui, view, &[("All alerts", None)], kind),
        Some((part, _)) => {
            let whole = Some(OpenProblem { kind, part: None });
            let back = [("All alerts", None), (kind, whole)];
            grouped::way_back(ui, view, &back, part.name(facts));
        }
    });
    let has_parts = problem.parts(facts).next().is_some();
    if part.is_none() && has_parts {
        let is_of_goods = matches!(problem.parts(facts).next(), Some((Part::Good(_), _)));
        let columns = if is_of_goods { &GOODS } else { &BUILDINGS };
        let parts = problem.parts(facts);
        let heaps = parts.map(|(part, alerts)| of_part(facts, kind, part, alerts, chosen));
        list(ui, view, ("alerts_by_part", columns), open, heaps.collect());
    } else {
        let alerts = part.map_or(&problem.alerts[..], |(_, alerts)| alerts);
        let table = Table {
            id: "alerts_in_part",
            list: Some(egui::Id::new((kind, part.map(|(part, _)| part)))),
            columns: &ALERTS,
            marks: Marks::Subjects(|alert| Some(Subject::of(alert.measure))),
        };
        table.show(ui, view, alerts);
    }
}

fn list(
    ui: &mut egui::Ui,
    view: &mut View<'_>,
    (id, columns): (&str, &[Column<Heap>]),
    open: Option<OpenProblem>,
    heaps: Vec<Heap>,
) {
    let table = Table {
        id,
        list: Some(egui::Id::new(open.map(|open| open.kind))),
        columns,
        marks: Marks::These(&|heap| heap.details.is_chosen),
    };
    table.show(ui, view, &heaps);
}

fn of_kind(facts: Facts<'_>, problem: &Problem, chosen: Option<Subject>) -> Heap {
    let kind = problem.kind;
    let worst_part = problem.parts(facts).next().map(|(part, alerts)| {
        let extent = part.extent(facts, alerts);
        let part = Some(part);
        (OpenProblem { kind, part }, extent)
    });
    let opens = (problem.alerts.len() > 1).then_some(OpenProblem { kind, part: None });
    let extent = problem.extent.clone();
    heap(kind, extent, opens, &problem.alerts, worst_part, chosen)
}

fn of_part(
    facts: Facts<'_>,
    kind: &'static str,
    part: Part,
    alerts: &[Alert],
    chosen: Option<Subject>,
) -> Heap {
    let opens = OpenProblem {
        kind,
        part: Some(part),
    };
    let extent = part.extent(facts, alerts);
    heap(part.name(facts), extent, Some(opens), alerts, None, chosen)
}

fn heap(
    title: &str,
    extent: String,
    opens: Option<OpenProblem>,
    alerts: &[Alert],
    worst_part: Option<(OpenProblem, String)>,
    chosen: Option<Subject>,
) -> Heap {
    let is_about = |chosen| {
        let mut subjects = alerts.iter().map(|alert| Subject::of(alert.measure));
        subjects.any(|subject| subject == chosen)
    };
    Heap {
        title: title.to_owned(),
        extent: Extent {
            text: extent,
            amount: alerts.len() as f64,
        },
        opens,
        details: Worst {
            alert: alerts[0].clone(),
            part: worst_part,
            is_chosen: chosen.is_some_and(is_about),
        },
    }
}

fn worst(ui: &mut egui::Ui, view: &mut View<'_>, heap: &Heap) {
    if let Some((open, extent)) = &heap.details.part {
        let name = open.part.map_or("", |part| part.name(view.facts));
        grouped::open_button(ui, view, format!("⏵ {name}: {extent}").into(), *open);
    } else {
        let subject = Subject::of(heap.details.alert.measure);
        view.name(ui, view.facts.subject(subject), subject);
    }
}

fn open_screen(ui: &mut egui::Ui, view: &mut View<'_>, alert: &Alert) {
    let open = ui.button(alert.screen.label());
    if open.on_hover_text(alert.screen.title()).clicked() {
        view.shell.docked = Some(alert.screen);
        view.shell.select(alert.measure);
    }
}
