//! Aurora-style component picker, live stats from `sim::explain_design`, and typed flaw checks.

use defs::{Arm, ComponentId, ComponentKind, DesignStat, Parts, WorldCommand};
use egui::{Align, Button, Label, Layout, ProgressBar, RichText};
use sim::explain_design;

use crate::facts::numbers::stat_rounded;
use crate::selection::Subject;
use crate::ui::view::View;

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    ui.horizontal(|ui| {
        ui.strong("Component designer");
        ui.separator();
        let mut arm = view.shell.designer.arm;
        ui.selectable_value(&mut arm, Arm::Ships, "Ship class");
        ui.selectable_value(&mut arm, Arm::Armies, "Army pattern");
        view.shell.designer.set_arm(arm);
        if ui.small_button("Clear").clicked() {
            view.shell.designer.clear();
        }
    });
    ui.add_space(4.0);

    let arm = view.shell.designer.arm;
    match arm {
        Arm::Ships => {
            slot_group(ui, view, "Hull (select one)", |k| {
                matches!(k, ComponentKind::Hull { .. })
            });
            slot_group(ui, view, "Engine and propulsion", |k| {
                matches!(k, ComponentKind::Engine { .. })
            });
            slot_group(ui, view, "Armor", |k| {
                matches!(k, ComponentKind::Armor { .. })
            });
            slot_group(ui, view, "Naval guns", |k| {
                matches!(k, ComponentKind::Gun { .. })
            });
            slot_group(ui, view, "Coal bunkers", |k| {
                matches!(k, ComponentKind::Bunker { .. })
            });
        }
        Arm::Armies => {
            slot_group(ui, view, "Infantry", |k| {
                matches!(k, ComponentKind::Infantry { .. })
            });
            slot_group(ui, view, "Artillery", |k| {
                matches!(k, ComponentKind::Artillery { .. })
            });
        }
    }

    ui.separator();
    let parts = view.shell.designer.to_parts();
    live_stats(ui, view, arm, parts);
    ui.add_space(4.0);
    save_bar(ui, view, parts);
}

fn slot_group(
    ui: &mut egui::Ui,
    view: &mut View<'_>,
    title: &str,
    matches_kind: impl Fn(ComponentKind) -> bool,
) {
    let ids: Vec<ComponentId> = view
        .facts
        .defs
        .components
        .ids()
        .filter(|id| matches_kind(view.facts.defs.components[*id].kind))
        .collect();
    if ids.is_empty() {
        return;
    }
    ui.label(RichText::new(title).strong().small());
    let distinct = view.shell.designer.parts.len();
    for id in ids {
        component_row(ui, view, id, distinct);
    }
    ui.add_space(4.0);
}

fn component_row(ui: &mut egui::Ui, view: &mut View<'_>, id: ComponentId, distinct: usize) {
    let def = &view.facts.defs.components[id];
    let missing = view.facts.missing_component_tech(id);
    let missing = missing.map(|tech| format!("needs {}", view.facts.defs.techs[tech].name));
    let count = view.shell.designer.count_of(id);

    ui.horizontal(|ui| {
        let unlocked = missing.is_none();
        let chosen = if matches!(def.kind, ComponentKind::Hull { .. }) {
            hull_choice(ui, count, unlocked)
        } else {
            let has_room = count > 0 || distinct < Parts::MOST;
            part_count(ui, count, unlocked && has_room)
        };
        if let Some(count) = chosen {
            let designer = &mut view.shell.designer;
            designer.set_count(view.facts.defs, id, count);
        }

        let stats = component_summary(def.kind);
        ui.add_enabled(unlocked, Label::new(&def.name));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (text, hover) = match missing {
                Some(needs) => (needs, stats),
                None => (stats, String::new()),
            };
            let note = ui.add(Label::new(RichText::new(text).weak()).truncate());
            if !hover.is_empty() {
                note.on_hover_text(hover);
            }
        });
    });
}

/// How many of a hull are wanted after a click: one or none.
fn hull_choice(ui: &mut egui::Ui, count: u16, unlocked: bool) -> Option<u16> {
    let is_chosen = count > 0;
    let mark = if is_chosen { "●" } else { "○" };
    let button = ui.add_enabled(unlocked, Button::selectable(is_chosen, mark));
    button.clicked().then_some(u16::from(!is_chosen))
}

/// The same for any other part, with a button for less and one for more.
fn part_count(ui: &mut egui::Ui, count: u16, can_grow: bool) -> Option<u16> {
    let less = ui.add_enabled(count > 0, Button::new("−").small());
    ui.monospace(format!("{count:>2}"));
    let more = ui.add_enabled(can_grow, Button::new("+").small());
    if less.clicked() {
        Some(count.saturating_sub(1))
    } else if more.clicked() {
        Some(count.saturating_add(1))
    } else {
        None
    }
}

fn component_summary(kind: ComponentKind) -> String {
    match kind {
        ComponentKind::Hull { capacity } => format!("{capacity:.0}t cap"),
        ComponentKind::Engine {
            tons,
            horsepower,
            coal_tons_per_day,
        } => format!("{tons:.0}t · {horsepower:.0} hp · {coal_tons_per_day:.0} t/d"),
        ComponentKind::Armor { tons, rating } => format!("{tons:.0}t · {rating:.1} arm"),
        ComponentKind::Gun { tons, firepower } => format!("{tons:.1}t · {firepower:.1} fp"),
        ComponentKind::Bunker { tons, coal_tons } => format!("{tons:.0}t · {coal_tons:.0}t coal"),
        ComponentKind::Infantry {
            soldiers,
            firepower,
        }
        | ComponentKind::Artillery {
            soldiers,
            firepower,
        } => format!("{soldiers} men · {firepower:.1} fp"),
    }
}

fn live_stats(ui: &mut egui::Ui, view: &mut View<'_>, arm: Arm, parts: Parts) {
    let defs = view.facts.defs;
    ui.strong("Live specifications (click any number to inspect)");
    if arm == Arm::Ships {
        let load = explain_design(defs, &parts, DesignStat::Load, None);
        if let Some(cap) = view.shell.designer.hull_capacity(defs) {
            let ratio = (load / cap.max(1.0)) as f32;
            let bar = ProgressBar::new(ratio.clamp(0.0, 1.0))
                .text(format!("Hull load: {load:.1} / {cap:.0} t"));
            let bar = if load > cap {
                bar.fill(ui.visuals().error_fg_color)
            } else {
                bar
            };
            ui.add(bar);
        }
        let stats = [
            ("Disp (t)", DesignStat::Displacement),
            ("Speed (kn)", DesignStat::Speed),
            ("Coal (t/d)", DesignStat::CoalBurn),
            ("Bunkers (t)", DesignStat::Bunkers),
            ("Range (km)", DesignStat::Range),
            ("Armor", DesignStat::Armor),
            ("Firepower", DesignStat::Firepower),
        ];
        stat_chips(ui, view, parts, &stats);
    } else {
        let stats = [
            ("Soldiers", DesignStat::Soldiers),
            ("Firepower", DesignStat::Firepower),
        ];
        stat_chips(ui, view, parts, &stats);
    }

    let costs: Vec<_> = defs
        .goods
        .ids()
        .filter_map(|good| {
            let stat = DesignStat::Cost(good);
            let amt = explain_design(defs, &parts, stat, None);
            (amt > 0.0).then_some((good, stat, amt))
        })
        .collect();
    if !costs.is_empty() {
        ui.horizontal_wrapped(|ui| {
            ui.weak("Build cost:");
            for (good, stat, amt) in costs {
                let text = format!("{}: {}", view.facts.good(good), stat_rounded(stat, amt));
                view.link_to(
                    ui,
                    RichText::new(text).monospace(),
                    Subject::DraftStat(parts, stat),
                );
                ui.add_space(4.0);
            }
        });
    }
}

fn stat_chips(ui: &mut egui::Ui, view: &mut View<'_>, parts: Parts, stats: &[(&str, DesignStat)]) {
    ui.horizontal_wrapped(|ui| {
        for &(label, stat) in stats {
            let val = explain_design(view.facts.defs, &parts, stat, None);
            ui.weak(label);
            view.link_to(
                ui,
                RichText::new(stat_rounded(stat, val)).monospace(),
                Subject::DraftStat(parts, stat),
            );
            ui.add_space(6.0);
        }
    });
}

fn save_bar(ui: &mut egui::Ui, view: &mut View<'_>, parts: Parts) {
    let validation = view.shell.designer.validate(view.facts);
    let can_save = validation.is_ok() && view.facts.player().is_some();
    if let Err(issue) = validation {
        ui.colored_label(ui.visuals().warn_fg_color, issue.describe(view.facts));
    }
    ui.horizontal(|ui| {
        if ui
            .add_enabled(can_save, Button::new("Save design"))
            .clicked()
        {
            if let Some(country) = view.facts.player() {
                view.order(WorldCommand::SaveDesign { country, parts });
            }
        }
        match view.facts.pending_saves() {
            0 => {}
            1 => drop(ui.weak("Ordered")),
            several => drop(ui.weak(format!("Ordered {several}"))),
        }
    });
}
