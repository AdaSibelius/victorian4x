//! A player who gives an order of every kind, over and over, whether it is wise or not. Orders
//! follow from the state alone, so a resumed campaign gets the same ones.

use defs::{
    CountryId, Defs, Demand, Demands, LinkPriority, Mission, Pact, Part, Parts, TreatyId,
    TreatyPhase, WorldCommand,
};
use sim::World;

const BRITAIN: CountryId = CountryId(0);

/// One week's order. Each kind has its turn, and within a kind another choice every time.
pub fn play(world: &mut World) {
    const KINDS: [fn(&World, usize) -> Vec<WorldCommand>; 8] = [
        negotiate, build, study, modernize, govern, arm, trade, command,
    ];
    let week = (world.state().days_elapsed / 7) as usize;
    let round = week / KINDS.len();
    let mut choices = KINDS[week % KINDS.len()](world, round);
    if !choices.is_empty() {
        let first = round % choices.len();
        choices.rotate_left(first);
    }
    // What the rules do not allow today is no order. The first that they allow is given.
    let _ = choices
        .into_iter()
        .find(|order| world.submit(*order).is_ok());
}

/// Peace first, then whatever was proposed, then pacts and demands.
fn negotiate(world: &World, round: usize) -> Vec<WorldCommand> {
    let (country, state) = (BRITAIN, world.state());
    if let Some(role) = state.diplomacy.role_of(country) {
        let (war, demands) = (role.war, Demands::default());
        if round.is_multiple_of(4) {
            return vec![WorldCommand::Concede { country, war }];
        }
        let offer = WorldCommand::OfferPeace {
            country,
            war,
            demands,
        };
        return vec![WorldCommand::AcceptPeace { country, war }, offer];
    }
    let treaties = &state.diplomacy.treaties;
    let is_asked = |id: &TreatyId| {
        let treaty = &treaties[*id];
        treaty.countries[1] == country && matches!(treaty.phase, TreatyPhase::Proposed { .. })
    };
    let accept = !round.is_multiple_of(3);
    let answers = treaties.ids().filter(is_asked);
    let answers = answers.map(|treaty| WorldCommand::AnswerPact {
        country,
        treaty,
        accept,
    });
    let answers: Vec<_> = answers.collect();
    if !answers.is_empty() {
        return answers;
    }
    let others = state
        .countries
        .treasury
        .ids()
        .filter(|other| *other != country);
    let demands = Demands::new(&[Demand::Reparations]).expect("one demand fits");
    let approaches = others.flat_map(|other| {
        let play = WorldCommand::StartPlay {
            country,
            target: other,
            demands,
        };
        let propose = |pact| WorldCommand::ProposePact {
            country,
            partner: other,
            pact,
        };
        Pact::ALL.map(propose).into_iter().chain([play])
    });
    approaches.collect()
}

fn build(world: &World, _: usize) -> Vec<WorldCommand> {
    let country = BRITAIN;
    let buildings = world.defs().buildings.ids();
    let sites = buildings.flat_map(|building| {
        let nodes = world.state().nodes.owner.ids();
        nodes.map(move |node| WorldCommand::Build {
            country,
            node,
            building,
        })
    });
    sites.collect()
}

fn study(world: &World, _: usize) -> Vec<WorldCommand> {
    let country = BRITAIN;
    let techs = world.defs().techs.ids();
    techs
        .map(|tech| WorldCommand::SetResearch { country, tech })
        .collect()
}

fn modernize(world: &World, _: usize) -> Vec<WorldCommand> {
    let (country, state) = (BRITAIN, world.state());
    let buildings = state.buildings.node.ids();
    let switches = buildings.flat_map(|building| {
        let kind = state.buildings.building_type[building];
        let current = state.buildings.method[building];
        let methods = world.defs().buildings[kind].methods.iter().copied();
        let others = methods.filter(move |method| *method != current);
        others.map(move |method| WorldCommand::SetMethod {
            country,
            building,
            method,
        })
    });
    switches.collect()
}

/// Taxes between nothing and half of all income, every law, and any split of research.
fn govern(world: &World, round: usize) -> Vec<WorldCommand> {
    let country = BRITAIN;
    let permille = (round * 70 % 500) as u16;
    let industry = (round * 130 % 1000) as u16;
    let laws = world.defs().governance.laws.ids();
    let laws = laws.map(|law| WorldCommand::EnactLaw { country, law });
    let shares = WorldCommand::SetResearchShares {
        country,
        industry,
        society: 1000 - industry,
        military: 0,
    };
    let tax = WorldCommand::SetIncomeTax { country, permille };
    laws.chain([tax, shares, tax]).collect()
}

/// A design of each arm, and then units of them at any yard.
fn arm(world: &World, round: usize) -> Vec<WorldCommand> {
    let (country, state) = (BRITAIN, world.state());
    let designs = &state.forces.designs.country;
    let ours: Vec<_> = designs.ids().filter(|id| designs[*id] == country).collect();
    let patterns: [&[(&str, u16)]; 2] = [
        &[
            ("wooden_frigate_hull", 1),
            ("full_sail_rig", 1),
            ("long_32_pounder", 8),
        ],
        &[("line_infantry", 2), ("field_battery", 1)],
    ];
    if let Some(pattern) = patterns.get(ours.len()) {
        let parts = parts(world.defs(), pattern);
        return vec![WorldCommand::SaveDesign { country, parts }];
    }
    let count = 1 + (round % 3) as u16;
    let yards = state.buildings.node.ids();
    let orders = yards.flat_map(|building| {
        let designs = ours.iter().copied();
        designs.map(move |design| WorldCommand::OrderUnits {
            country,
            building,
            design,
            count,
        })
    });
    orders.collect()
}

fn parts(defs: &Defs, pattern: &[(&str, u16)]) -> Parts {
    let part = |(key, count): &(&str, u16)| {
        let component = defs
            .components
            .ids()
            .find(|id| defs.components[*id].key == *key);
        let component = component.expect("the component is in components.ron");
        Part {
            component,
            count: *count,
        }
    };
    let parts: Vec<Part> = pattern.iter().map(part).collect();
    Parts::new(&parts).expect("they are few")
}

/// Tariffs up to 200%, wider links, what they carry first, and colonies.
fn trade(world: &World, round: usize) -> Vec<WorldCommand> {
    let (country, state, defs) = (BRITAIN, world.state(), world.defs());
    let others = state
        .countries
        .treasury
        .ids()
        .filter(|other| *other != country);
    let permille = (round * 270 % 2000) as u16;
    let tariffs = others.flat_map(|partner| {
        let goods = defs.goods.ids();
        goods.map(move |good| WorldCommand::SetTariff {
            country,
            partner,
            good,
            permille,
        })
    });
    let links = defs.scenario.links.ids().flat_map(|link| {
        let node = defs.scenario.links[link].from;
        let priority = LinkPriority::Necessities;
        [
            WorldCommand::UpgradeLink {
                country,
                node,
                link,
            },
            WorldCommand::SetLinkPriority {
                country,
                link,
                priority,
            },
        ]
    });
    let frontiers = state.nodes.owner.ids();
    let claims = frontiers.map(|node| WorldCommand::ClaimFrontier { country, node });
    claims.chain(links).chain(tariffs).collect()
}

/// Missions wherever there is something to fight for, else a change of place.
fn command(world: &World, _: usize) -> Vec<WorldCommand> {
    let (country, state) = (BRITAIN, world.state());
    let formations = &state.forces.formations;
    let ours = formations
        .country
        .ids()
        .filter(|id| formations.country[*id] == country);
    let orders = ours.flat_map(|formation| {
        let fronts = &state.diplomacy.fronts;
        let fronts = fronts
            .ids()
            .filter(|id| fronts[*id].open)
            .map(Mission::Front);
        let lanes = state.links.level.ids().map(Mission::SeaLane);
        let missions = fronts
            .chain(lanes)
            .map(move |mission| WorldCommand::SetMission {
                country,
                formation,
                mission: Some(mission),
            });
        let nodes = state.nodes.owner.ids();
        missions.chain(nodes.map(move |node| WorldCommand::MoveFormation {
            country,
            formation,
            node,
        }))
    });
    orders.collect()
}
