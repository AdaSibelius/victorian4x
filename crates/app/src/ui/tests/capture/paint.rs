//! Turns what egui wants drawn into pixels, as its shaders do. Works on machines without a GPU.

use egui::epaint::{ClippedPrimitive, ImageData, Primitive, Vertex};
use egui::{pos2, Color32, ColorImage, Pos2, Rect, TextureId, TexturesDelta};

/// Red, green, blue, and opacity from 0 to 255, multiplied by the opacity.
type Rgba = [f32; 4];

/// Bring the one texture of the shell up to date, which holds its letters.
pub fn update(atlas: &mut ColorImage, delta: TexturesDelta) {
    for (id, change) in delta.set {
        assert_eq!(id, TextureId::default(), "the shell has no other textures");
        let ImageData::Color(new) = change.image;
        let Some([left, top]) = change.pos else {
            *atlas = ColorImage::clone(&new);
            continue;
        };
        for (row, pixels) in new.pixels.chunks_exact(new.size[0]).enumerate() {
            let start = (top + row) * atlas.size[0] + left;
            atlas.pixels[start..start + pixels.len()].copy_from_slice(pixels);
        }
    }
}

/// A picture of `size` pixels, one for each point.
pub fn paint(size: [usize; 2], atlas: &ColorImage, shapes: &[ClippedPrimitive]) -> ColorImage {
    let mut canvas = vec![[0.0, 0.0, 0.0, 255.0]; size[0] * size[1]];
    let window = Rect::from_min_size(Pos2::ZERO, egui::vec2(size[0] as f32, size[1] as f32));
    for ClippedPrimitive {
        clip_rect,
        primitive,
    } in shapes
    {
        let Primitive::Mesh(mesh) = primitive else {
            panic!("the shell draws nothing past egui");
        };
        let clip = clip_rect.intersect(window);
        for corners in mesh.indices.as_chunks::<3>().0 {
            let corners = corners.map(|corner| mesh.vertices[corner as usize]);
            triangle(&mut canvas, size[0], clip, atlas, corners);
        }
    }
    let pixels = canvas.iter().map(|rgba| {
        let [r, g, b, _] = rgba.map(|part| part.round().clamp(0.0, 255.0) as u8);
        Color32::from_rgb(r, g, b)
    });
    ColorImage::new(size, pixels.collect())
}

fn triangle(
    canvas: &mut [Rgba],
    width: usize,
    clip: Rect,
    atlas: &ColorImage,
    mut corners: [Vertex; 3],
) {
    let area = side_of([corners[0].pos, corners[1].pos], corners[2].pos);
    if area < 0.0 {
        corners.swap(1, 2);
    }
    let bounds = Rect::from_points(&corners.map(|corner| corner.pos)).intersect(clip);
    if area == 0.0 || !bounds.is_positive() {
        return;
    }
    // Most of the window has one color, which is worth mixing only once.
    let is_plain = corners
        .iter()
        .all(|corner| (corner.uv, corner.color) == (corners[0].uv, corners[0].color));
    let plain = is_plain.then(|| color(&corners, [1.0, 0.0, 0.0], atlas));
    // Pixels count by their centers.
    let centers = |from: f32, to: f32| (from - 0.5).ceil() as usize..(to - 0.5).ceil() as usize;
    for y in centers(bounds.top(), bounds.bottom()) {
        for x in centers(bounds.left(), bounds.right()) {
            let center = pos2(x as f32 + 0.5, y as f32 + 0.5);
            let Some(shares) = shares(&corners, center) else {
                continue;
            };
            let color = plain.unwrap_or_else(|| color(&corners, shares, atlas));
            for (below, above) in canvas[y * width + x].iter_mut().zip(color) {
                *below = above + *below * (1.0 - color[3] / 255.0);
            }
        }
    }
}

/// Where each corner counts as much as `shares` says.
fn color(corners: &[Vertex; 3], shares: [f32; 3], atlas: &ColorImage) -> Rgba {
    let mix = |part: &dyn Fn(&Vertex) -> f32| -> f32 {
        let parts = corners.iter().zip(shares);
        parts.map(|(corner, share)| share * part(corner)).sum()
    };
    let texel = sample(
        atlas,
        mix(&|corner| corner.uv.x),
        mix(&|corner| corner.uv.y),
    );
    std::array::from_fn(|channel| {
        let tint = mix(&|corner| f32::from(corner.color.to_array()[channel]));
        tint * texel[channel] / 255.0
    })
}

/// Above 0 on one side of the line through both points, below on the other. Twice the area of the
/// triangle that they form.
fn side_of(line: [Pos2; 2], point: Pos2) -> f32 {
    let (along, to) = (line[1] - line[0], point - line[0]);
    along.x * to.y - along.y * to.x
}

/// How much each corner counts at `point`, or `None` outside. Of two triangles with a common edge
/// only one has the points on it, or else see-through colors would show a seam there.
fn shares(corners: &[Vertex; 3], point: Pos2) -> Option<[f32; 3]> {
    let mut shares = [0.0; 3];
    for (corner, share) in shares.iter_mut().enumerate() {
        let edge = [1, 2].map(|ahead| corners[(corner + ahead) % 3].pos);
        *share = side_of(edge, point);
        let is_top_or_left =
            edge[1].y < edge[0].y || (edge[1].y == edge[0].y && edge[1].x > edge[0].x);
        if *share < 0.0 || (*share == 0.0 && !is_top_or_left) {
            return None;
        }
    }
    let all: f32 = shares.iter().sum();
    Some(shares.map(|share| share / all))
}

/// The texture between the four pixels around a place from 0 to 1.
fn sample(atlas: &ColorImage, u: f32, v: f32) -> Rgba {
    let [width, height] = atlas.size;
    let (x, y) = (u * width as f32 - 0.5, v * height as f32 - 0.5);
    let pixel = |x: f32, y: f32| {
        let column = x.clamp(0.0, width as f32 - 1.0) as usize;
        let row = y.clamp(0.0, height as f32 - 1.0) as usize;
        atlas.pixels[row * width + column].to_array().map(f32::from)
    };
    let (left, top) = (x.floor(), y.floor());
    let around = [
        (pixel(left, top), (left + 1.0 - x) * (top + 1.0 - y)),
        (pixel(left + 1.0, top), (x - left) * (top + 1.0 - y)),
        (pixel(left, top + 1.0), (left + 1.0 - x) * (y - top)),
        (pixel(left + 1.0, top + 1.0), (x - left) * (y - top)),
    ];
    std::array::from_fn(|channel| {
        around
            .iter()
            .map(|(rgba, share)| rgba[channel] * share)
            .sum()
    })
}
