//! The alerts on F1: one row for each kind of problem, which opens to its goods or places.

use egui::RichText;

use super::table::{self, Cell, Column};
use crate::alerts::{problems, Alert, Part, Problem};
use crate::facts::Facts;
use crate::selection::Subject;
use crate::shell::OpenProblem;
use crate::ui::view::View;

/// All alerts of one kind, or of one part of it.
struct Heap {
    title: String,
    extent: String,
    worst: Alert,
    /// The part that the worst stands for, and how far it goes.
    worst_part: Option<(OpenProblem, String)>,
    /// What a click on the title lists. `None` when the worst is all there is.
    opens: Option<OpenProblem>,
}

const HEAPS: [Column<Heap>; 5] = [
    Column::new("Alert", 145.0, Cell::Control(title)),
    Column::new("How far", 225.0, Cell::Text(|_, heap| heap.extent.clone())),
    Column::new("Worst", 250.0, Cell::Control(worst)),
    Column::new(
        "Value",
        60.0,
        Cell::Number(|_, heap| heap.worst_part.is_none().then_some(heap.worst.measure)),
    ),
    Column::new(
        "",
        90.0,
        Cell::Control(|ui, view, heap| open_screen(ui, view, &heap.worst)),
    ),
];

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
    // What was open may be over by now; the list of all kinds then takes its place.
    let open = view.shell.open_problem;
    let problem = open.and_then(|open| all.iter().find(|problem| problem.kind == open.kind));
    let Some(problem) = problem else {
        let heaps = all.iter().map(|problem| of_kind(facts, problem)).collect();
        table::show(ui, view, "alerts", &HEAPS, |_| None, heaps);
        return;
    };

    let part = open.and_then(|open| open.part);
    let part = problem.parts(facts).find(|(known, _)| Some(*known) == part);
    way_back(ui, view, problem.kind, part.map(|(part, _)| part));
    let has_parts = problem.parts(facts).next().is_some();
    if part.is_none() && has_parts {
        let parts = problem.parts(facts);
        let heaps = parts.map(|(part, alerts)| of_part(facts, problem.kind, part, alerts));
        table::show(
            ui,
            view,
            "alerts_by_part",
            &HEAPS,
            |_| None,
            heaps.collect(),
        );
    } else {
        let alerts = part.map_or(&problem.alerts[..], |(_, alerts)| alerts);
        let subject = |alert: &Alert| Some(Subject::of(alert.measure));
        table::show(
            ui,
            view,
            "alerts_in_part",
            &ALERTS,
            subject,
            alerts.to_vec(),
        );
    }
}

fn of_kind(facts: Facts<'_>, problem: &Problem) -> Heap {
    let kind = problem.kind;
    let worst_part = problem.parts(facts).next().map(|(part, alerts)| {
        let extent = part.extent(facts, alerts);
        let part = Some(part);
        (OpenProblem { kind, part }, extent)
    });
    Heap {
        title: kind.to_owned(),
        extent: problem.extent.clone(),
        worst: problem.alerts[0].clone(),
        worst_part,
        opens: (problem.alerts.len() > 1).then_some(OpenProblem { kind, part: None }),
    }
}

fn of_part(facts: Facts<'_>, kind: &'static str, part: Part, alerts: &[Alert]) -> Heap {
    Heap {
        title: part.name(facts).to_owned(),
        extent: part.extent(facts, alerts),
        worst: alerts[0].clone(),
        worst_part: None,
        opens: Some(OpenProblem {
            kind,
            part: Some(part),
        }),
    }
}

fn title(ui: &mut egui::Ui, view: &mut View<'_>, heap: &Heap) {
    match heap.opens {
        Some(opens) => open_button(ui, view, format!("⏵ {}", heap.title).into(), opens),
        None => {
            ui.label(&heap.title);
        }
    }
}

fn worst(ui: &mut egui::Ui, view: &mut View<'_>, heap: &Heap) {
    if let Some((open, extent)) = &heap.worst_part {
        let name = open.part.map_or("", |part| part.name(view.facts));
        let link = ui.visuals().hyperlink_color;
        let text = RichText::new(format!("{name}: {extent}")).color(link);
        open_button(ui, view, text, *open);
    } else {
        let subject = Subject::of(heap.worst.measure);
        view.name(ui, view.facts.subject(subject), subject);
    }
}

fn open_button(ui: &mut egui::Ui, view: &mut View<'_>, text: RichText, opens: OpenProblem) {
    let button = ui.add(egui::Button::new(text).frame(false).truncate());
    if button.on_hover_text("List them one by one").clicked() {
        view.shell.open_problem = Some(opens);
    }
}

/// All alerts › Shortage › Coal.
fn way_back(ui: &mut egui::Ui, view: &mut View<'_>, kind: &'static str, part: Option<Part>) {
    ui.horizontal(|ui| {
        if ui.button("⏴ All alerts").clicked() {
            view.shell.open_problem = None;
        }
        let Some(part) = part else {
            ui.strong(kind);
            return;
        };
        if ui.button(format!("⏴ {kind}")).clicked() {
            view.shell.open_problem = Some(OpenProblem { kind, part: None });
        }
        ui.strong(part.name(view.facts));
    });
}

fn open_screen(ui: &mut egui::Ui, view: &mut View<'_>, alert: &Alert) {
    let open = ui.button(alert.screen.label());
    if open.on_hover_text(alert.screen.title()).clicked() {
        view.shell.docked = Some(alert.screen);
        view.shell.select(alert.measure);
    }
}
