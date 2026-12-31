//! What a frame shows: its texts and colors.

use defs::Command;
use egui::{Color32, Pos2, Vec2};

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
            texts.push(Text {
                text: text.galley.text().to_owned(),
                center: text.pos + text.galley.rect.center().to_vec2(),
                color: color.unwrap_or(text.fallback_color),
                lines: text.galley.rows.len(),
                x: text.galley.rect.translate(text.pos.to_vec2()).x_range(),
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
