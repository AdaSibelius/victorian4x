//! Aurora-style component picker, live stats from `sim::explain_design`, and typed flaw checks.

use defs::{Arm, ComponentId, ComponentKind, DesignStat, Parts, WorldCommand};
use egui::{Button, ProgressBar, RichText};
use sim::explain_design;

use crate::facts::numbers::stat_rounded;
use crate::selection::Subject;
use crate::ui::view::View;

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    ui.horizontal(|ui| {
        ui.strong("Component Designer");
        ui.separator();
        let mut arm = view.shell.designer.arm;
        ui.selectable_value(&mut arm, Arm::Ships, "Ship Class");
        ui.selectable_value(&mut arm, Arm::Armies, "Army Pattern");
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
            slot_group(ui, view, "Engine & Propulsion", |k| {
                matches!(k, ComponentKind::Engine { .. })
            });
            slot_group(ui, view, "Armor", |k| {
                matches!(k, ComponentKind::Armor { .. })
            });
            slot_group(ui, view, "Naval Guns", |k| {
                matches!(k, ComponentKind::Gun { .. })
            });
            slot_group(ui, view, "Coal Bunkers", |k| {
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
    let unlocked = missing.is_none();
    let count = view.shell.designer.count_of(id);
    let is_hull = matches!(def.kind, ComponentKind::Hull { .. });

    ui.horizontal(|ui| {
        if is_hull {
            let label = if count > 0 { "●" } else { "○" };
            let mut btn = ui.add_enabled(unlocked, Button::selectable(count > 0, label));
            if let Some(tech) = missing {
                btn = btn
                    .on_disabled_hover_text(format!("Needs {}", view.facts.defs.techs[tech].name));
            }
            if btn.clicked() {
                let next = if count > 0 { 0 } else { 1 };
                view.shell.designer.set_count(view.facts.defs, id, next);
            }
        } else {
            let can_dec = count > 0;
            let can_inc = unlocked && (count > 0 || distinct < Parts::MOST);
            if ui.add_enabled(can_dec, Button::new("−").small()).clicked() {
                view.shell
                    .designer
                    .set_count(view.facts.defs, id, count.saturating_sub(1));
            }
            ui.monospace(format!("{count:>2}"));
            let mut inc = ui.add_enabled(can_inc, Button::new("+").small());
            if let Some(tech) = missing {
                inc = inc
                    .on_disabled_hover_text(format!("Needs {}", view.facts.defs.techs[tech].name));
            }
            if inc.clicked() {
                view.shell
                    .designer
                    .set_count(view.facts.defs, id, count.saturating_add(1));
            }
        }

        let name = if unlocked {
            RichText::new(&def.name)
        } else {
            RichText::new(&def.name).weak()
        };
        ui.label(name);
        ui.weak(component_summary(def.kind));
        if let Some(tech) = missing {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                format!("(Needs {})", view.facts.defs.techs[tech].name),
            );
        }
    });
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
    ui.strong("Live Specifications (click any number to inspect)");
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
            .add_enabled(can_save, Button::new("Save Design"))
            .clicked()
        {
            if let Some(country) = view.facts.player() {
                view.order(WorldCommand::SaveDesign { country, parts });
            }
        }
        let pending = view.facts.pending_saves();
        if pending > 0 {
            ui.weak(format!("Pending save(s) for tomorrow: {pending}"));
        }
    });
}
