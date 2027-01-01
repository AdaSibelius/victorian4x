//! The Inspector and the Watch List on the shipped scenario.

use defs::{Cause, GoodId, Measure, NodeId, TechId};

use super::{campaign, Window, CAMPAIGN};
use crate::facts::numbers::exact;
use crate::selection::{Selection, Subject};
use crate::shell::ShellState;
use crate::ui::inspector::links;

const GRAIN_IN_LONDON: Measure = Measure::Price(NodeId(0), GoodId(0));

fn inspecting(selection: impl Into<Selection>) -> Window {
    let mut shell = ShellState::default();
    shell.select(selection);
    Window::new(CAMPAIGN.clone(), shell)
}

#[test]
fn a_term_leads_to_the_number_behind_it() {
    let mut window = inspecting(GRAIN_IN_LONDON);
    let scarcity = window.facts().cause(Cause::Scarcity);
    window.click(&scarcity);
    let demand = Measure::Demand(NodeId(0), GoodId(0));
    assert_eq!(window.shell.selection, Some(demand.into()));
    let value = window.facts().value(demand).expect("London buys grain");
    assert!(window.look_away().shows(&exact(demand, value)));
}

#[test]
fn every_link_of_every_derivation_leads_somewhere() {
    let build = |node, building| defs::WorldCommand::Build {
        country: defs::CountryId(0),
        node: NodeId(node),
        building: defs::BuildingTypeId(building),
    };
    let snapshot = campaign(&[build(0, 0), build(0, 1)]);
    let window = Window::new(snapshot, ShellState::default());
    let facts = window.facts();
    for (measure, figure) in facts.snapshot.figures.iter() {
        for term in figure.terms.iter() {
            let Some(behind) = facts.behind(measure, term.cause) else {
                continue;
            };
            if let Some(deeper) = behind.measure {
                assert!(facts.value(deeper).is_some(), "{measure:?} to {deeper:?}");
            }
            assert_ne!(behind.measure, Some(measure), "a link to itself");
        }
        for (title, rows) in links::groups(facts, Subject::of(measure)) {
            for (_, number) in rows {
                let known = number.is_none_or(|number| facts.value(number).is_some());
                assert!(known, "{title} of {measure:?}: {number:?}");
            }
        }
    }
}

#[test]
fn a_market_names_who_supplies_and_who_uses_the_good() {
    let defs = &super::CHANNEL_1836;
    let node = |name| {
        let mut nodes = defs.scenario.nodes.ids();
        let found = nodes.find(|id| defs.scenario.nodes[*id].name == name);
        found.expect(name)
    };
    let coal = defs.goods.ids().find(|id| defs.goods[*id].name == "Coal");
    let (coal, wigan) = (coal.expect("coal"), node("Wigan"));
    let mut window = inspecting(Subject::Market(wigan, coal));
    let drawn = window.settled();
    let users = drawn.position("Used by").y;
    let listed = |name: &str, below: f32| {
        let mut texts = drawn.texts.iter().filter(|text| text.text == name);
        texts.any(|text| (0.0..60.0).contains(&(text.center.y - below)))
    };
    // data/scenario.ron: Wigan has a coal mine and an ironworks.
    assert!(listed("Coal Mine, Wigan", drawn.position("Supplied by").y));
    assert!(listed("Ironworks, Wigan", users));
}

#[test]
fn a_market_names_its_suppliers_from_elsewhere() {
    let window = inspecting(GRAIN_IN_LONDON);
    let facts = window.facts();
    let imports = facts.snapshot.markets.iter().filter_map(|row| {
        let maker = row.top_supplier?;
        (facts.snapshot.buildings[maker].node != row.node).then_some((row, maker))
    });
    let imports: Vec<_> = imports.collect();
    assert!(!imports.is_empty(), "trade has begun after twenty weeks");
    for (row, maker) in imports {
        let groups = links::groups(facts, Subject::Market(row.node, row.good));
        let (title, suppliers) = &groups[0];
        assert_eq!(*title, "Supplied by");
        assert!(
            suppliers.contains(&(Subject::Building(maker), None)),
            "{row:?}"
        );
    }
}

#[test]
fn pinned_numbers_stay_on_the_watch_list_until_unpinned() {
    let mut window = inspecting(GRAIN_IN_LONDON);
    window.click("Pin");
    assert_eq!(window.shell.pins, [GRAIN_IN_LONDON.into()]);
    window.shell.select(Subject::Tech(TechId(0)));
    let name = window.facts().subject(Subject::of(GRAIN_IN_LONDON));
    window.click(&name);
    let market: Selection = Subject::of(GRAIN_IN_LONDON).into();
    assert_eq!(window.shell.selection, Some(market));
    window.click("✖");
    assert!(window.shell.pins.is_empty());
}
