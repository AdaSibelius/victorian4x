//! Link visual encoding for all 6 schematic map lenses.

use defs::{LinkId, Measure};
use egui::Color32;

use super::colors::load_color;
use crate::facts::numbers::rounded;
use crate::facts::Facts;
use crate::selection::{Selection, Subject};
use crate::shell::MapLens;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrokeKind {
    Solid,
    Dashed,
    SeaDashed,
    RailDouble,
}

#[derive(Clone, Debug)]
pub struct LinkVisual {
    pub color: Color32,
    pub width: f32,
    pub style: StrokeKind,
    pub badge: Option<String>,
    pub click_target: Selection,
    pub tooltip_measure: Option<Measure>,
}

/// Evaluate link styling and click target for the active lens.
pub fn link_visual(facts: Facts<'_>, lens: MapLens, link: LinkId) -> LinkVisual {
    let def = &facts.defs.scenario.links[link];
    let mode = &facts.defs.link_modes[def.mode];
    let style = match mode.key.as_str() {
        "rail" => StrokeKind::RailDouble,
        "road" => StrokeKind::Dashed,
        _ if mode.sea => StrokeKind::SeaDashed,
        _ => StrokeKind::Solid,
    };
    let load_measure = Measure::LinkLoad(link);
    let load = facts.value(load_measure).unwrap_or(0.0);
    let surcharge = facts
        .value(Measure::CongestionSurcharge(link))
        .unwrap_or(0.0);

    match lens {
        MapLens::FreightLoad => {
            let clamped = if load.is_finite() {
                load.clamp(0.0, 1.0) as f32
            } else {
                1.0
            };
            LinkVisual {
                color: load_color(load, surcharge),
                width: 1.8 + 3.4 * clamped,
                style,
                badge: (load > 0.005 || surcharge > 0.0).then(|| rounded(load_measure, load)),
                click_target: load_measure.into(),
                tooltip_measure: Some(load_measure),
            }
        }
        MapLens::Military => LinkVisual {
            color: if mode.sea {
                Color32::from_rgb(92, 162, 220)
            } else {
                Color32::from_rgb(76, 86, 100)
            },
            width: if mode.sea { 2.4 } else { 1.4 },
            style,
            badge: None,
            click_target: Subject::Link(link).into(),
            tooltip_measure: Some(Measure::LinkCapacity(link)),
        },
        _ => {
            let base = match mode.key.as_str() {
                "rail" => Color32::from_rgb(220, 178, 92),
                "canal" => Color32::from_rgb(84, 180, 178),
                _ if mode.sea => Color32::from_rgb(82, 134, 198),
                _ => Color32::from_rgb(138, 144, 152),
            };
            let color = if lens == MapLens::Political {
                base
            } else {
                Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), 110)
            };
            let width = match mode.key.as_str() {
                "rail" => 2.8,
                "canal" => 2.2,
                _ if mode.sea => 1.8,
                _ => 1.6,
            };
            LinkVisual {
                color,
                width,
                style,
                badge: None,
                click_target: Subject::Link(link).into(),
                tooltip_measure: Some(load_measure),
            }
        }
    }
}
