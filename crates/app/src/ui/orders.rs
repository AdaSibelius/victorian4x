//! Controls that give orders to the simulation, except for those in `rates`. All of them only write a [`WorldCommand`].

use defs::{BuildingId, CompanyId, LinkId, LinkPriority, Measure, NodeId, ProjectId, WorldCommand};
use egui::{Button, ComboBox};

use super::view::View;
use crate::facts::names::priority_name;
use crate::facts::Order;

const PRIORITIES: [LinkPriority; 3] = [
    LinkPriority::Profit,
    LinkPriority::Necessities,
    LinkPriority::Materials,
];

/// Queue one more level of a building of ours.
pub fn expand(ui: &mut egui::Ui, view: &mut View<'_>, id: BuildingId) {
    let row = view.facts.snapshot.buildings[id];
    let Some(country) = view.facts.player().filter(|_| view.facts.is_ours(row.node)) else {
        return;
    };
    let hover = "Queue one more level at this place";
    if ui.button("Expand").on_hover_text(hover).clicked() {
        view.order(WorldCommand::Build {
            country,
            node: row.node,
            building: row.building_type,
        });
    }
}

/// The method in use or ordered, with a menu of the others if the building is ours.
pub fn method(ui: &mut egui::Ui, view: &mut View<'_>, id: BuildingId) {
    let facts = view.facts;
    let row = facts.snapshot.buildings[id];
    let name = |method| &facts.defs.methods[method].name;
    let ordered = facts.ordered(|command| match command {
        WorldCommand::SetMethod {
            building, method, ..
        } if *building == id => Some(*method),
        _ => None,
    });
    let wanted = ordered.or(row.pending).unwrap_or(row.method);
    let text = if wanted == row.method {
        name(row.method).clone()
    } else {
        format!("→ {}", name(wanted))
    };
    let Some(country) = facts.player().filter(|_| facts.is_ours(row.node)) else {
        ui.label(text);
        return;
    };
    let menu = ComboBox::from_id_salt(("method", id))
        .selected_text(text)
        .truncate()
        .width(ui.available_width().min(190.0));
    let menu = menu.show_ui(ui, |ui| {
        for method in &facts.defs.buildings[row.building_type].methods {
            let missing = facts.missing_tech(*method);
            let button = Button::selectable(*method == wanted, name(*method));
            let mut response = ui.add_enabled(missing.is_none(), button);
            if let Some(tech) = missing {
                let tech = &facts.defs.techs[tech].name;
                response = response.on_disabled_hover_text(format!("Needs {tech}"));
            }
            if response.clicked() && *method != wanted {
                view.order(WorldCommand::SetMethod {
                    country,
                    building: id,
                    method: *method,
                });
            }
        }
    });
    if wanted != row.method {
        let now = format!(
            "Runs {} until the equipment for {} is complete",
            name(row.method),
            name(wanted)
        );
        menu.response.on_hover_text(now);
    }
}

/// Choose one of our nodes, then what to build there.
pub fn construct(ui: &mut egui::Ui, view: &mut View<'_>) {
    let nodes: Vec<_> = view.facts.our_nodes().collect();
    ui.menu_button("Construct…", |ui| {
        for node in nodes {
            let name = view.facts.node(node);
            ui.menu_button(name, |ui| construct_at(ui, view, node));
        }
    });
}

pub fn construct_at(ui: &mut egui::Ui, view: &mut View<'_>, node: NodeId) {
    let Some(country) = view.facts.player() else {
        return;
    };
    let defs = view.facts.defs;
    for building in defs.buildings.ids() {
        if ui.button(&defs.buildings[building].name).clicked() {
            view.order(WorldCommand::Build {
                country,
                node,
                building,
            });
        }
    }
}

/// Move a project or yard order within its queue, or give it up.
pub fn project(ui: &mut egui::Ui, view: &mut View<'_>, id: ProjectId) {
    let (node, current_place, length) = if let Some(row) = view.facts.project(id) {
        let len = view
            .facts
            .snapshot
            .projects
            .iter()
            .filter(|other| other.node == row.node)
            .count();
        (row.node, row.place, len)
    } else if let Some(order) = view.facts.yard_order(id) {
        let len = view
            .facts
            .snapshot
            .yard_orders
            .iter()
            .filter(|other| other.building == order.building)
            .count();
        (order.node, order.place, len)
    } else {
        return;
    };
    let Some(country) = view.facts.player().filter(|_| view.facts.is_ours(node)) else {
        return;
    };
    let place = match view.facts.project_order(id) {
        Some(Order::Cancel) => return,
        Some(Order::MoveTo(place)) => place,
        None => current_place,
    };
    let earlier = ui.add_enabled(place > 0, Button::new("⏶"));
    let earlier = earlier.on_hover_text("Build earlier").clicked();
    let later = ui.add_enabled(place as usize + 1 < length, Button::new("⏷"));
    let later = later.on_hover_text("Build later").clicked();
    for (clicked, place) in [(earlier, place.saturating_sub(1)), (later, place + 1)] {
        if clicked {
            view.order(WorldCommand::MoveProject {
                country,
                project: id,
                place,
            });
        }
    }
    let hover = "Take it out of the queue. Goods already on site are scrapped.";
    if ui.button("Cancel").on_hover_text(hover).clicked() {
        view.order(WorldCommand::CancelProject {
            country,
            project: id,
        });
    }
}

/// Queue one more level of a link at one of our ends.
pub fn upgrade(ui: &mut egui::Ui, view: &mut View<'_>, id: LinkId) {
    let def = &view.facts.defs.scenario.links[id];
    let ends = [def.from, def.to];
    let ends: Vec<_> = ends
        .into_iter()
        .filter(|end| view.facts.is_ours(*end))
        .collect();
    let Some(country) = view.facts.player().filter(|_| !ends.is_empty()) else {
        return;
    };
    ui.menu_button("Upgrade", |ui| {
        for node in ends {
            let text = format!("Build at {}", view.facts.node(node));
            if ui.button(text).clicked() {
                view.order(WorldCommand::UpgradeLink {
                    country,
                    node,
                    link: id,
                });
            }
        }
    });
}

/// What a link carries first, with a menu if one end is ours.
pub fn priority(ui: &mut egui::Ui, view: &mut View<'_>, id: LinkId) {
    let facts = view.facts;
    let ordered = facts.ordered(|command| match command {
        WorldCommand::SetLinkPriority { link, priority, .. } if *link == id => Some(*priority),
        _ => None,
    });
    let now = ordered.unwrap_or(facts.snapshot.links[id].priority);
    let def = &facts.defs.scenario.links[id];
    let ours = facts.is_ours(def.from) || facts.is_ours(def.to);
    let Some(country) = facts.player().filter(|_| ours) else {
        ui.label(priority_name(now));
        return;
    };
    ComboBox::from_id_salt(("priority", id))
        .selected_text(priority_name(now))
        .truncate()
        .width(ui.available_width().min(110.0))
        .show_ui(ui, |ui| {
            for priority in PRIORITIES {
                let chosen = ui.selectable_label(priority == now, priority_name(priority));
                if chosen.clicked() && priority != now {
                    view.order(WorldCommand::SetLinkPriority {
                        country,
                        link: id,
                        priority,
                    });
                }
            }
        });
}

/// The days left of the charter of a company. For one of ours that has none, the fee and a button to
/// grant it one.
pub fn charter(ui: &mut egui::Ui, view: &mut View<'_>, company: CompanyId) {
    let facts = view.facts;
    let row = facts.snapshot.companies[company];
    if row.has_charter {
        view.number(ui, Measure::CharterDays(company));
        ui.weak("days left");
        return;
    }
    let country = facts.player().filter(|_| facts.is_our_company(company));
    let Some((country, industry)) = country.zip(row.industry) else {
        return;
    };
    view.number(ui, Measure::CharterFee(company));
    let years = facts.defs.companies.charters.years;
    let hover = format!(
        "For this fee, only it may open new places of its industry in our country for {years} years"
    );
    let button = ui.add_enabled(!facts.is_chartered(industry), Button::new("Grant"));
    let button = button.on_disabled_hover_text("A company in this industry has a charter");
    if button.on_hover_text(hover).clicked() {
        view.order(WorldCommand::GrantCharter { country, company });
    }
}
