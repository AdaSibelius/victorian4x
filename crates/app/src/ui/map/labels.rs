//! Where names and badges go on the map, so that they cover neither each other nor a node.

use egui::{vec2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Vec2};

/// How far a label moves away from its node to find room, in points.
const STEPS: [f32; 4] = [0.0, 14.0, 28.0, 42.0];

/// Space that is taken on the map. What is added first gets the better place.
pub struct Labels {
    taken: Vec<Rect>,
}

pub struct Style {
    pub font: FontId,
    pub text: Color32,
    pub fill: Color32,
}

impl Labels {
    /// `nodes` are the centers and radii of all markers, `covered` is what lies on top of the map.
    pub fn around(nodes: impl Iterator<Item = (Pos2, f32)>, covered: Vec<Rect>) -> Self {
        let marker = |(center, radius): (Pos2, f32)| {
            Rect::from_center_size(center, Vec2::splat(2.0 * radius))
        };
        Self {
            taken: nodes.map(marker).chain(covered).collect(),
        }
    }

    /// Draw a text at the first of `places` that is free, or else where it covers the least.
    /// `places` gives the centers that a label of some size could have.
    pub fn add<P: Iterator<Item = Pos2>>(
        &mut self,
        painter: &Painter,
        text: &str,
        style: Style,
        places: impl FnOnce(Vec2) -> P,
    ) -> Rect {
        let galley = painter.layout_no_wrap(text.to_owned(), style.font, style.text);
        let pad = vec2(5.0, 2.0);
        let size = galley.size() + pad * 2.0;
        let rect = self.place(size, places(size));
        painter.rect_filled(rect, CornerRadius::same(3), style.fill);
        painter.galley(rect.min + pad, galley, style.text);
        rect
    }

    fn place(&mut self, size: Vec2, places: impl Iterator<Item = Pos2>) -> Rect {
        let mut best: Option<(f32, Rect)> = None;
        for center in places {
            let rect = Rect::from_center_size(center, size);
            let covered = self.covered_by(rect);
            if best.is_none_or(|(least, _)| covered < least) {
                best = Some((covered, rect));
            }
            if covered <= 0.0 {
                break;
            }
        }
        let (_, rect) = best.expect("there is always a place to try");
        self.taken.push(rect);
        rect
    }

    fn covered_by(&self, rect: Rect) -> f32 {
        let overlaps = self.taken.iter().map(|taken| taken.intersect(rect));
        let overlaps = overlaps.filter(|overlap| overlap.is_positive());
        overlaps.map(|overlap| overlap.area()).sum()
    }
}

/// Places next to a node for a label of some size: above or below it first, then beside it, and
/// then the same farther away.
pub fn beside_node(node: Pos2, radius: f32, above: bool, size: Vec2) -> impl Iterator<Item = Pos2> {
    let first = if above { -1.0 } else { 1.0 };
    let directions = [
        vec2(0.0, first),
        vec2(0.0, -first),
        vec2(1.0, 0.0),
        vec2(-1.0, 0.0),
        vec2(1.0, first),
        vec2(-1.0, first),
        vec2(1.0, -first),
        vec2(-1.0, -first),
    ];
    let reach = size / 2.0 + Vec2::splat(radius + 2.0);
    let step =
        move |step: f32| directions.map(|direction| node + direction * (reach + Vec2::splat(step)));
    STEPS.into_iter().flat_map(step)
}

#[cfg(test)]
mod tests {
    use egui::pos2;

    use super::*;

    #[test]
    fn crowded_labels_cover_neither_each_other_nor_a_node() {
        // Three nodes as close together as Liverpool, Manchester, and Wigan are.
        let nodes = [pos2(100.0, 100.0), pos2(118.0, 92.0), pos2(108.0, 80.0)];
        let mut labels = Labels::around(nodes.into_iter().map(|node| (node, 8.5)), Vec::new());
        let size = vec2(70.0, 18.0);
        for above in [true, false] {
            for node in nodes {
                labels.place(size, beside_node(node, 8.5, above, size));
            }
        }
        let placed = &labels.taken[nodes.len()..];
        assert_eq!(placed.len(), 6);
        for (index, label) in placed.iter().enumerate() {
            let others = labels.taken.iter().enumerate();
            let mut others = others.filter(|(other, _)| *other != index + nodes.len());
            assert!(others.all(|(_, other)| !other.intersect(*label).is_positive()));
        }
    }

    #[test]
    fn a_label_with_room_stays_right_above_its_node() {
        let node = pos2(50.0, 50.0);
        let mut labels = Labels::around([(node, 10.0)].into_iter(), Vec::new());
        let size = vec2(40.0, 16.0);
        let rect = labels.place(size, beside_node(node, 10.0, true, size));
        assert_eq!(rect.center(), pos2(50.0, 30.0));
    }
}
