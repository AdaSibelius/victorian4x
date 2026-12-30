//! Names of nodes and countries, and the badges of a lens, on top of the drawn network.

use defs::CountryId;
use egui::{Color32, FontId, Painter, Pos2};

use super::colors::country_color;
use super::draw::node_radius_lod;
use super::geometry::eval_quad;
use super::labels::{beside_node, Labels, Style};
use super::legend;
use super::lenses::{LinkVisual, NodeVisual};
use super::spatial::Lod;
use crate::facts::Facts;

pub struct DrawnNode<'a> {
    pub name: &'a str,
    pub at: Pos2,
    pub visual: NodeVisual,
    pub priority: u8,
}

pub struct DrawnLink {
    pub curve: [Pos2; 3],
    pub visual: LinkVisual,
}

/// Names of nodes come first, because everything else says something about them.
pub fn annotate(
    painter: &Painter,
    facts: Facts<'_>,
    rect: egui::Rect,
    nodes: &[DrawnNode<'_>],
    links: &[DrawnLink],
    countries: Vec<(CountryId, Pos2)>,
    lod: Lod,
) {
    let large_map = facts.defs.scenario.nodes.len() > 200;
    let markers = nodes
        .iter()
        .map(|node| (node.at, node_radius_lod(&node.visual, lod)));
    let mut labels = Labels::around(rect, markers, legend::overlays(painter.ctx()));

    let mut ordered: Vec<&DrawnNode<'_>> = nodes.iter().collect();
    if large_map {
        ordered.sort_by_key(|node| (!node.visual.is_capital, node.priority));
    }
    let limit = if large_map {
        lod.max_labels()
    } else {
        usize::MAX
    };
    let mut placed = 0usize;
    let mut tried = 0usize;
    for node in &ordered {
        if placed >= limit || (large_map && tried >= limit * 2) {
            break;
        }
        if large_map && !rect.contains(node.at) {
            continue;
        }
        tried += 1;
        let radius = node_radius_lod(&node.visual, lod);
        let style = Style {
            font: FontId::proportional(12.5),
            text: Color32::from_rgb(236, 241, 248),
            fill: Color32::from_rgba_unmultiplied(15, 19, 26, 215),
        };
        if large_map {
            if labels.add_if_free(painter, node.name, style, |size| {
                beside_node(node.at, radius, true, size).take(16)
            }) {
                placed += 1;
            }
        } else {
            labels.add(painter, node.name, style, |size| {
                beside_node(node.at, radius, true, size)
            });
            placed += 1;
        }
    }

    if !large_map || lod == Lod::Local {
        let mut badge_count = 0usize;
        let mut badge_tries = 0usize;
        for node in &ordered {
            if large_map && (badge_count >= 36 || badge_tries >= 60) {
                break;
            }
            if large_map && !rect.contains(node.at) {
                continue;
            }
            let radius = node_radius_lod(&node.visual, lod);
            if let Some(badge) = &node.visual.badge {
                badge_tries += 1;
                let style = badge_style(Color32::from_rgba_unmultiplied(20, 25, 34, 225));
                if large_map {
                    if labels.add_if_free(painter, badge, style, |size| {
                        beside_node(node.at, radius, false, size).take(16)
                    }) {
                        badge_count += 1;
                    }
                } else {
                    labels.add(painter, badge, style, |size| {
                        beside_node(node.at, radius, false, size)
                    });
                }
            }
        }
        let mut link_tries = 0usize;
        for link in links {
            if large_map && (badge_count >= 52 || link_tries >= 48) {
                break;
            }
            if let Some(badge) = &link.visual.badge {
                let place = eval_quad(
                    link.curve[0],
                    link.curve[1],
                    link.curve[2],
                    link.visual.badge_at,
                );
                if large_map && !rect.contains(place) {
                    continue;
                }
                link_tries += 1;
                let style = badge_style(Color32::from_rgba_unmultiplied(16, 20, 28, 220));
                if large_map {
                    if labels.add_if_free(painter, badge, style, |size| {
                        std::iter::once(place).chain(beside_node(place, 0.0, true, size).take(8))
                    }) {
                        badge_count += 1;
                    }
                } else {
                    labels.add(painter, badge, style, |size| {
                        std::iter::once(place).chain(beside_node(place, 0.0, true, size))
                    });
                }
            }
        }
    }

    let country_limit = if large_map { 28 } else { usize::MAX };
    for (shown, (country, center)) in countries.into_iter().enumerate() {
        if shown >= country_limit {
            break;
        }
        if large_map && !rect.contains(center) {
            continue;
        }
        let color = country_color(Some(country));
        let style = Style {
            font: FontId::proportional(13.0),
            text: Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 150),
            fill: Color32::TRANSPARENT,
        };
        let name = facts.country(country).to_uppercase();
        if large_map {
            labels.add_if_free(painter, &name, style, |size| {
                std::iter::once(center).chain(beside_node(center, 0.0, true, size).take(8))
            });
        } else {
            labels.add(painter, &name, style, |size| {
                std::iter::once(center).chain(beside_node(center, 0.0, true, size))
            });
        }
    }
}

fn badge_style(fill: Color32) -> Style {
    Style {
        font: FontId::monospace(10.5),
        text: Color32::from_rgb(234, 240, 248),
        fill,
    }
}
