//! What the player can do about a conflict: take a side, demand more, talk, or let it come to war.

use defs::{
    Bargain, CountryId, CrisisMeasure, Demand, Demands, Measure, WarId, WarPhase, WorldCommand,
};

use egui::Label;

use super::super::demands_panel::end_dispute;
use super::super::{answer, line, order, start};
use crate::facts::drafts::{Draft, DraftDeal};
use crate::selection::Subject;
use crate::talks::DiplomacyPage;
use crate::ui::view::View;

pub(super) fn show(ui: &mut egui::Ui, view: &mut View<'_>, player: CountryId, war: WarId) {
    let row = &view.facts.snapshot.wars[war];
    if row.asked.contains(&player) {
        agree(ui, view, player, war);
        return;
    }
    let side = row.side_of(player);
    if view.facts.is_fought(war) {
        if let Some(side) = side {
            to_peace_terms(ui, view, row.sides[1 - side].members[0]);
        }
    } else if !row.asked.is_empty() {
        ui.weak("The leaders have signed a deal, and wait for those who have to pay for it.");
    } else if let Some(side) = side {
        take_part(ui, view, player, war, side);
    } else {
        stand_by(ui, view, player, war);
    }
}

/// Offers of peace are made on the page of the enemy.
fn to_peace_terms(ui: &mut egui::Ui, view: &mut View<'_>, enemy: CountryId) {
    ui.horizontal(|ui| {
        if ui.button("Peace terms").clicked() {
            view.shell.select(Subject::Country(enemy));
            view.shell.diplomacy_page = DiplomacyPage::Powers;
        }
    });
}

/// Our leader signed away something of ours.
fn agree(ui: &mut egui::Ui, view: &mut View<'_>, country: CountryId, war: WarId) {
    ui.strong("Our side's leader has signed a deal at our cost");
    let reply = |agree| WorldCommand::AnswerDeal {
        country,
        war,
        agree,
    };
    line(ui, |ui| {
        let alone = "We leave the side, and face whoever demands it alone";
        order(ui, view, "Refuse", alone, reply(false));
        order(ui, view, "Agree", "We pay, and have peace", reply(true));
        let worth = CrisisMeasure::Agreement { war, country };
        view.number(ui, Measure::Crisis(worth));
        ui.weak("worth to us");
    });
}

/// Great powers and allies who were called may join either side.
fn stand_by(ui: &mut egui::Ui, view: &mut View<'_>, country: CountryId, war: WarId) {
    let facts = view.facts;
    let called = facts.is_called(war, country);
    if called {
        ui.strong("We are called for help");
    }
    if facts.conflict_of(country).is_some() {
        ui.weak("We are in a conflict of our own.");
        return;
    }
    if !called && !facts.snapshot.great_powers.contains(&country) {
        ui.weak("Only great powers, and allies who are called, take sides.");
        return;
    }
    for side in [0, 1] {
        let leader = facts.leader(war, side);
        line(ui, |ui| {
            let command = WorldCommand::JoinSide {
                country,
                war,
                with: leader,
                demand: view.shell.talks.claim.filter(|demand| {
                    let enemies = &facts.snapshot.wars[war].sides[1 - side].members;
                    let mut enemies = enemies.iter();
                    enemies.any(|enemy| facts.demandable(*enemy).contains(demand))
                }),
            };
            let hover = "We fight with them if it comes to war, and get what we demand if they win";
            let text = format!("Join {}", facts.country(leader));
            order(ui, view, &text, hover, command);
            let worth = CrisisMeasure::Backing {
                war,
                leader,
                country,
            };
            view.number(ui, Measure::Crisis(worth));
            ui.weak("worth to us");
            let members = facts.members(&facts.snapshot.wars[war], side);
            start(ui, |ui| ui.add(Label::new(members).truncate()));
        });
    }
    let all = [0, 1].map(|side: usize| facts.snapshot.wars[war].sides[side].members.clone());
    claim(ui, view, &all.concat(), "Demand in return");
    if called {
        line(ui, |ui| {
            let hover = "The pact with whoever called us ends, and they resent it";
            let refuse = WorldCommand::RefuseCall { country, war };
            order(ui, view, "Refuse to help", hover, refuse);
        });
    }
}

/// A list of everything that can be demanded of some countries, to pick one thing or nothing.
fn claim(ui: &mut egui::Ui, view: &mut View<'_>, of: &[CountryId], title: &str) {
    let facts = view.facts;
    let of = of.iter().filter(|target| Some(**target) != facts.player());
    let possible: Vec<(CountryId, Demand)> = of
        .flat_map(|target| {
            let demands = facts.demandable(*target).into_iter();
            demands.map(|demand| (*target, demand))
        })
        .collect();
    let picked = &mut view.shell.talks.claim;
    if picked.is_some_and(|demand| possible.iter().all(|(_, other)| *other != demand)) {
        *picked = None;
    }
    let name = |(target, demand): (CountryId, Demand)| match demand {
        Demand::Reparations | Demand::DebtService => {
            format!("{} of {}", facts.demand(demand), facts.country(target))
        }
        Demand::Cession(_) | Demand::TreatyPort(_) => facts.demand(demand),
    };
    let current = possible.iter().find(|(_, demand)| Some(*demand) == *picked);
    let shown = current.map_or_else(|| "Nothing".to_owned(), |pair| name(*pair));
    line(ui, |ui| {
        egui::ComboBox::from_id_salt("claim")
            .selected_text(shown)
            .show_ui(ui, |ui| {
                ui.selectable_value(picked, None, "Nothing");
                for pair in &possible {
                    ui.selectable_value(picked, Some(pair.1), name(*pair));
                }
            });
        start(ui, |ui| ui.label(title));
    });
}

fn take_part(ui: &mut egui::Ui, view: &mut View<'_>, country: CountryId, war: WarId, side: usize) {
    let facts = view.facts;
    let row = &facts.snapshot.wars[war];
    let ours = &row.sides[side];
    let leads = ours.members[0] == country;
    let has_claim = ours.claims.iter().any(|claim| claim.by == country);
    if ours.claims.len() < Demands::MOST && (leads || !has_claim) {
        claim(ui, view, &row.sides[1 - side].members, "Demand more");
        if let Some(demand) = view.shell.talks.claim {
            line(ui, |ui| {
                let hover = "It is on the table at a conference, and a war would be about it, too";
                let add = WorldCommand::AddDemand {
                    country,
                    war,
                    demand,
                };
                order(ui, view, "Add demand", hover, add);
            });
        }
    }
    if !leads {
        let leader = facts.country(ours.members[0]);
        ui.weak(format!("{leader} decides for our side."));
        return;
    }
    if let WarPhase::Conference { .. } = row.phase {
        bargain(ui, view, country, war, side);
    } else {
        line(ui, |ui| {
            let hover = "Both leaders can trade demands, and the war has to wait that long";
            let call = WorldCommand::CallConference { country, war };
            order(ui, view, "Call a conference", hover, call);
        });
    }
    end_dispute(ui, view, country, war, side);
}

/// Tick what each side is to get, and see what both make of it.
fn bargain(ui: &mut egui::Ui, view: &mut View<'_>, country: CountryId, war: WarId, side: usize) {
    let facts = view.facts;
    let sides = &facts.snapshot.wars[war].sides;
    if sides[1 - side].offer.is_some() {
        line(ui, |ui| {
            let hover = "Members who have to give something up are asked first";
            let sign = WorldCommand::AcceptDeal { country, war };
            order(ui, view, "Sign their deal", hover, sign);
        });
    }
    ui.strong("Our deal");
    for by in [side, 1 - side] {
        for claim in &sides[by].claims {
            let talks = &mut view.shell.talks;
            let mut granted = talks.is_granted(by, claim.demand);
            let who = if by == side { "We get" } else { "They get" };
            let text = format!("{who}: {}", facts.demand(claim.demand));
            if ui.checkbox(&mut granted, text).changed() {
                talks.toggle(by, claim.demand);
            }
        }
    }
    let demanded = [0, 1].map(|side: usize| sides[side].demands());
    let gains = view.shell.talks.gains(demanded);
    for (seen_by, name) in [(1 - side, "They would sign"), (side, "Worth to us")] {
        let draft = DraftDeal {
            war,
            seen_by,
            gains,
        };
        answer(ui, view, Draft::Deal(draft), name);
    }
    line(ui, |ui| {
        let offer = WorldCommand::OfferDeal {
            country,
            war,
            bargain: Bargain {
                asks: gains[side],
                grants: gains[1 - side],
            },
        };
        let hover = "It takes the place of what we offered before";
        order(ui, view, "Offer this deal", hover, offer);
    });
}
