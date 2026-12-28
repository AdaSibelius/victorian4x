//! Unsaved F9 ship/army designer draft and client-side flaw checks.

use std::collections::BTreeSet;

use defs::{
    Arm, BuildingId, ComponentId, ComponentKind, Defs, DesignId, DesignStat, Part, Parts, TechId,
};
use sim::{explain_design, DesignFlaw};

use crate::facts::Facts;

/// Why the current draft cannot be saved yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftIssue {
    Flaw(DesignFlaw),
    MissingTech(ComponentId, TechId),
}

impl DraftIssue {
    /// Plain-word explanation of a typed design flaw or locked component.
    pub fn describe(self, facts: Facts<'_>) -> String {
        match self {
            Self::Flaw(flaw) => match flaw {
                DesignFlaw::UnknownComponent => "Select valid components.".to_owned(),
                DesignFlaw::NoParts => "Add at least one component to the design.".to_owned(),
                DesignFlaw::ZeroCount => {
                    "Every listed component needs a count of at least 1.".to_owned()
                }
                DesignFlaw::ListedTwice => "A component cannot be listed twice.".to_owned(),
                DesignFlaw::MixedArms => "Ships and armies cannot share components.".to_owned(),
                DesignFlaw::NotOneHull => "A ship class needs exactly one hull.".to_owned(),
                DesignFlaw::NoEngine => "A ship class needs an engine or sail rig.".to_owned(),
                DesignFlaw::NoBunker => "A coal-burning engine needs a coal bunker.".to_owned(),
                DesignFlaw::Overloaded => "Component tonnage exceeds the hull capacity.".to_owned(),
            },
            Self::MissingTech(component, tech) => format!(
                "{} requires researching {}.",
                facts.defs.components[component].name, facts.defs.techs[tech].name
            ),
        }
    }
}

/// UI-only draft state for the F9 Designs & Forces screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DesignerDraft {
    pub arm: Arm,
    pub parts: Vec<Part>,
    pub order_yard: Option<BuildingId>,
    pub order_design: Option<DesignId>,
    pub order_count: u16,
}

impl Default for DesignerDraft {
    fn default() -> Self {
        Self {
            arm: Arm::Ships,
            parts: Vec::new(),
            order_yard: None,
            order_design: None,
            order_count: 1,
        }
    }
}

impl DesignerDraft {
    pub fn set_arm(&mut self, arm: Arm) {
        if self.arm != arm {
            self.arm = arm;
            self.parts.clear();
        }
    }

    pub fn clear(&mut self) {
        self.parts.clear();
    }

    pub fn load_from(&mut self, defs: &Defs, parts: Parts) {
        self.parts = parts.iter().collect();
        if let Some(first) = self.parts.first() {
            self.arm = defs.components[first.component].kind.arm();
        }
    }

    pub fn count_of(&self, component: ComponentId) -> u16 {
        self.parts
            .iter()
            .find(|p| p.component == component)
            .map_or(0, |p| p.count)
    }

    pub fn set_count(&mut self, defs: &Defs, component: ComponentId, count: u16) {
        if count == 0 {
            self.parts.retain(|p| p.component != component);
            return;
        }
        let is_hull = matches!(defs.components[component].kind, ComponentKind::Hull { .. });
        if is_hull {
            self.parts.retain(|p| {
                !matches!(
                    defs.components[p.component].kind,
                    ComponentKind::Hull { .. }
                )
            });
        }
        if let Some(existing) = self.parts.iter_mut().find(|p| p.component == component) {
            existing.count = if is_hull { 1 } else { count };
        } else if self.parts.len() < Parts::MOST {
            self.parts.push(Part {
                component,
                count: if is_hull { 1 } else { count },
            });
        }
    }

    pub fn to_parts(&self) -> Parts {
        Parts::new(&self.parts).unwrap_or_default()
    }

    /// Hull capacity in tons if a hull is selected.
    pub fn hull_capacity(&self, defs: &Defs) -> Option<f64> {
        self.parts
            .iter()
            .find_map(|p| match defs.components[p.component].kind {
                ComponentKind::Hull { capacity } => Some(capacity),
                _ => None,
            })
    }

    /// Check the draft using the same rules as `sim` (ADR-033), returning typed flaws.
    pub fn validate(&self, facts: Facts<'_>) -> Result<Arm, DraftIssue> {
        let defs = facts.defs;
        let parts = self.to_parts();
        let mut arms = None;
        let (mut seen, mut hulls, mut capacity) = (BTreeSet::new(), 0_u32, 0.0);
        let (mut engine, mut burns, mut bunker) = (false, false, false);
        for part in parts.iter() {
            let def = defs
                .components
                .get(part.component)
                .ok_or(DraftIssue::Flaw(DesignFlaw::UnknownComponent))?;
            if part.count == 0 {
                return Err(DraftIssue::Flaw(DesignFlaw::ZeroCount));
            }
            if !seen.insert(part.component) {
                return Err(DraftIssue::Flaw(DesignFlaw::ListedTwice));
            }
            if *arms.get_or_insert(def.kind.arm()) != def.kind.arm() {
                return Err(DraftIssue::Flaw(DesignFlaw::MixedArms));
            }
            match def.kind {
                ComponentKind::Hull { capacity: tons } => {
                    hulls += u32::from(part.count);
                    capacity = tons;
                }
                ComponentKind::Engine {
                    coal_tons_per_day, ..
                } => {
                    engine = true;
                    burns |= coal_tons_per_day > 0.0;
                }
                ComponentKind::Bunker { .. } => bunker = true,
                _ => {}
            }
        }
        let arm = arms.ok_or(DraftIssue::Flaw(DesignFlaw::NoParts))?;
        if arm == Arm::Ships {
            if hulls != 1 {
                return Err(DraftIssue::Flaw(DesignFlaw::NotOneHull));
            }
            if !engine {
                return Err(DraftIssue::Flaw(DesignFlaw::NoEngine));
            }
            if burns && !bunker {
                return Err(DraftIssue::Flaw(DesignFlaw::NoBunker));
            }
            if explain_design(defs, &parts, DesignStat::Load, None) > capacity {
                return Err(DraftIssue::Flaw(DesignFlaw::Overloaded));
            }
        }
        for part in parts.iter() {
            if let Some(tech) = facts.missing_component_tech(part.component) {
                return Err(DraftIssue::MissingTech(part.component, tech));
            }
        }
        Ok(arm)
    }
}
