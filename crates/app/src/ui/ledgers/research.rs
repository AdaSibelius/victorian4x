//! F11: the techs of three branches, how research is shared among them, and the event log.

use defs::{CountryId, Measure, TechBranch, TechId, WorldCommand};
use egui::{Button, ProgressBar, RichText};

use crate::facts::names::branch_name;
use crate::facts::Facts;
use crate::selection::Subject;
use crate::ui::event_log;
use crate::ui::view::View;

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    let Some(country) = view.facts.player() else {
        crate::ui::nobody_governs(ui);
        return;
    };
    super::numbers(
        ui,
        view,
        &[
            ("Total points/wk", Measure::ResearchPoints(country)),
            (
                "Industry/wk",
                Measure::BranchPoints(country, TechBranch::Industry),
            ),
            (
                "Society/wk",
                Measure::BranchPoints(country, TechBranch::Society),
            ),
            (
                "Military/wk",
                Measure::BranchPoints(country, TechBranch::Military),
            ),
        ],
    );
    share_controls(ui, view, country);
    ui.separator();

    super::lower_half(ui, "research_event_log", |ui| {
        event_log::show_embedded(ui, view);
    });

    egui::ScrollArea::vertical()
        .id_salt("research_tree_scroll")
        .auto_shrink(false)
        .show(ui, |ui| {
            ui.columns(3, |cols| {
                for (col, branch) in cols.iter_mut().zip(TechBranch::ALL) {
                    branch_column(col, view, country, branch);
                }
            });
        });
}

fn share_controls(ui: &mut egui::Ui, view: &mut View<'_>, country: CountryId) {
    let current = view.facts.snapshot.research[country].shares;
    let to_pm = |v: f64| (v * 1000.0).round() as u16;
    let (ind, soc, mil) = view
        .facts
        .ordered(|cmd| match cmd {
            WorldCommand::SetResearchShares {
                country: c,
                industry,
                society,
                military,
            } if *c == country => Some((*industry, *society, *military)),
            _ => None,
        })
        .unwrap_or((
            to_pm(current.industry),
            to_pm(current.society),
            to_pm(current.military),
        ));

    let presets: [(&str, [u16; 3]); 4] = [
        ("Balanced", [334, 333, 333]),
        ("Industry focus", [600, 200, 200]),
        ("Society focus", [200, 600, 200]),
        ("Military focus", [200, 200, 600]),
    ];
    ui.horizontal_wrapped(|ui| {
        ui.weak(format!(
            "Shares: {:.0}% Ind / {:.0}% Soc / {:.0}% Mil",
            f64::from(ind) / 10.0,
            f64::from(soc) / 10.0,
            f64::from(mil) / 10.0
        ));
        for (label, [i, s, m]) in presets {
            let active = (ind, soc, mil) == (i, s, m);
            if ui.selectable_label(active, label).clicked() && !active {
                view.order(WorldCommand::SetResearchShares {
                    country,
                    industry: i,
                    society: s,
                    military: m,
                });
            }
        }
    });
}

fn branch_column(ui: &mut egui::Ui, view: &mut View<'_>, country: CountryId, branch: TechBranch) {
    let idx = branch as usize;
    let research = view.facts.snapshot.research[country];
    let pending = view.facts.ordered(|cmd| match cmd {
        WorldCommand::SetResearch { country: c, tech }
            if *c == country && view.facts.defs.techs[*tech].branch == branch =>
        {
            Some(*tech)
        }
        _ => None,
    });
    let active_tech = pending.or(research.active[idx]);
    let spare = research.spare[idx];
    let weekly = view
        .facts
        .value(Measure::BranchPoints(country, branch))
        .unwrap_or(0.0);

    ui.group(|ui| {
        ui.horizontal(|ui| {
            ui.strong(branch_name(branch));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                view.number(ui, Measure::BranchPoints(country, branch));
            });
        });
        if spare > 0.05 {
            ui.weak(format!("Spare points: {spare:.1}"));
        }
        ui.separator();

        let techs: Vec<TechId> = view
            .facts
            .defs
            .techs
            .ids()
            .filter(|id| view.facts.defs.techs[*id].branch == branch)
            .collect();
        for tech in techs {
            tech_card(
                ui,
                view,
                country,
                tech,
                active_tech == Some(tech),
                spare,
                weekly,
            );
            ui.add_space(4.0);
        }
    });
}

fn tech_card(
    ui: &mut egui::Ui,
    view: &mut View<'_>,
    country: CountryId,
    tech: TechId,
    is_active: bool,
    spare: f64,
    weekly: f64,
) {
    let def = &view.facts.defs.techs[tech];
    let known = &view.facts.snapshot.techs[country];
    let is_known = known.contains(&tech);
    let missing = def.requires.iter().filter(|req| !known.contains(req));
    let missing: Vec<_> = missing
        .map(|req| view.facts.defs.techs[*req].name.as_str())
        .collect();
    let researched = view.facts.snapshot.research[country].active[def.branch as usize];
    let is_ordered = is_active && researched != Some(tech);
    let progress = view
        .facts
        .value(Measure::TechProgress(country, tech))
        .unwrap_or(0.0);

    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            let name = def.name.clone();
            view.name(ui, name, Subject::Tech(tech));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if is_known {
                    ui.label(RichText::new("Known").color(ui.visuals().weak_text_color()));
                } else if is_active {
                    ui.strong(if is_ordered { "Ordered" } else { "Active" });
                } else {
                    let btn = Button::new("Research");
                    let mut resp = ui.add_enabled(missing.is_empty(), btn);
                    if !missing.is_empty() {
                        let needs = format!("Needs {}", missing.join(", "));
                        resp = resp.on_disabled_hover_text(needs);
                    }
                    if resp.clicked() {
                        view.order(WorldCommand::SetResearch { country, tech });
                    }
                }
            });
        });

        ui.horizontal(|ui| {
            ui.add(ProgressBar::new(progress as f32).desired_width(90.0));
            view.number(ui, Measure::TechProgress(country, tech));
            if !is_known && weekly > 0.001 {
                let left =
                    (def.cost * (1.0 - progress) - if is_active { spare } else { 0.0 }).max(0.0);
                let eta = (left / weekly).ceil() as u64;
                ui.weak(format!("~{eta}w"))
                    .on_hover_text(format!("Cost {:.0} pts · ETA ~{eta} weeks", def.cost));
            } else {
                ui.weak(format!("{:.0} pts", def.cost));
            }
        });

        if !def.requires.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.weak("Needs");
                for req in &def.requires {
                    let rname = view.facts.defs.techs[*req].name.clone();
                    view.name(ui, rname, Subject::Tech(*req));
                }
            });
        }
        let unlocks = unlock_summary(view.facts, tech);
        if !unlocks.is_empty() {
            ui.weak(format!("Unlocks: {unlocks}"));
        }
    });
}

fn unlock_summary(facts: Facts<'_>, tech: TechId) -> String {
    let mut items = Vec::new();
    for m in facts
        .defs
        .methods
        .iter()
        .filter(|m| m.unlocked_by == Some(tech))
    {
        items.push(m.name.clone());
    }
    for c in facts
        .defs
        .components
        .iter()
        .filter(|c| c.unlocked_by == Some(tech))
    {
        items.push(c.name.clone());
    }
    for l in facts
        .defs
        .governance
        .laws
        .iter()
        .filter(|l| l.unlocked_by == Some(tech))
    {
        items.push(format!("Law: {}", l.name));
    }
    for lm in facts
        .defs
        .link_modes
        .iter()
        .filter(|lm| lm.unlocked_by == Some(tech))
    {
        items.push(lm.name.clone());
    }
    items.join(", ")
}
