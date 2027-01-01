//! The start screen: go on with a saved campaign on the left, or begin a new one on the right.

mod countries;
mod saved;

use defs::CountryId;
use egui::{CentralPanel, Frame, Key, Modifiers, RichText, SidePanel, TextEdit, TopBottomPanel};

use super::{field, files, use_roomy_style};
use crate::files::{Dialog, FileDesk, LoadDialog, Request};
use crate::start::StartScreen;

const MARGIN: egui::Margin = egui::Margin::symmetric(28, 20);

pub fn show(ctx: &egui::Context, start: &mut StartScreen, desk: &mut FileDesk) {
    puffin::profile_function!();
    let is_load_key = |input: &mut egui::InputState| input.consume_key(Modifiers::COMMAND, Key::O);
    if !desk.covers_screens() && ctx.input_mut(is_load_key) {
        open_saves(desk);
    }
    let style = ctx.style();
    let dark = Frame::side_top_panel(&style).fill(style.visuals.extreme_bg_color);
    let width = (ctx.content_rect().width() * 0.28).clamp(340.0, 400.0);
    SidePanel::left("saved_campaigns")
        .exact_width(width)
        .resizable(false)
        .frame(dark.inner_margin(MARGIN))
        .show(ctx, |ui| {
            use_roomy_style(ui);
            if saved::show(ui, desk) {
                open_saves(desk);
            }
        });
    TopBottomPanel::bottom("start")
        .frame(Frame::side_top_panel(&style).inner_margin(MARGIN))
        .show(ctx, |ui| {
            use_roomy_style(ui);
            begin(ui, start, desk);
        });
    CentralPanel::default()
        .frame(Frame::central_panel(&style).inner_margin(MARGIN))
        .show(ctx, |ui| {
            use_roomy_style(ui);
            ui.label(RichText::new("New campaign").size(22.0).strong());
            ui.add_space(8.0);
            maps(ui, start);
            ui.add_space(6.0);
            countries::show(ui, start);
        });
    let map = ctx.available_rect();
    // No campaign runs that could pause.
    files::notices(ctx, desk, map, &mut Vec::new());
    files::dialogs(ctx, desk, None);
}

fn open_saves(desk: &mut FileDesk) {
    desk.show(Dialog::Load(LoadDialog::default()));
}

fn maps(ui: &mut egui::Ui, start: &mut StartScreen) {
    ui.horizontal(|ui| {
        label(ui, "Map");
        for (index, choice) in start.maps.iter().enumerate() {
            let is_chosen = start.map == index;
            if ui.selectable_label(is_chosen, choice.map.name()).clicked() {
                start.map = index;
            }
        }
        let scenario = &start.chosen().defs.scenario;
        let count = |total: usize| crate::facts::numbers::count(total as f64);
        ui.weak(format!(
            "{} countries, {} places",
            count(scenario.countries.len()),
            count(scenario.nodes.len())
        ));
        let rest = egui::Layout::right_to_left(egui::Align::Center);
        ui.with_layout(rest, |ui| {
            let edit = TextEdit::singleline(&mut start.find).hint_text("Country or capital");
            let edit = field(ui, edit.desired_width(190.0));
            edit.labelled_by(ui.weak("Find").id);
        });
    });
}

fn begin(ui: &mut egui::Ui, start: &mut StartScreen, desk: &mut FileDesk) {
    ui.horizontal(|ui| {
        let label = label(ui, "Seed");
        let edit = TextEdit::singleline(&mut start.seed).font(egui::TextStyle::Monospace);
        field(ui, edit.desired_width(150.0)).labelled_by(label.id);
        if ui.button("Random").clicked() {
            start.choose_another_seed();
        }
        if start.setup(None).is_some() {
            ui.weak("Decides every chance event. The same seed and orders give the same campaign.");
        } else {
            let amber = ui.visuals().warn_fg_color;
            ui.colored_label(amber, "The seed has to be a whole number, 0 or more.");
        }
    });
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        let choice = start.chosen();
        let country = choice.country;
        let name = country.map(|id| choice.defs.scenario.countries[id].name.as_str());
        let text = match name {
            Some(name) => format!("Start as {name}"),
            None => "Choose a country".to_owned(),
        };
        use_large_buttons(ui);
        let button = main_button(ui, &text);
        if let Some(country) = country {
            begin_as(ui, button, start, Some(country), desk);
        } else {
            ui.add_enabled(false, button);
        }
        let text = RichText::new("Watch with nobody playing").size(16.0);
        begin_as(ui, egui::Button::new(text), start, None, desk);
    });
}

/// What stands behind them starts at the same place in both rows.
fn label(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let row = ui.horizontal(|ui| {
        ui.set_min_width(50.0);
        ui.weak(text)
    });
    row.inner
}

fn use_large_buttons(ui: &mut egui::Ui) {
    ui.spacing_mut().button_padding = egui::vec2(18.0, 7.0);
}

fn main_button(ui: &egui::Ui, text: &str) -> egui::Button<'static> {
    let text = RichText::new(text).size(16.0).color(egui::Color32::WHITE);
    egui::Button::new(text).fill(ui.visuals().selection.bg_fill)
}

/// A button that starts the campaign, unless the seed is no number.
fn begin_as(
    ui: &mut egui::Ui,
    button: egui::Button<'_>,
    start: &StartScreen,
    player: Option<CountryId>,
    desk: &mut FileDesk,
) {
    let setup = start.setup(player);
    let clicked = ui.add_enabled(setup.is_some(), button).clicked();
    if let (true, Some(setup)) = (clicked, setup) {
        desk.request(Request::Start(setup));
    }
}
