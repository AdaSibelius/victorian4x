//! Random maps of the shipped nodes, and random borders on them.

use std::path::Path;

use defs::{CountryId, Defs, Demands, LinkDef, NodeId, Pact, TreatyPhase, TreatyTerms, WarPhase};
use rand_chacha::rand_core::Rng;
use rand_chacha::ChaCha8Rng;

use super::{GOOD, LINKS};
use crate::state::{Side, State, Treaty, War};

pub(super) fn below(dice: &mut ChaCha8Rng, end: usize) -> usize {
    (dice.next_u64() % end as u64) as usize
}

/// The shipped nodes, joined at random over land.
pub(super) fn random_defs(dice: &mut ChaCha8Rng) -> Defs {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/north_atlantic");
    let mut defs = defs::load_defs(&data).expect("data/ is valid");
    let land = defs
        .link_modes
        .ids()
        .find(|mode| !defs.link_modes[*mode].sea);
    let nodes = defs.scenario.nodes.len();
    let link = |_| {
        let from = below(dice, nodes);
        LinkDef {
            from: NodeId(from as u32),
            to: NodeId(((from + 1 + below(dice, nodes - 1)) % nodes) as u32),
            mode: land.expect("there are railways"),
            distance_km: 10.0 + below(dice, 200) as f64,
            level: 1 + below(dice, 3) as u32,
        }
    };
    defs.scenario.links = (0..LINKS).map(link).collect();
    defs
}

/// New owners for all nodes, a war, and a country that lets the goods of another one through.
pub(super) fn shuffle_borders(state: &mut State, dice: &mut ChaCha8Rng, tariffs: bool) {
    let countries = state.countries.treasury.len();
    for owner in &mut *state.nodes.owner {
        let party = below(dice, countries + 1);
        *owner = (party < countries).then_some(CountryId(party as u16));
    }
    let first = below(dice, countries);
    let [a, b, c] = [0, 1, 2].map(|next| CountryId(((first + next) % countries) as u16));
    state.diplomacy.treaties.push(Treaty {
        terms: TreatyTerms::Pact(Pact::Transit),
        countries: [a, b],
        phase: TreatyPhase::InForce { until: None },
    });
    if below(dice, 2) == 0 {
        let side = |country| Side {
            members: vec![country],
            losses: 0.0,
            trade_stopped: 0.0,
            offer: None,
        };
        state.diplomacy.wars.push(War {
            sides: [side(b), side(c)],
            demands: Demands::default(),
            phase: WarPhase::Fought { since: 0 },
        });
    }
    for importer in &mut *state.countries.tariffs {
        for rates in &mut **importer {
            rates[GOOD] = if tariffs {
                below(dice, 50) as f64 / 100.0
            } else {
                0.0
            };
        }
    }
}
