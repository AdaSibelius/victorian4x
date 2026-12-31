//! What a frame shows: its texts and colors.

use defs::Command;
use egui::{Color32, Pos2, Rect, Vec2};

use crate::shell::Screen;

#[derive(Default)]
pub struct Drawn {
    pub commands: Vec<Command>,
    /// Space the panels leave for the map.
    pub map: Vec2,
    pub texts: Vec<Text>,
    pub stroke_colors: Vec<Color32>,
    pub fill_colors: Vec<Color32>,
}

#[derive(Clone, Debug)]
pub struct Text {
    pub text: String,
    pub center: Pos2,
    pub color: Color32,
    pub lines: usize,
    /// Whether it ends in "…" for want of space.
    pub is_shortened: bool,
    pub x: egui::Rangef,
    /// What can be seen of it.
    pub area: Rect,
    /// Whether some of it is beyond the left or right edge of where it is drawn.
    pub is_cut_off: bool,
}

impl Drawn {
    /// Take down what a frame has drawn.
    pub fn read(&mut self, shapes: &[egui::epaint::ClippedShape]) {
        for clipped in shapes {
            let mut texts = Vec::new();
            collect_shapes(
                &clipped.shape,
                &mut texts,
                &mut self.stroke_colors,
                &mut self.fill_colors,
            );
            // What is scrolled out of its panel can be neither read nor clicked.
            texts.retain(|text| clipped.clip_rect.contains(text.center));
            let clip = clipped.clip_rect.x_range().expand(0.5);
            for text in &mut texts {
                text.area = text.area.intersect(clipped.clip_rect);
                text.is_cut_off = !clip.contains(text.x.min) || !clip.contains(text.x.max);
            }
            self.texts.extend(texts);
        }
    }

    /// Center of the only text on screen that reads exactly `text`.
    pub fn position(&self, text: &str) -> Pos2 {
        let mut found = self.texts.iter().filter(|shown| shown.text == text);
        let first = found.next().unwrap_or_else(|| panic!("{text:?} is shown"));
        assert!(found.next().is_none(), "{text:?} is shown once");
        first.center
    }

    pub fn shows(&self, text: &str) -> bool {
        self.texts.iter().any(|shown| shown.text == text)
    }

    /// The title of the open screen. The top bar and columns below may read the same.
    pub fn title(&self, screen: Screen) -> &Text {
        let button = self.texts.iter().find(|shown| shown.text == "F1 Cabinet");
        let bar = button.expect("the top bar is there").center.y;
        let titles = self.texts.iter().filter(|shown| {
            let is_below = shown.center.y > bar + 5.0;
            is_below && shown.text == screen.title()
        });
        let first = titles.min_by(|a, b| a.center.y.total_cmp(&b.center.y));
        first.unwrap_or_else(|| panic!("{screen:?} is open"))
    }

    /// How many alerts the button of a screen shows, if any.
    pub fn alerts_on(&self, button: &str) -> Option<usize> {
        let name = self.texts.iter().find(|shown| shown.text == button);
        let name = name.unwrap_or_else(|| panic!("{button:?} is shown"));
        let after = |shown: &&Text| {
            let gap = shown.x.min - name.x.max;
            (shown.center.y - name.center.y).abs() < 3.0 && (0.0..10.0).contains(&gap)
        };
        let count = self.texts.iter().find(after)?;
        Some(count.text.parse().expect("a number of alerts"))
    }

    pub fn has_stroke(&self, color: Color32) -> bool {
        self.stroke_colors.contains(&color)
    }

    pub fn count_fill(&self, color: Color32) -> usize {
        self.fill_colors
            .iter()
            .filter(|fill| **fill == color)
            .count()
    }
}

fn collect_shapes(
    shape: &egui::Shape,
    texts: &mut Vec<Text>,
    strokes: &mut Vec<Color32>,
    fills: &mut Vec<Color32>,
) {
    match shape {
        egui::Shape::Text(text) => {
            let color = text.override_text_color.or_else(|| {
                let sections = &text.galley.job.sections;
                let color = sections.first().map(|section| section.format.color);
                color.filter(|color| *color != Color32::PLACEHOLDER)
            });
            // Without the space that a line leaves free for what stands before it.
            let is_blank = text.galley.text().trim().is_empty();
            let ink = if is_blank {
                text.galley.rect
            } else {
                text.galley.mesh_bounds
            };
            let ink = ink.translate(text.pos.to_vec2());
            texts.push(Text {
                text: text.galley.text().to_owned(),
                center: text.pos + text.galley.rect.center().to_vec2(),
                color: color.unwrap_or(text.fallback_color),
                lines: text.galley.rows.len(),
                x: ink.x_range(),
                area: ink,
                is_shortened: text.galley.elided,
                is_cut_off: false,
            });
        }
        egui::Shape::Circle(circle) => {
            strokes.push(circle.stroke.color);
            fills.push(circle.fill);
        }
        egui::Shape::Path(path) => {
            if let egui::epaint::ColorMode::Solid(color) = path.stroke.color {
                strokes.push(color);
            }
            fills.push(path.fill);
        }
        egui::Shape::Rect(rect) => {
            strokes.push(rect.stroke.color);
            fills.push(rect.fill);
        }
        egui::Shape::Vec(shapes) => {
            for shape in shapes {
                collect_shapes(shape, texts, strokes, fills);
            }
        }
        _ => {}
    }
}
