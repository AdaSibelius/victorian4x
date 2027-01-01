//! How the player learns what other countries do: alerts, badges, the event log, and sound.

use std::sync::{Arc, LazyLock};

use defs::{
    Interrupt, LogEntry, Measure, Pact, Snapshot, TreatyId, TreatyPhase, TreatyRow, TreatyTerms,
};
use sim::World;

use super::super::figures::{put, remove};
use super::super::watched;
use super::{console, console_against, run_until, BRITAIN, CAMPAIGN, FRANCE, THREATENED, WAR};
use crate::alerts::{alerts, problems};
use crate::audio::{AudioCue, CueTracker};
use crate::facts::Facts;
use crate::selection::Subject;
use crate::shell::{MapLens, Screen};
use crate::ui::map::{lenses, military};

/// The first day of the war on which the enemy attacks a front and closes a sea lane.
static ATTACKED: LazyLock<World> = LazyLock::new(|| {
    let mut world = THREATENED.clone();
    run_until(&mut world, |world| {
        let diplomacy = &world.state().diplomacy;
        let mut fronts = diplomacy.fronts.ids();
        let attacked = fronts.any(|front| {
            diplomacy.fronts[front].war == WAR && world.explain_attack(front, 0, None) > 0.0
        });
        let mut lanes = world.defs().scenario.links.ids();
        attacked && lanes.any(|lane| world.explain_blockade(lane, None) > 0.0)
    });
    world
});

fn kinds(facts: Facts<'_>) -> Vec<(&'static str, Measure)> {
    let found = alerts(facts);
    found
        .iter()
        .map(|alert| (alert.kind, alert.measure))
        .collect()
}

#[test]
fn attacks_and_blockades_of_the_enemy_are_alerts_and_our_own_are_not() {
    let mut window = console(watched(ATTACKED.clone(), 0));
    let snapshot = &window.snapshot;
    let mut fronts = snapshot.fronts.ids();
    let value = |window: &super::Window, measure| window.facts().value(measure).unwrap_or(0.0);
    let attack = |front, side| Measure::FrontAttack { front, side };
    let front = fronts.find(|front| value(&window, attack(*front, 0)) > 0.0);
    let front = front.expect("the enemy attacks");
    let mut lanes = snapshot.links.ids();
    let lane = lanes.find(|lane| value(&window, Measure::Blockade(*lane)) > 0.0);
    let lane = lane.expect("the enemy closes a lane");
    let found = kinds(window.facts());
    assert!(found.contains(&("Under attack", attack(front, 0))));
    assert!(found.contains(&("Blockaded", Measure::Blockade(lane))));

    // The same attack and the same fleets, but ours.
    let theirs = value(&window, attack(front, 0));
    remove(&mut window.snapshot, &[attack(front, 0)]);
    put(&mut window.snapshot, [(attack(front, 1), theirs)]);
    for row in window.snapshot.formations.iter_mut() {
        row.country = BRITAIN;
    }
    let found = kinds(window.facts());
    let bad = |(kind, _): &(&str, Measure)| ["Under attack", "Blockaded"].contains(kind);
    assert!(!found.iter().any(bad), "{found:?}");
}

#[test]
fn a_closed_sea_lane_stands_out_on_the_military_lens() {
    let mut window = console(watched(ATTACKED.clone(), 0));
    let closed = |window: &super::Window| {
        let mut lanes = window.snapshot.links.ids();
        lanes.find(|lane| {
            let share = window.facts().value(Measure::Blockade(*lane));
            share.is_some_and(|share| share > 0.0)
        })
    };
    let lane = closed(&window).expect("the enemy closes a lane");
    // A landing makes a front of the same lane. Here it is about the blockade alone.
    let fronts = window.snapshot.fronts.iter().copied();
    let fronts = fronts.map(|mut front| {
        front.open &= front.link != lane;
        front
    });
    window.snapshot.fronts = fronts.collect();
    let visual = lenses::link_visual(window.facts(), MapLens::Military, lane);
    assert_eq!(visual.color, military::CLOSED);
    let badge = visual.badge.expect("it says how much is closed");
    assert!(
        badge.starts_with("Closed ") && badge.ends_with('%'),
        "{badge}"
    );
    assert_eq!(visual.click_target, Measure::Blockade(lane).into());
}

#[test]
fn the_top_bar_counts_diplomatic_alerts_and_opens_the_console() {
    let mut window = console_against(&THREATENED);
    window.shell.docked = None;
    let found = problems(window.facts());
    let diplomatic = found.iter().filter(|problem| problem.is_diplomatic());
    let count = diplomatic.count();
    assert!(count > 0 && count < found.len());
    let drawn = window.settled();
    assert_eq!(drawn.alerts_on("F1 Cabinet"), Some(found.len()));
    assert_eq!(drawn.alerts_on("F10 Diplomacy"), Some(count));
    window.click("F10 Diplomacy");
    assert_eq!(window.shell.docked, Some(Screen::Diplomacy));
}

#[test]
fn a_diplomatic_event_leads_to_what_it_is_about() {
    let mut window = console_against(&THREATENED);
    window.shell.docked = None;
    window.shell.event_log_open = true;
    let demands = window.facts().event(Interrupt::DemandsMade(WAR));
    window.click(&demands);
    assert_eq!(window.shell.docked, Some(Screen::Diplomacy));
    let selected = window.shell.selection.expect("it was clicked");
    assert_eq!(selected.subject, Subject::War(WAR));
}

#[test]
fn a_pact_makes_a_sound_only_if_it_is_ours() {
    let signed = |countries| -> Snapshot {
        let mut next = CAMPAIGN.clone();
        let pact = TreatyRow {
            terms: TreatyTerms::Pact(Pact::Trade),
            countries,
            phase: TreatyPhase::InForce { until: None },
        };
        next.treaties = next.treaties.iter().copied().chain([pact]).collect();
        let last = next.treaties.ids().last().expect("it was just added");
        let interrupt = Interrupt::PactSigned(TreatyId(last.0));
        let date = next.date;
        Arc::make_mut(&mut next.log).push(LogEntry { date, interrupt });
        next
    };
    let cues = |next: &Snapshot| {
        let facts = |snapshot| Facts {
            defs: &super::CHANNEL_1836,
            snapshot,
        };
        let mut tracker = CueTracker::default();
        tracker.observe(facts(&*CAMPAIGN), 0, false);
        tracker.observe(facts(next), 0, false)
    };
    let prussia = defs::CountryId(2);
    assert_eq!(cues(&signed([FRANCE, prussia])), []);
    assert_eq!(cues(&signed([FRANCE, BRITAIN])), [AudioCue::Interrupt]);
}

#[test]
fn a_colony_of_a_rival_is_told_in_the_log_and_leads_to_the_console() {
    let mut window = console(CAMPAIGN.clone());
    window.shell.docked = None;
    window.shell.event_log_open = true;
    let mut owners = window.snapshot.owners.ids();
    let node = owners.find(|node| window.snapshot.owners[*node].is_none());
    let node = node.expect("two frontiers are free");
    let (date, by) = (window.snapshot.date, FRANCE);
    let interrupt = Interrupt::FrontierClaimed { node, by };
    Arc::make_mut(&mut window.snapshot.log).push(LogEntry { date, interrupt });
    let name = window.facts().node(node);
    let told = format!("France founds a colony at {name}.");
    window.click(&told);
    assert_eq!(window.shell.docked, Some(Screen::Diplomacy));
    let selected = window.shell.selection.expect("it was clicked");
    assert_eq!(selected.subject, Subject::Node(node));
}

#[test]
fn pacts_between_other_countries_are_in_the_log_only_when_asked_for() {
    let mut window = console(CAMPAIGN.clone());
    window.shell.docked = None;
    window.shell.event_log_open = true;
    let pact = |countries| TreatyRow {
        terms: TreatyTerms::Pact(Pact::Trade),
        countries,
        phase: TreatyPhase::InForce { until: None },
    };
    let known = window.snapshot.treaties.iter().copied();
    let pacts = [[FRANCE, defs::CountryId(2)], [FRANCE, BRITAIN]].map(pact);
    window.snapshot.treaties = known.chain(pacts).collect();
    let ids: Vec<_> = window.snapshot.treaties.ids().collect();
    let [.., foreign, ours] = ids[..] else {
        panic!("two were just added");
    };
    let date = window.snapshot.date;
    let signed = [foreign, ours].map(Interrupt::PactSigned);
    let entries = signed.map(|interrupt| LogEntry { date, interrupt });
    window.snapshot.log = Arc::new(entries.to_vec());
    let [foreign, ours] = signed.map(|event| window.facts().event(event));

    let drawn = window.settled();
    assert!(drawn.shows(&ours) && !drawn.shows(&foreign));
    window.click("Foreign pacts");
    let drawn = window.settled();
    assert!(drawn.shows(&ours) && drawn.shows(&foreign));
}
