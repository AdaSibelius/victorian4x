//! The countries of the chosen map, with what they have on the first day.

use defs::Measure;
use egui::{Align, RichText, ScrollArea, Ui};

use crate::facts::numbers::{count, short, short_count};
use crate::maps::Opening;
use crate::start::StartScreen;
use crate::ui::rows::{self, Cell};

const COUNTRY: f32 = 200.0;
const PLACES: f32 = 80.0;
const PEOPLE: f32 = 90.0;
const TREASURY: f32 = 100.0;
const REVENUE: f32 = 130.0;
const DEBT: f32 = 90.0;

enum Line<'a> {
    Title(&'static str),
    Country(usize, &'a Opening),
}

pub fn show(ui: &mut Ui, start: &mut StartScreen) {
    let find = start.find.trim().to_lowercase();
    let map = &mut start.maps[start.map];
    let is_found = |it: &&Opening| {
        [&it.name, &it.capital].map(|name| name.to_lowercase().contains(&find)) != [false; 2]
    };
    let mut lines = Vec::new();
    for (title, is_great_power) in [
        ("Great powers", true),
        ("Other countries, largest first", false),
    ] {
        let group = map.openings.iter().filter(is_found);
        let group = group.filter(|it| it.is_great_power == is_great_power);
        let group: Vec<_> = group.enumerate().collect();
        if !group.is_empty() {
            lines.push(Line::Title(title));
            lines.extend(
                group
                    .into_iter()
                    .map(|(index, it)| Line::Country(index, it)),
            );
        }
    }
    let capital = rows::width(ui) - COUNTRY - PLACES - PEOPLE - TREASURY - REVENUE - DEBT;
    ui.spacing_mut().item_spacing.y = 0.0;
    let end = |title: &str, width| Cell {
        align: Align::Max,
        ..Cell::name(title, width)
    };
    rows::titles(
        ui,
        [
            Cell::name("Country", COUNTRY),
            Cell::name("Capital", capital),
            end("Places", PLACES),
            end("People", PEOPLE),
            end("Treasury", TREASURY),
            end("Revenue, week", REVENUE),
            end("Debt", DEBT),
        ],
    );
    if lines.is_empty() {
        ui.add_space(6.0);
        ui.weak("No country or capital has that name.");
    }
    let mut chosen = map.country;
    ScrollArea::vertical()
        // Each map keeps its place.
        .id_salt(map.map.name())
        .auto_shrink(false)
        .show_rows(ui, rows::HEIGHT, lines.len(), |ui, visible| {
            for line in &lines[visible] {
                match line {
                    Line::Title(title) => {
                        let title = RichText::new(*title).weak();
                        let size = egui::vec2(ui.available_width(), rows::HEIGHT);
                        let layout = egui::Layout::left_to_right(Align::Center);
                        ui.allocate_ui_with_layout(size, layout, |ui| {
                            ui.set_min_size(size);
                            ui.add_space(8.0);
                            ui.label(title);
                        });
                    }
                    Line::Country(index, it) => {
                        let is_chosen = chosen == Some(it.country);
                        if rows::row(ui, *index, is_chosen, cells(it, capital)).clicked() {
                            chosen = Some(it.country);
                        }
                    }
                }
            }
        });
    map.country = chosen;
}

fn cells(it: &Opening, capital: f32) -> [Cell; 7] {
    let pounds = |amount: f64| short(Measure::Treasury(it.country), amount);
    let or_none = |amount: Option<f64>| amount.map_or_else(|| "–".to_owned(), pounds);
    [
        Cell::name(&it.name, COUNTRY),
        Cell::name(&it.capital, capital),
        Cell::number(count(it.places as f64), PLACES),
        Cell::number(short_count(it.people as f64), PEOPLE),
        Cell::number(pounds(it.treasury), TREASURY),
        Cell::number(or_none(it.weekly_revenue), REVENUE),
        Cell::number(or_none((it.debt > 0.0).then_some(it.debt)), DEBT),
    ]
}
