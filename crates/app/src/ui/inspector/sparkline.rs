//! A number over the last ten years.

use defs::Measure;
use egui_plot::{Line, Plot, PlotPoints};

use crate::facts::numbers::rounded;
use crate::facts::Facts;

/// Every recorded week with its number, then today.
pub fn points(facts: Facts<'_>, measure: Measure) -> Vec<[f64; 2]> {
    let weeks = facts.snapshot.history.weeks();
    let past = weeks.filter_map(|week| Some([week.number as f64, week.value(measure)?]));
    let mut points: Vec<_> = past.collect();
    if let Some(value) = facts.value(measure) {
        points.push([today(facts), value]);
    }
    // On the last day of a week, today is also the latest record.
    points.dedup_by(|today, week| (today[0] - week[0]).abs() < 1e-9);
    points
}

pub fn show(ui: &mut egui::Ui, facts: Facts<'_>, measure: Measure) {
    let points = points(facts, measure);
    let first = facts.snapshot.history.weeks().next();
    let (Some(first), 2..) = (first, points.len()) else {
        ui.weak("Its history starts after the first week.");
        return;
    };
    ui.add_space(4.0);
    let values = points.iter().map(|point| point[1]);
    let (low, high) = values.fold((f64::MAX, f64::MIN), |(low, high), value| {
        (low.min(value), high.max(value))
    });
    let today = today(facts);
    let color = ui.visuals().hyperlink_color;
    Plot::new("history")
        .height(80.0)
        .show_axes(false)
        .show_grid(false)
        .allow_zoom(false)
        .allow_drag(false)
        .allow_scroll(false)
        .allow_boxed_zoom(false)
        .allow_double_click_reset(false)
        .label_formatter(move |_, point| {
            let weeks_ago = (today - point.x).max(0.0);
            format!("{}\n{weeks_ago:.0} weeks ago", rounded(measure, point.y))
        })
        .show(ui, |plot| {
            let line = Line::new("", PlotPoints::from(points));
            plot.line(line.color(color).width(1.5_f32));
        });
    let (low, high) = (rounded(measure, low), rounded(measure, high));
    ui.weak(format!("{low} to {high} since {}", first.ends));
}

/// In weeks, on the scale of the recorded ones: week 0 ends when six days have passed.
fn today(facts: Facts<'_>) -> f64 {
    (facts.snapshot.days_elapsed as f64 - 6.0) / 7.0
}
