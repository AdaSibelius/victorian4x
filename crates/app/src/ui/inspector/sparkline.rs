//! A number over the last ten years: one point for each quarter, and then one for each week.

use defs::{Date, Downsample, Measure, Quarter};
use egui_plot::{Line, LineStyle, Plot, PlotPoints, VLine};

use crate::facts::numbers::rounded;
use crate::facts::Facts;

pub struct Series {
    /// Week numbers and values, up to today.
    pub points: Vec<[f64; 2]>,
    /// The end of the first week with a value.
    since: Option<Date>,
    /// Where quarters give way to weeks, and the last day of the last quarter.
    pub change: Option<(f64, Date)>,
}

pub fn series(facts: Facts<'_>, measure: Measure) -> Series {
    let history = &facts.snapshot.history;
    let quarters = history.quarters().filter_map(|quarter| {
        // The same scale as for weeks, so the line has no step where they meet.
        let value = quarter.typical_week(measure)?;
        Some((quarter, [place(quarter, measure), value]))
    });
    let quarters: Vec<_> = quarters.collect();
    let weeks = history
        .weeks()
        .filter_map(|week| Some((week.ends, [week.number as f64, week.value(measure)?])));
    let weeks: Vec<_> = weeks.collect();

    let first_quarter = quarters.first().map(|(quarter, _)| quarter.first_ends);
    let first_week = weeks.first().map(|(ends, _)| *ends);
    let change = quarters.last().map(|(quarter, _)| {
        let end = quarter.last as f64 + 0.5;
        (end, quarter.ends)
    });
    let of_quarters = quarters.iter().map(|(_, point)| *point);
    let of_weeks = weeks.iter().map(|(_, point)| *point);
    let mut points: Vec<_> = of_quarters.chain(of_weeks).collect();
    if let Some(value) = facts.value(measure) {
        points.push([today(facts), value]);
    }
    // On the last day of a week, today is also the latest record.
    points.dedup_by(|today, week| (today[0] - week[0]).abs() < 1e-9);
    Series {
        points,
        since: first_quarter.or(first_week),
        change,
    }
}

pub fn show(ui: &mut egui::Ui, facts: Facts<'_>, measure: Measure) {
    let Series {
        points,
        since,
        change,
    } = series(facts, measure);
    let (Some(since), 2..) = (since, points.len()) else {
        ui.weak("Its history starts after the first week.");
        return;
    };
    ui.add_space(4.0);
    let values = points.iter().map(|point| point[1]);
    let (low, high) = values.fold((f64::MAX, f64::MIN), |(low, high), value| {
        (low.min(value), high.max(value))
    });
    let color = ui.visuals().hyperlink_color;
    let weak = ui.visuals().weak_text_color();
    Plot::new("history")
        .height(80.0)
        .show_axes(false)
        .show_grid(false)
        .allow_zoom(false)
        .allow_drag(false)
        .allow_scroll(false)
        .allow_boxed_zoom(false)
        .allow_double_click_reset(false)
        .label_formatter(|_, point| label(facts, measure, &points, point.x))
        .show(ui, |plot| {
            if let Some((end, _)) = change {
                let border = VLine::new("", end).color(weak).allow_hover(false);
                plot.vline(border.style(LineStyle::dotted_loose()));
            }
            let line = Line::new("", PlotPoints::from(points.clone()));
            plot.line(line.color(color).width(1.5_f32));
        });
    let (low, high) = (rounded(measure, low), rounded(measure, high));
    ui.weak(format!("{low} to {high} since {since}"));
    if let Some((_, end)) = change {
        let meaning = match measure.downsample() {
            Downsample::Sum | Downsample::Mean => {
                "is a quarter’s average week; right of it, a single week"
            }
            Downsample::Last => "is the end of a quarter; right of it, of a week",
        };
        ui.weak(format!(
            "Left of the dotted line ({end}), each point {meaning}."
        ));
    }
}

/// What the pointer reads: the point nearest to its week `at`, however far above or below it is.
pub fn label(facts: Facts<'_>, measure: Measure, points: &[[f64; 2]], at: f64) -> String {
    let distance = |point: &[f64; 2]| (point[0] - at).abs();
    let nearest = points
        .iter()
        .min_by(|a, b| distance(a).total_cmp(&distance(b)));
    let Some([x, y]) = nearest.copied() else {
        return String::new();
    };
    let weeks_ago = (today(facts) - x).max(0.0);
    let value = rounded(measure, y);
    let mut quarters = facts.snapshot.history.quarters();
    let quarter = quarters.find(|quarter| {
        let (first, last) = (quarter.first as f64, quarter.last as f64);
        (first - 0.5..last + 0.5).contains(&x)
    });
    let Some((quarter, whole)) = quarter.and_then(|q| Some((q, q.value(measure)?))) else {
        return format!("{value}\n{weeks_ago:.0} weeks ago");
    };
    let ends = quarter.ends;
    match measure.downsample() {
        Downsample::Sum => {
            let whole = rounded(measure, whole);
            format!("{value} in an average week\n{whole} in the quarter to {ends}")
        }
        Downsample::Mean => format!("{value} on average\nin the quarter to {ends}"),
        Downsample::Last => format!("{value}\nat the end of the quarter to {ends}"),
    }
}

/// What a quarter ended with belongs at its end, and everything else in its middle.
fn place(quarter: &Quarter, measure: Measure) -> f64 {
    let (first, last) = (quarter.first as f64, quarter.last as f64);
    match measure.downsample() {
        Downsample::Sum | Downsample::Mean => f64::midpoint(first, last),
        Downsample::Last => last,
    }
}

/// In weeks, on the scale of the recorded ones: week 0 ends when six days have passed.
fn today(facts: Facts<'_>) -> f64 {
    (facts.snapshot.days_elapsed as f64 - 6.0) / 7.0
}
