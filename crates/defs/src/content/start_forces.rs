//! Checks and links the fleets and armies of the first day.

use super::check::{Entry, Keys};
use super::error::DefsError;
use super::scenario::{Control, RawForce, Scenario, StartForce};
use super::start::Refs;
use crate::{Arm, NodeId, Part, Parts};

/// `scenario` holds everything else already.
pub(super) fn force(
    at: Entry,
    raw: RawForce,
    nodes: &Keys<NodeId>,
    scenario: &Scenario,
    refs: &Refs,
) -> Result<StartForce, DefsError> {
    at.positive("count", raw.count.into())?;
    let node = at.id("node", nodes, &raw.node)?;
    let Control::Country(country) = scenario.nodes[node].control else {
        return Err(DefsError::NobodyThere { site: at.site() });
    };
    let parts = raw.parts.iter().map(|(key, count)| {
        let component = at.id("parts", refs.components, key)?;
        let def = &refs.component_defs[component];
        let known = &scenario.countries[country].techs;
        match def.unlocked_by.filter(|tech| !known.contains(tech)) {
            Some(tech) => Err(DefsError::UnknownTech {
                site: at.site(),
                component: key.clone(),
                tech: refs.tech_defs[tech].key.clone(),
            }),
            None => Ok(Part {
                component,
                count: *count,
            }),
        }
    });
    let parts = parts.collect::<Result<Vec<_>, _>>()?;
    at.not_below("parts", Parts::MOST as f64, parts.len() as f64)?;
    let parts = Parts::new(&parts).expect("not more than the most");
    let unsound = |flaw| DefsError::UnsoundDesign {
        site: at.site(),
        flaw,
    };
    let arm = parts.check(refs.component_defs).map_err(unsound)?;
    let by_sea = scenario
        .links
        .iter()
        .any(|link| refs.link_mode_defs[link.mode].sea && [link.from, link.to].contains(&node));
    if arm == Arm::Ships && !by_sea {
        return Err(DefsError::NoSeaLane { site: at.site() });
    }
    Ok(StartForce {
        node,
        parts,
        count: raw.count,
    })
}
