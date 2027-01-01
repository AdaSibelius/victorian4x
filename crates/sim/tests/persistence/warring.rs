//! Treaties, a war, and an occupation in saves, and what saves from before them gain.

use std::sync::Arc;

use defs::{
    Amount, BuildingId, ComponentId, Control, CountryDef, CountryId, Defs, Demand, Demands,
    DesignId, DiplomacyDef, FormationId, FrontId, GoodId, LinkDef, LinkId, LinkModeId, Mission,
    NodeId, Pact, Part, Parts, StartPop, TreatyId, WarId, WorldCommand,
};
use sim::{Diplomacy, TreatyPhase, TreatyTerms, World};

use crate::campaign::{FRANCE, HOT_BLAST};
use crate::common::{fixture_defs, run, BRITAIN};

/// `warring_campaign()`, written when saves were at version 7. Never regenerate it.
const SAVE_V7: &[u8] = include_bytes!("../fixtures/save_v7.bin");
const SAVE_V6: &[u8] = include_bytes!("../fixtures/save_v6.bin");

const PRUSSIA: CountryId = CountryId(2);
const LONDON: NodeId = NodeId(0);
const WIGAN: NodeId = NodeId(1);
const PARIS: NodeId = NodeId(2);
const CAPE: NodeId = NodeId(3);
const WAR: WarId = WarId(0);
/// From Wigan to Paris.
const LANE: LinkId = LinkId(3);
const FLEET: FormationId = FormationId(0);
const ARMY: FormationId = FormationId(1);

/// Britain at Wigan with a shipyard and a mine that equips armies, France in Paris and London,
/// and Prussia at the Cape. A road leads from Wigan to London, and a sea lane of 600 km to Paris.
/// Armies live on coal, which Wigan has.
pub fn warring_defs() -> Arc<Defs> {
    let mut defs = (*fixture_defs()).clone();
    let scenario = &mut defs.scenario;
    scenario.countries[BRITAIN].techs.push(HOT_BLAST);
    scenario.countries[BRITAIN].capital = WIGAN;
    scenario.countries.push(CountryDef {
        key: "prussia".into(),
        name: "Prussia".into(),
        capital: CAPE,
        treasury: 1e6,
        techs: Vec::new(),
        laws: Vec::new(),
        rates: Vec::new(),
        debts: Vec::new(),
        weekly: None,
    });
    scenario.nodes[LONDON].control = Control::Country(FRANCE);
    scenario.nodes[CAPE].control = Control::Country(PRUSSIA);
    scenario.pops.push(StartPop {
        node: WIGAN,
        profession: defs::ProfessionId(1),
        size: 1000,
        enslaved: false,
    });
    scenario.links.push(LinkDef {
        from: WIGAN,
        to: PARIS,
        mode: LinkModeId(1),
        distance_km: 600.0,
        level: 1,
    });
    defs.military.armies.supplies = vec![Amount {
        good: GoodId(1),
        amount: 7.0,
    }];
    // So that the army has not recovered yet.
    defs.diplomacy.recovery.recruits_per_week = 1e-3;
    Arc::new(defs)
}

fn submit(world: &mut World, command: WorldCommand) {
    assert_eq!(world.submit(command), Ok(()), "{command:?}");
}

fn propose(country: CountryId, partner: CountryId, pact: Pact) -> WorldCommand {
    WorldCommand::ProposePact {
        country,
        partner,
        pact,
    }
}

fn terms() -> Demands {
    Demands::new(&[Demand::Cession(LONDON), Demand::Reparations]).expect("they are few")
}

/// 160 days in which Britain signs a trade pact with Prussia, gets the offer of another, blockades
/// Paris, takes London, and offers a peace that France has not signed.
pub fn warring_campaign() -> World {
    let mut world = World::new(warring_defs(), 42);
    let country = BRITAIN;
    let ship = [(0, 1), (1, 1), (2, 1), (3, 20), (4, 2)];
    for list in [&ship[..], &[(5, 1)]] {
        let part = |&(component, count): &(u16, u16)| Part {
            component: ComponentId(component),
            count,
        };
        let parts: Vec<Part> = list.iter().map(part).collect();
        let parts = Parts::new(&parts).expect("they are few");
        submit(&mut world, WorldCommand::SaveDesign { country, parts });
    }
    submit(&mut world, propose(BRITAIN, PRUSSIA, Pact::Trade));
    run(&mut world, 1);
    let answer = WorldCommand::AnswerPact {
        country: PRUSSIA,
        treaty: TreatyId(0),
        accept: true,
    };
    submit(&mut world, answer);
    for (building, design, count) in [(1, 0, 1), (0, 1, 8)] {
        let units = WorldCommand::OrderUnits {
            country,
            building: BuildingId(building),
            design: DesignId(design),
            count,
        };
        submit(&mut world, units);
    }
    run(&mut world, 109);
    let play = WorldCommand::StartPlay {
        country,
        target: FRANCE,
        demands: terms(),
    };
    submit(&mut world, play);
    run(&mut world, 1);
    submit(&mut world, WorldCommand::DeclareWar { country, war: WAR });
    run(&mut world, 1);
    let march = Mission::Front(FrontId(0));
    for (formation, mission) in [(ARMY, march), (FLEET, Mission::SeaLane(LANE))] {
        let assign = WorldCommand::SetMission {
            country,
            formation,
            mission: Some(mission),
        };
        submit(&mut world, assign);
    }
    run(&mut world, 47);
    submit(&mut world, propose(PRUSSIA, BRITAIN, Pact::Defense));
    let offer = WorldCommand::OfferPeace {
        country,
        war: WAR,
        demands: terms(),
    };
    submit(&mut world, offer);
    run(&mut world, 1);
    world
}

#[test]
fn a_version_7_save_loads_with_its_treaties_and_its_war() {
    let mut world = World::load(SAVE_V7).expect("version 7 saves stay readable");
    let state = world.state();
    let diplomacy = &state.diplomacy;
    assert_eq!((state.days_elapsed, state.seed), (160, 42));
    let trade = diplomacy.pact(PRUSSIA, BRITAIN, Pact::Trade);
    assert_eq!(trade, Some(TreatyId(0)));
    // Proposed on day 160, for 60 days.
    let offered = TreatyPhase::Proposed { until: 220 };
    assert_eq!(diplomacy.treaties[TreatyId(1)].phase, offered);
    assert_eq!(state.nodes.owner[LONDON], Some(FRANCE));
    assert_eq!(state.holder(LONDON), Some(BRITAIN));
    let formations = &state.forces.formations;
    assert_eq!(formations.mission[FLEET], Some(Mission::SeaLane(LANE)));
    assert_eq!(formations.mission[ARMY], None);
    let strength = formations.strength[ARMY];
    assert!(strength > 0.8 && strength < 1.0, "{strength}");
    // 20 guns of 2 and 10% for each of 4 points of armor, against 60 for 600 km.
    let power = 40.0 * 1.4 * formations.readiness[FLEET];
    let open = state.links.open[LANE];
    assert!(
        open < 0.1 && (open - (1.0 - power / 60.0)).abs() < 0.01,
        "{open}"
    );

    let peace = WorldCommand::AcceptPeace {
        country: FRANCE,
        war: WAR,
    };
    submit(&mut world, peace);
    run(&mut world, 1);
    let state = world.state();
    assert_eq!(state.governor(LONDON), Some(BRITAIN));
    assert_eq!(state.links.open[LANE], 1.0);
    let mut treaties = state.diplomacy.in_force();
    let reparations = treaties.find(|(_, t)| t.terms == TreatyTerms::Reparations);
    let countries = reparations.map(|(_, treaty)| treaty.countries);
    assert_eq!(countries, Some([BRITAIN, FRANCE]));
}

#[test]
fn a_version_6_save_gains_diplomacy_and_keeps_its_forces_whole() {
    let mut world = World::load(SAVE_V6).expect("version 6 saves stay readable");
    let state = world.state();
    assert_eq!(state.diplomacy, Diplomacy::default());
    let formations = &state.forces.formations;
    assert_eq!(*formations.strength, [1.0, 1.0]);
    assert_eq!(*formations.mission, [None, None]);
    assert_eq!(world.defs().diplomacy, DiplomacyDef::standard());
    let play = WorldCommand::StartPlay {
        country: BRITAIN,
        target: FRANCE,
        demands: Demands::new(&[Demand::Reparations]).expect("it is one"),
    };
    submit(&mut world, play);
    submit(&mut world, propose(FRANCE, BRITAIN, Pact::Trade));
    run(&mut world, 1);
    let diplomacy = &world.state().diplomacy;
    assert_eq!(diplomacy.wars.len(), 1);
    // The demands came first, and opponents sign no pacts.
    let trade = |treaty: &sim::Treaty| treaty.terms == TreatyTerms::Pact(Pact::Trade);
    assert!(!diplomacy.treaties.iter().any(trade));
}
