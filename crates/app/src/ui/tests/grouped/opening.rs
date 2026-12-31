//! The way into a group on F3 and back, and the switch for what to group by.

use std::collections::BTreeSet;

use super::{first_column, markets, pane};
use crate::facts::Facts;
use crate::shell::{MarketsBy, OpenMarkets, Scope, Screen};
use crate::ui::tests::{CAMPAIGN, CHANNEL_1836};

#[test]
fn every_market_is_in_one_group_and_can_be_reached_through_it() {
    let defs = &CHANNEL_1836;
    let facts = Facts {
        defs,
        snapshot: &CAMPAIGN,
    };
    for scope in [Scope::Ours, Scope::World] {
        let listed = CAMPAIGN.markets.iter();
        let listed = listed.filter(|row| scope == Scope::World || facts.is_ours(row.node));
        let listed: BTreeSet<_> = listed
            .map(|row| (facts.good(row.good), facts.node(row.node)))
            .collect();
        for (by, title, all) in [
            (MarketsBy::Good, "Good", "⏴ All goods"),
            (MarketsBy::Place, "Place", "⏴ All places"),
        ] {
            let mut window = markets(CAMPAIGN.clone(), by, scope);
            let groups = first_column(&window.settled(), title);
            let mut reached = Vec::new();
            for group in &groups {
                window.click(group);
                let of_group = if by == MarketsBy::Good {
                    "Place"
                } else {
                    "Good"
                };
                let name = group.trim_start_matches("⏵ ");
                for row in first_column(&window.settled(), of_group) {
                    reached.push(match by {
                        MarketsBy::Good => (name.to_owned(), row),
                        _ => (row, name.to_owned()),
                    });
                }
                window.click(all);
            }
            assert_eq!(first_column(&window.settled(), title), groups);
            assert_eq!(reached.len(), listed.len(), "{scope:?} {by:?}");
            let reached: BTreeSet<_> = reached
                .iter()
                .map(|(good, place)| (good.as_str(), place.as_str()))
                .collect();
            assert_eq!(reached, listed, "{scope:?} {by:?}");
        }
    }
}

#[test]
fn a_group_out_of_scope_gives_way_to_the_list_of_groups() {
    let paris = CHANNEL_1836.scenario.nodes.ids();
    let mut paris = paris.filter(|node| CHANNEL_1836.scenario.nodes[*node].name == "Paris");
    let paris = paris.next().expect("it is on the map");
    let mut window = markets(CAMPAIGN.clone(), MarketsBy::Place, Scope::World);
    window.click("⏵ Paris");
    assert_eq!(
        window.shell.groups.open_markets,
        Some(OpenMarkets::At(paris))
    );
    assert!(window.settled().shows("⏴ All places"));
    window.click("Own country");
    let drawn = window.settled();
    assert!(drawn.shows("⏵ London") && !drawn.shows("⏵ Paris"));
    assert!(!drawn.shows("⏴ All places"));
}

#[test]
fn a_click_on_the_switch_groups_anew_and_leaves_the_open_group() {
    let mut window = markets(CAMPAIGN.clone(), MarketsBy::Good, Scope::Ours);
    window.click("⏵ Grain");
    // In an open group, "Place" is also the title of a column, below the switch.
    let drawn = window.settled();
    let texts = pane(&drawn, Screen::Markets).into_iter();
    let switch = texts.filter(|text| text.text == "Place");
    let switch = switch.min_by(|a, b| a.center.y.total_cmp(&b.center.y));
    window.click_at(switch.expect("the switch").center);
    let drawn = window.settled();
    assert!(drawn.shows("⏵ London") && !drawn.shows("⏴ All goods"));

    window.click("⏵ London");
    window.click("Nothing");
    let drawn = window.settled();
    assert!(!drawn.shows("⏴ All places") && !drawn.shows("⏵ London"));
    let first = &CAMPAIGN.markets[0];
    let good = &CHANNEL_1836.goods[first.good].name;
    assert_eq!(&first_column(&drawn, "Good")[0], good);
}
