//! What commands about laws, research, and colonies require.

use defs::{CountryId, Defs, LawId, NodeId, TechId};

use super::{known_country, knows, share, CommandRejection};
use crate::economy;
use crate::government::{allows_colonies, Limits};
use crate::state::State;

type Checked = Result<(), CommandRejection>;

pub(super) fn research(state: &State, defs: &Defs, country: CountryId, tech: TechId) -> Checked {
    known_country(defs, country)?;
    let def = defs.techs.get(tech).ok_or(CommandRejection::UnknownTech)?;
    let known = &state.countries.techs[country];
    if known.contains(&tech) {
        return Err(CommandRejection::AlreadyKnown);
    }
    match def.requires.iter().find(|id| !known.contains(id)) {
        Some(missing) => Err(CommandRejection::MissingPrerequisite(*missing)),
        None => Ok(()),
    }
}

pub(super) fn shares(defs: &Defs, country: CountryId, permille: [u16; 3]) -> Checked {
    known_country(defs, country)?;
    if permille.map(u32::from).iter().sum::<u32>() != 1000 {
        return Err(CommandRejection::SharesDoNotAddUp);
    }
    Ok(())
}

pub(super) fn lawful(limits: Limits, permille: u16) -> Checked {
    if limits.allow(share(permille)) {
        Ok(())
    } else {
        Err(CommandRejection::AgainstTheLaw)
    }
}

pub(super) fn law(state: &State, defs: &Defs, country: CountryId, law: LawId) -> Checked {
    known_country(defs, country)?;
    let laws = &defs.governance.laws;
    let def = laws.get(law).ok_or(CommandRejection::UnknownLaw)?;
    if state.countries.laws[country].each().contains(&law) {
        return Err(CommandRejection::LawInForce);
    }
    if def.effect.is_bondage() {
        return Err(CommandRejection::BringsBackBondage);
    }
    knows(state, country, def.unlocked_by)
}

pub(super) fn claim(state: &State, defs: &Defs, country: CountryId, node: NodeId) -> Checked {
    known_country(defs, country)?;
    let owner = state.nodes.owner.get(node);
    if owner.ok_or(CommandRejection::UnknownNode)?.is_some() {
        return Err(CommandRejection::NotAFrontier);
    }
    if state.nodes.colony[node].is_some() {
        return Err(CommandRejection::AlreadyClaimed);
    }
    if !allows_colonies(defs, state.countries.laws[country]) {
        return Err(CommandRejection::ColoniesForbidden);
    }
    if !economy::connects(defs, state, country, node) {
        return Err(CommandRejection::OutOfReach);
    }
    Ok(())
}

pub(super) fn abandon(state: &State, defs: &Defs, country: CountryId, node: NodeId) -> Checked {
    known_country(defs, country)?;
    let colony = state.nodes.colony.get(node);
    match colony.ok_or(CommandRejection::UnknownNode)? {
        Some(colony) if colony.country == country => Ok(()),
        _ => Err(CommandRejection::NoColony),
    }
}
