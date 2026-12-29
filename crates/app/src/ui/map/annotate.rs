//! Names of nodes and countries, and the badges of a lens, on top of the drawn network.

use defs::CountryId;
use egui::{Color32, FontId, Painter, Pos2};

use super::colors::country_color;
use super::draw::node_radius;
use super::geometry::eval_quad;
use super::labels::{beside_node, Labels, Style};
use super::legend;
use super::lenses::{LinkVisual, NodeVisual};
use crate::facts::Facts;

pub struct DrawnNode<'a> {
    pub name: &'a str,
    pub at: Pos2,
    pub visual: NodeVisual,
}

pub struct DrawnLink {
    pub curve: [Pos2; 3],
    pub visual: LinkVisual,
}

/// Names of nodes come first, because everything else says something about them.
pub fn annotate(
    painter: &Painter,
    facts: Facts<'_>,
    nodes: &[DrawnNode<'_>],
    links: &[DrawnLink],
    countries: Vec<(CountryId, Pos2)>,
) {
    let markers = nodes
        .iter()
        .map(|node| (node.at, node_radius(&node.visual)));
    let mut labels = Labels::around(markers, legend::overlays(painter.ctx()));
    for node in nodes {
        let radius = node_radius(&node.visual);
        let style = Style {
            font: FontId::proportional(12.5),
            text: Color32::from_rgb(236, 241, 248),
            fill: Color32::from_rgba_unmultiplied(15, 19, 26, 215),
        };
        labels.add(painter, node.name, style, |size| {
            beside_node(node.at, radius, true, size)
        });
    }
    for node in nodes {
        let radius = node_radius(&node.visual);
        if let Some(badge) = &node.visual.badge {
            let style = badge_style(Color32::from_rgba_unmultiplied(20, 25, 34, 225));
            labels.add(painter, badge, style, |size| {
                beside_node(node.at, radius, false, size)
            });
        }
    }
    for link in links {
        if let Some(badge) = &link.visual.badge {
            let style = badge_style(Color32::from_rgba_unmultiplied(16, 20, 28, 220));
            let place = eval_quad(
                link.curve[0],
                link.curve[1],
                link.curve[2],
                link.visual.badge_at,
            );
            labels.add(painter, badge, style, |size| {
                std::iter::once(place).chain(beside_node(place, 0.0, true, size))
            });
        }
    }
    for (country, center) in countries {
        let color = country_color(Some(country));
        let style = Style {
            font: FontId::proportional(13.0),
            text: Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 150),
            fill: Color32::TRANSPARENT,
        };
        let name = facts.country(country).to_uppercase();
        labels.add(painter, &name, style, |size| {
            std::iter::once(center).chain(beside_node(center, 0.0, true, size))
        });
    }
}

fn badge_style(fill: Color32) -> Style {
    Style {
        font: FontId::monospace(10.5),
        text: Color32::from_rgb(234, 240, 248),
        fill,
    }
}
