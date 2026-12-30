//! F7 — Politics & Laws: interest groups, clickable approval breakdowns, and national laws.

use defs::{CountryId, IgId, LawDef, LawEffect, LawId, LawKind, Measure, Rate, WorldCommand};
use egui::{Button, RichText};

use super::table::{self, Cell, Column};
use crate::facts::Facts;
use crate::selection::Subject;
use crate::ui::view::View;

#[derive(Clone, Copy)]
struct GroupRow {
    country: CountryId,
    group: IgId,
}

const GROUP_COLUMNS: [Column<GroupRow>; 5] = [
    Column::new(
        "Interest Group",
        160.0,
        Cell::Name(|facts, row| {
            let name = facts.defs.interest_groups[row.group].name.clone();
            Some((name, Subject::InterestGroup(row.group)))
        }),
    ),
    Column::new(
        "Clout",
        80.0,
        Cell::Number(|_, row| Some(Measure::Clout(row.country, row.group))),
    ),
    Column::new(
        "Approval",
        88.0,
        Cell::Number(|_, row| Some(Measure::Approval(row.country, row.group))),
    ),
    Column::new(
        "Real Wage",
        88.0,
        Cell::Number(|_, row| Some(Measure::GroupRealWage(row.country, row.group))),
    ),
    Column::new(
        "Living Std",
        88.0,
        Cell::Number(|_, row| Some(Measure::GroupLiving(row.country, row.group))),
    ),
];

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    let Some(country) = view.facts.player() else {
        crate::ui::empty_state(ui, "No country to govern.");
        return;
    };
    super::numbers(
        ui,
        view,
        &[
            ("Unrest", Measure::Unrest(country)),
            ("Bureaucracy", Measure::Bureaucracy(country)),
            ("Income Tax", Measure::Rate(country, Rate::IncomeTax)),
        ],
    );
    ui.separator();

    super::lower_half(ui, "politics_laws", |ui| {
        laws_panel(ui, view, country);
    });

    ui.strong("Interest Groups");
    ui.weak("Click any number to inspect its exact terms in the Inspector.");
    ui.add_space(4.0);
    let rows = view
        .facts
        .defs
        .interest_groups
        .ids()
        .map(|group| GroupRow { country, group })
        .collect();
    table::show(
        ui,
        view,
        "politics_groups",
        &GROUP_COLUMNS,
        |row| Some(Subject::InterestGroup(row.group)),
        rows,
    );
}

fn laws_panel(ui: &mut egui::Ui, view: &mut View<'_>, country: CountryId) {
    ui.strong("National Laws");
    ui.add_space(4.0);
    let active = view.facts.snapshot.laws[country];
    egui::ScrollArea::vertical()
        .id_salt("politics_laws_scroll")
        .auto_shrink(false)
        .show(ui, |ui| {
            let kinds = [
                (LawKind::Trade, "Trade Policy", active.trade),
                (LawKind::Taxation, "Taxation", active.taxation),
                (LawKind::Colonial, "Colonial Policy", active.colonial),
                (LawKind::Land, "Land", active.land),
                (LawKind::Labor, "Labor", active.labor),
                (LawKind::Business, "Companies", active.business),
            ];
            for (kind, heading, current) in kinds {
                law_group(ui, view, country, kind, heading, current);
                ui.add_space(6.0);
            }
        });
}

fn law_group(
    ui: &mut egui::Ui,
    view: &mut View<'_>,
    country: CountryId,
    kind: LawKind,
    heading: &str,
    current: LawId,
) {
    let pending = view.facts.ordered(|cmd| match cmd {
        WorldCommand::EnactLaw { country: c, law }
            if *c == country && view.facts.defs.governance.laws[*law].effect.kind() == kind =>
        {
            Some(*law)
        }
        _ => None,
    });
    ui.label(RichText::new(heading).strong());
    let laws: Vec<(LawId, &LawDef)> = view
        .facts
        .defs
        .governance
        .laws
        .ids()
        .map(|id| (id, &view.facts.defs.governance.laws[id]))
        .filter(|(_, def)| def.effect.kind() == kind)
        .collect();
    for (id, def) in laws {
        let is_active = id == current;
        let is_pending = pending == Some(id);
        let missing = def
            .unlocked_by
            .filter(|tech| !view.facts.snapshot.techs[country].contains(tech));
        ui.horizontal_wrapped(|ui| {
            let label = if is_active {
                RichText::new(&def.name)
                    .strong()
                    .color(ui.visuals().warn_fg_color)
            } else {
                RichText::new(&def.name)
            };
            ui.label(label);
            ui.weak(format!("({})", effect_text(def.effect)));
            if is_active {
                ui.label(RichText::new("In force").weak());
            } else if is_pending {
                ui.label(RichText::new("→ Pending").color(ui.visuals().hyperlink_color));
            } else {
                let is_bondage = def.effect.is_bondage();
                let is_allowed = missing.is_none() && !is_bondage;
                let mut response = ui.add_enabled(is_allowed, Button::new("Enact"));
                if is_bondage {
                    response = response
                        .on_disabled_hover_text("No country can bring back serfdom or slavery");
                }
                if let Some(tech) = missing {
                    let name = &view.facts.defs.techs[tech].name;
                    response = response.on_disabled_hover_text(format!("Requires {name}"));
                }
                if response.clicked() {
                    view.order(WorldCommand::EnactLaw { country, law: id });
                }
            }
        });
        let preview = stance_preview(view.facts, def);
        if !preview.is_empty() {
            ui.indent(("stance", id), |ui| {
                ui.weak(preview);
            });
        }
    }
}

fn effect_text(effect: LawEffect) -> String {
    match effect {
        LawEffect::Trade { least, most } => {
            format!("Tariffs {:.0}%–{:.0}%", least * 100.0, most * 100.0)
        }
        LawEffect::Taxation { least, most } => {
            format!("Income tax {:.0}%–{:.0}%", least * 100.0, most * 100.0)
        }
        LawEffect::Colonial {
            growth,
            bureaucracy,
        } => {
            if growth <= 0.0 {
                "No colonies allowed".to_owned()
            } else {
                format!("Growth ×{growth:.1}, Bureaucracy ×{bureaucracy:.1}")
            }
        }
        LawEffect::Land { rent, bound } => {
            let rent = if rent > 0.0 {
                format!("Rent {:.0}% of the harvest", rent * 100.0)
            } else {
                "No rent".to_owned()
            };
            if bound {
                format!("{rent}, bound to the plot")
            } else {
                rent
            }
        }
        LawEffect::Labor { slavery: true } => "Slavery allowed".to_owned(),
        LawEffect::Labor { slavery: false } => "Slavery forbidden".to_owned(),
        LawEffect::Business {
            sites,
            holds_back,
            state_share,
        } => {
            let sites = sites.map_or("Any number of places".to_owned(), |most| {
                format!("At most {most} places each")
            });
            let monopolies = if holds_back {
                "monopolies may hold back output"
            } else {
                "no holding back of output"
            };
            if state_share > 0.0 {
                let share = state_share * 100.0;
                format!("{sites}, {monopolies}, {share:.0}% of dividends go to the state")
            } else {
                format!("{sites}, {monopolies}")
            }
        }
    }
}

fn stance_preview(facts: Facts<'_>, def: &LawDef) -> String {
    let parts: Vec<String> = def
        .stances
        .iter()
        .map(|s| {
            let group = &facts.defs.interest_groups[s.group].name;
            let sign = if s.approval >= 0.0 { "+" } else { "−" };
            let app = s.approval.abs();
            if (s.clout - 1.0).abs() > 0.001 {
                format!("{group}: {sign}{app:.1}, ×{:.2} clout", s.clout)
            } else {
                format!("{group}: {sign}{app:.1}")
            }
        })
        .collect();
    parts.join(" · ")
}
