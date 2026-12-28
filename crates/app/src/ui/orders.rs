//! Controls that give orders to the simulation. All of them only write a [`WorldCommand`].

use defs::{
    BuildingId, CountryId, GoodId, LinkId, LinkPriority, Measure, NodeId, ProjectId, WorldCommand,
};
use egui::{Button, ComboBox, DragValue};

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
    let hover = "Queue one more level at this node";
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
    let now = ordered.unwrap_or(facts.snapshot.links[id]);
    let def = &facts.defs.scenario.links[id];
    let ours = facts.is_ours(def.from) || facts.is_ours(def.to);
    let Some(country) = facts.player().filter(|_| ours) else {
        ui.label(priority_name(now));
        return;
    };
    ComboBox::from_id_salt(("priority", id))
        .selected_text(priority_name(now))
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

pub fn income_tax(ui: &mut egui::Ui, view: &mut View<'_>, country: CountryId) {
    let ordered = view.facts.ordered(|command| match command {
        WorldCommand::SetIncomeTax {
            country: c,
            permille,
        } if *c == country => Some(*permille),
        _ => None,
    });
    if let Some(permille) = rate(ui, view, Measure::IncomeTax(country), ordered, 100.0) {
        view.order(WorldCommand::SetIncomeTax { country, permille });
    }
}

pub fn tariff(ui: &mut egui::Ui, view: &mut View<'_>, partner: CountryId, good: GoodId) {
    let Some(country) = view.facts.player() else {
        return;
    };
    let ordered = view.facts.ordered(|command| match command {
        WorldCommand::SetTariff {
            country: c,
            partner: p,
            good: g,
            permille,
        } if (*c, *p, *g) == (country, partner, good) => Some(*permille),
        _ => None,
    });
    let measure = Measure::TariffRate {
        importer: country,
        partner,
        good,
    };
    if let Some(permille) = rate(ui, view, measure, ordered, 500.0) {
        view.order(WorldCommand::SetTariff {
            country,
            partner,
            good,
            permille,
        });
    }
}

/// Edit a share in percent. Returns the new thousandths once the player lets go or presses
/// Enter, so that a drag gives one order instead of dozens.
fn rate(
    ui: &mut egui::Ui,
    view: &View<'_>,
    measure: Measure,
    ordered: Option<u16>,
    most: f64,
) -> Option<u16> {
    // A treaty may change a rate after the player set it. The first term is what was set.
    let set = view.facts.figure(measure)?.terms.first();
    let now = set.map_or(0.0, |term| term.amount) * 1000.0;
    let now = ordered.unwrap_or(now.round() as u16);
    let draft_id = ui.id().with(("rate", measure));
    let draft: Option<f64> = ui.data(|data| data.get_temp(draft_id));
    let mut percent = draft.unwrap_or(f64::from(now) / 10.0);
    let field = DragValue::new(&mut percent)
        .range(0.0..=most)
        .speed(0.1)
        .fixed_decimals(1)
        .suffix("%")
        .update_while_editing(false);
    let response = ui.add(field).on_hover_text("Drag, or click to type");
    if response.dragged() {
        ui.data_mut(|data| data.insert_temp(draft_id, percent));
        return None;
    }
    ui.data_mut(|data| data.remove_temp::<f64>(draft_id));
    let permille = (percent * 10.0).round() as u16;
    let done = response.drag_stopped() || response.changed();
    (done && permille != now).then_some(permille)
}
