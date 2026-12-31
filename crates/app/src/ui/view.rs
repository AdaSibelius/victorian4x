//! What every panel draws from and writes to.

use defs::{Command, Measure, WorldCommand};
use egui::{Label, RichText, Sense};

use crate::facts::blanks::Blank;
use crate::facts::numbers::{rounded, short};
use crate::facts::Facts;
use crate::selection::{Selection, Subject};
use crate::shell::ShellState;

pub struct View<'a> {
    pub facts: Facts<'a>,
    pub shell: &'a mut ShellState,
    /// To be sent to the simulation after this frame.
    pub commands: &'a mut Vec<Command>,
}

impl View<'_> {
    pub fn order(&mut self, command: WorldCommand) {
        self.commands.push(Command::World(command));
    }

    /// A number of the snapshot. Every number a ledger shows goes through here, so all of them
    /// open their derivation.
    pub fn number(&mut self, ui: &mut egui::Ui, measure: Measure) {
        self.written(ui, measure, rounded);
    }

    /// The same where there is little room.
    pub fn short_number(&mut self, ui: &mut egui::Ui, measure: Measure) {
        self.written(ui, measure, short);
    }

    fn written(&mut self, ui: &mut egui::Ui, measure: Measure, write: fn(Measure, f64) -> String) {
        let Some(value) = self.facts.value(measure) else {
            ui.weak("–");
            return;
        };
        let text = match (self.facts.blank(measure), measure) {
            (None, _) => RichText::new(write(measure, value)).monospace(),
            (Some(Blank::Untraded), Measure::Price(..)) => RichText::new("untraded"),
            (Some(blank), _) => {
                ui.weak("–").on_hover_text(blank.reason());
                return;
            }
        };
        self.link_to(ui, text, measure);
    }

    /// The name of something, which selects it.
    pub fn name(&mut self, ui: &mut egui::Ui, text: impl Into<String>, subject: Subject) {
        self.link_to(ui, RichText::new(text), subject);
    }

    pub fn link_to(
        &mut self,
        ui: &mut egui::Ui,
        text: RichText,
        to: impl Into<Selection>,
    ) -> egui::Response {
        let to = to.into();
        let visuals = ui.visuals();
        let color = if self.shell.selection == Some(to) {
            visuals.warn_fg_color
        } else {
            // Blue would be hard to read on a selected row, which overrides the color.
            visuals
                .override_text_color
                .unwrap_or(visuals.hyperlink_color)
        };
        // The row it stands in must not swallow the click, and its text must not be selectable.
        let label = Label::new(text.color(color))
            .selectable(false)
            .truncate()
            .sense(Sense::click());
        let response = ui
            .add(label)
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        if response.clicked() {
            self.shell.select(to);
        }
        response
    }
}
