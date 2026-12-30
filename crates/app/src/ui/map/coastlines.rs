//! Vector Earth coastlines and landmass fill decoded from embedded Natural Earth 110m geometry.

use std::sync::LazyLock;

use egui::epaint::{Mesh, Vertex};
use egui::{pos2, Color32, Painter, Pos2, Rect, Shape, Stroke};

use super::spatial::MapIndex;
use crate::shell::MapCamera;

const COASTLINES_BIN: &[u8] = include_bytes!("coastlines.bin");
const LAND_FILL: Color32 = Color32::from_rgb(26, 33, 44);
const COAST_STROKE: Color32 = Color32::from_rgb(56, 70, 90);
const WHITE_UV: Pos2 = pos2(0.0, 0.0);

struct Poly {
    bbox: [f32; 4],
    verts: Vec<[f32; 2]>,
    tris: Vec<[u16; 3]>,
}

struct Coastlines {
    land: Vec<Poly>,
    water: Vec<Poly>,
}

static COASTLINES: LazyLock<Coastlines> = LazyLock::new(|| parse_coastlines(COASTLINES_BIN));

/// Draw frustum-culled Earth landmasses, major inland lakes/Caspian cutouts, and coastline strokes.
pub fn draw_coastlines(painter: &Painter, camera: MapCamera, rect: Rect, ocean_color: Color32) {
    let data = &*COASTLINES;
    let bounds = MapIndex::frustum(camera, rect, 24.0);
    let center = rect.center();
    let cam = camera.center;
    let zoom = camera.zoom;
    let to_screen = |v: [f32; 2]| {
        pos2(
            center.x + (v[0] - cam.x) * zoom,
            center.y + (v[1] - cam.y) * zoom,
        )
    };

    let land_mesh = build_mesh(&data.land, bounds, LAND_FILL, to_screen);
    if !land_mesh.indices.is_empty() {
        painter.add(Shape::mesh(land_mesh));
    }

    let water_mesh = build_mesh(&data.water, bounds, ocean_color, to_screen);
    if !water_mesh.indices.is_empty() {
        painter.add(Shape::mesh(water_mesh));
    }

    let stroke = Stroke::new(if zoom < 1.2 { 0.9_f32 } else { 1.15_f32 }, COAST_STROKE);
    for poly in data.land.iter().chain(&data.water) {
        if !overlaps(poly.bbox, bounds) || poly.verts.len() < 3 {
            continue;
        }
        let pts: Vec<Pos2> = poly.verts.iter().map(|&v| to_screen(v)).collect();
        painter.add(Shape::closed_line(pts, stroke));
    }
}

fn build_mesh(
    polys: &[Poly],
    bounds: [f32; 4],
    color: Color32,
    to_screen: impl Fn([f32; 2]) -> Pos2,
) -> Mesh {
    let mut mesh = Mesh::default();
    for poly in polys {
        if !overlaps(poly.bbox, bounds) || poly.tris.is_empty() {
            continue;
        }
        let base = mesh.vertices.len() as u32;
        mesh.vertices.extend(poly.verts.iter().map(|&v| Vertex {
            pos: to_screen(v),
            uv: WHITE_UV,
            color,
        }));
        for &[a, b, c] in &poly.tris {
            mesh.indices.extend_from_slice(&[
                base + u32::from(a),
                base + u32::from(b),
                base + u32::from(c),
            ]);
        }
    }
    mesh
}

fn overlaps(a: [f32; 4], b: [f32; 4]) -> bool {
    a[2] >= b[0] && a[0] <= b[2] && a[3] >= b[1] && a[1] <= b[3]
}

fn parse_coastlines(bytes: &[u8]) -> Coastlines {
    assert!(
        bytes.len() >= 10 && &bytes[0..4] == b"ILCM",
        "invalid coastlines.bin"
    );
    let mut cur = 4usize;
    let _version = read_u16(bytes, &mut cur);
    let n_land = usize::from(read_u16(bytes, &mut cur));
    let n_water = usize::from(read_u16(bytes, &mut cur));

    let mut land = Vec::with_capacity(n_land);
    let mut water = Vec::with_capacity(n_water);
    for idx in 0..(n_land + n_water) {
        let bbox = [
            read_f32(bytes, &mut cur),
            read_f32(bytes, &mut cur),
            read_f32(bytes, &mut cur),
            read_f32(bytes, &mut cur),
        ];
        let n_verts = usize::from(read_u16(bytes, &mut cur));
        let mut verts = Vec::with_capacity(n_verts);
        for _ in 0..n_verts {
            verts.push([read_f32(bytes, &mut cur), read_f32(bytes, &mut cur)]);
        }
        let n_tris = usize::from(read_u16(bytes, &mut cur));
        let mut tris = Vec::with_capacity(n_tris);
        for _ in 0..n_tris {
            tris.push([
                read_u16(bytes, &mut cur),
                read_u16(bytes, &mut cur),
                read_u16(bytes, &mut cur),
            ]);
        }
        let poly = Poly { bbox, verts, tris };
        if idx < n_land {
            land.push(poly);
        } else {
            water.push(poly);
        }
    }
    Coastlines { land, water }
}

fn read_u16(bytes: &[u8], cur: &mut usize) -> u16 {
    let val = u16::from_le_bytes([bytes[*cur], bytes[*cur + 1]]);
    *cur += 2;
    val
}

fn read_f32(bytes: &[u8], cur: &mut usize) -> f32 {
    let val = f32::from_le_bytes([
        bytes[*cur],
        bytes[*cur + 1],
        bytes[*cur + 2],
        bytes[*cur + 3],
    ]);
    *cur += 4;
    val
}
