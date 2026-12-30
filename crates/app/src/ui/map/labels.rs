//! Where names and badges go on the map, so that they cover neither each other nor a node.

use std::collections::BTreeMap;

use egui::{vec2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Vec2};

/// How far a label moves away from its node to find room, in points.
const STEPS: [f32; 4] = [0.0, 14.0, 28.0, 42.0];
const CELL: f32 = 64.0;

/// Space that is taken on the map. What is added first gets the better place.
pub struct Labels {
    /// What lies outside of it is cut off.
    map: Rect,
    taken: Vec<Rect>,
    grid: BTreeMap<(i32, i32), Vec<usize>>,
}

pub struct Style {
    pub font: FontId,
    pub text: Color32,
    pub fill: Color32,
}

impl Labels {
    /// `nodes` are the centers and radii of all markers, `covered` is what lies on top of the map.
    pub fn around(map: Rect, nodes: impl Iterator<Item = (Pos2, f32)>, covered: Vec<Rect>) -> Self {
        let mut labels = Self {
            map,
            taken: Vec::new(),
            grid: BTreeMap::new(),
        };
        for (center, radius) in nodes {
            labels.insert(Rect::from_center_size(center, Vec2::splat(2.0 * radius)));
        }
        for rect in covered {
            labels.insert(rect);
        }
        labels
    }

    /// Draw a text at the first of `places` that is free and on the map, or else where the least of
    /// anything is hidden.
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

    /// Draw a text only if a completely free spot exists among `places`.
    pub fn add_if_free<P: Iterator<Item = Pos2>>(
        &mut self,
        painter: &Painter,
        text: &str,
        style: Style,
        places: impl FnOnce(Vec2) -> P,
    ) -> bool {
        let galley = painter.layout_no_wrap(text.to_owned(), style.font, style.text);
        let pad = vec2(5.0, 2.0);
        let size = galley.size() + pad * 2.0;
        for center in places(size) {
            let rect = Rect::from_center_size(center, size);
            if !self.overlaps_any(rect) {
                self.insert(rect);
                painter.rect_filled(rect, CornerRadius::same(3), style.fill);
                painter.galley(rect.min + pad, galley, style.text);
                return true;
            }
        }
        false
    }

    fn insert(&mut self, rect: Rect) {
        let idx = self.taken.len();
        self.taken.push(rect);
        let (x0, x1, y0, y1) = cell_bounds(rect);
        for gx in x0..=x1 {
            for gy in y0..=y1 {
                self.grid.entry((gx, gy)).or_default().push(idx);
            }
        }
    }

    fn place(&mut self, size: Vec2, places: impl Iterator<Item = Pos2>) -> Rect {
        let mut best: Option<(f32, Rect)> = None;
        for center in places {
            let rect = Rect::from_center_size(center, size);
            let covered = self.covered_by(rect) + self.cut_off(rect);
            if best.is_none_or(|(least, _)| covered < least) {
                best = Some((covered, rect));
            }
            if covered <= 0.0 {
                break;
            }
        }
        let (_, rect) = best.expect("there is always a place to try");
        self.insert(rect);
        rect
    }

    fn overlaps_any(&self, rect: Rect) -> bool {
        let (x0, x1, y0, y1) = cell_bounds(rect);
        for gx in x0..=x1 {
            for gy in y0..=y1 {
                let Some(bucket) = self.grid.get(&(gx, gy)) else {
                    continue;
                };
                for &idx in bucket {
                    if self.taken[idx].intersect(rect).is_positive() {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// The area of it that is not on the map.
    fn cut_off(&self, rect: Rect) -> f32 {
        let shown = self.map.intersect(rect);
        if shown.is_positive() {
            rect.area() - shown.area()
        } else {
            rect.area()
        }
    }

    fn covered_by(&self, rect: Rect) -> f32 {
        let (x0, x1, y0, y1) = cell_bounds(rect);
        let mut area = 0.0;
        let mut seen = Vec::new();
        for gx in x0..=x1 {
            for gy in y0..=y1 {
                let Some(bucket) = self.grid.get(&(gx, gy)) else {
                    continue;
                };
                for &idx in bucket {
                    if seen.contains(&idx) {
                        continue;
                    }
                    seen.push(idx);
                    let overlap = self.taken[idx].intersect(rect);
                    if overlap.is_positive() {
                        area += overlap.area();
                    }
                }
            }
        }
        area
    }
}

fn cell_bounds(rect: Rect) -> (i32, i32, i32, i32) {
    (
        (rect.min.x / CELL).floor() as i32,
        (rect.max.x / CELL).floor() as i32,
        (rect.min.y / CELL).floor() as i32,
        (rect.max.y / CELL).floor() as i32,
    )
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
        let mut labels = Labels::around(
            Rect::EVERYTHING,
            nodes.into_iter().map(|node| (node, 8.5)),
            Vec::new(),
        );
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
        let mut labels = Labels::around(Rect::EVERYTHING, [(node, 10.0)].into_iter(), Vec::new());
        let size = vec2(40.0, 16.0);
        let rect = labels.place(size, beside_node(node, 10.0, true, size));
        assert_eq!(rect.center(), pos2(50.0, 30.0));
    }
}
