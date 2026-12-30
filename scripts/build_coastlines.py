#!/usr/bin/env python3
"""Compile Natural Earth 110m land + lake GeoJSON into compact pre-triangulated binary.

Output format (`crates/app/src/ui/map/coastlines.bin`, little-endian):
  - magic: 4 bytes b"ILCM"
  - version: u16 = 1
  - land_count: u16
  - water_count: u16
  - for each polygon (land_count followed by water_count):
      - bbox: 4 x f32 (min_x, min_y, max_x, max_y) in world units (x = lon*5, y = -lat*5)
      - n_verts: u16
      - verts: n_verts x (f32, f32)
      - n_tris: u16
      - tris: n_tris x (u16, u16, u16)
"""

from __future__ import annotations

import json
import struct
import sys
from pathlib import Path

SCALE = 5.0


def ring_area(pts: list[tuple[float, float]]) -> float:
    area = 0.0
    n = len(pts)
    for i in range(n):
        x1, y1 = pts[i]
        x2, y2 = pts[(i + 1) % n]
        area += x1 * y2 - x2 * y1
    return 0.5 * area


def clean_ring(coords: list[list[float]]) -> list[tuple[float, float]]:
    pts = [(c[0] * SCALE, -c[1] * SCALE) for c in coords]
    # Drop duplicate closing vertex and consecutive duplicates
    if len(pts) >= 2 and abs(pts[0][0] - pts[-1][0]) < 1e-5 and abs(pts[0][1] - pts[-1][1]) < 1e-5:
        pts.pop()
    dedup: list[tuple[float, float]] = []
    for p in pts:
        if not dedup or abs(p[0] - dedup[-1][0]) + abs(p[1] - dedup[-1][1]) > 1e-4:
            dedup.append(p)
    if len(dedup) >= 2 and abs(dedup[0][0] - dedup[-1][0]) + abs(dedup[0][1] - dedup[-1][1]) <= 1e-4:
        dedup.pop()
    # Ensure positive winding (CCW in world coords) for ear clipping
    if ring_area(dedup) < 0.0:
        dedup.reverse()
    return dedup


def cross(o: tuple[float, float], a: tuple[float, float], b: tuple[float, float]) -> float:
    return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])


def point_in_tri(
    p: tuple[float, float],
    a: tuple[float, float],
    b: tuple[float, float],
    c: tuple[float, float],
) -> bool:
    c1 = cross(a, b, p)
    c2 = cross(b, c, p)
    c3 = cross(c, a, p)
    return c1 >= -1e-9 and c2 >= -1e-9 and c3 >= -1e-9


def ear_clip(pts: list[tuple[float, float]]) -> list[tuple[int, int, int]]:
    """Simple, deterministic ear-clipping triangulation for a CCW simple polygon."""
    n = len(pts)
    if n < 3:
        return []
    idx = list(range(n))
    tris: list[tuple[int, int, int]] = []
    guard = n * n + 10
    while len(idx) > 3 and guard > 0:
        guard -= 1
        clipped = False
        m = len(idx)
        for i in range(m):
            i_prev = idx[(i - 1) % m]
            i_curr = idx[i]
            i_next = idx[(i + 1) % m]
            a, b, c = pts[i_prev], pts[i_curr], pts[i_next]
            if cross(a, b, c) <= 1e-9:
                continue
            # Check no other polygon vertex lies inside triangle (a, b, c)
            inside = False
            for j in idx:
                if j in (i_prev, i_curr, i_next):
                    continue
                if point_in_tri(pts[j], a, b, c):
                    inside = True
                    break
            if not inside:
                tris.append((i_prev, i_curr, i_next))
                idx.pop(i)
                clipped = True
                break
        if not clipped:
            # Fallback for nearly collinear vertex: clip smallest-cross convex or zero-area corner
            best_i = 0
            best_val = -1e18
            for i in range(m):
                a, b, c = pts[idx[(i - 1) % m]], pts[idx[i]], pts[idx[(i + 1) % m]]
                val = cross(a, b, c)
                if val > best_val:
                    best_val = val
                    best_i = i
            tris.append((idx[(best_i - 1) % m], idx[best_i], idx[(best_i + 1) % m]))
            idx.pop(best_i)
    if len(idx) == 3:
        tris.append((idx[0], idx[1], idx[2]))
    return tris


def compile_geojson(land_path: Path, lakes_path: Path, out_path: Path) -> None:
    land_gj = json.loads(land_path.read_text(encoding="utf-8"))
    lakes_gj = json.loads(lakes_path.read_text(encoding="utf-8"))

    land_rings: list[list[tuple[float, float]]] = []
    water_rings: list[list[tuple[float, float]]] = []

    for feat in land_gj["features"]:
        geom = feat["geometry"]
        polys = [geom["coordinates"]] if geom["type"] == "Polygon" else geom["coordinates"]
        for poly in polys:
            outer = clean_ring(poly[0])
            # Skip Antarctica (below -60 lat -> y > 300) so the strategic map focuses on playable Earth
            if max(p[1] for p in outer) > 310.0 and min(p[1] for p in outer) > 290.0:
                continue
            if len(outer) >= 3:
                land_rings.append(outer)
            for hole in poly[1:]:
                hr = clean_ring(hole)
                if len(hr) >= 3:
                    water_rings.append(hr)

    for feat in lakes_gj["features"]:
        geom = feat["geometry"]
        polys = [geom["coordinates"]] if geom["type"] == "Polygon" else geom["coordinates"]
        for poly in polys:
            outer = clean_ring(poly[0])
            if len(outer) >= 3:
                water_rings.append(outer)

    buf = bytearray()
    buf += struct.pack("<4sHHH", b"ILCM", 1, len(land_rings), len(water_rings))
    total_verts = 0
    total_tris = 0
    for ring in land_rings + water_rings:
        tris = ear_clip(ring)
        xs = [p[0] for p in ring]
        ys = [p[1] for p in ring]
        buf += struct.pack("<ffffH", min(xs), min(ys), max(xs), max(ys), len(ring))
        for x, y in ring:
            buf += struct.pack("<ff", x, y)
        buf += struct.pack("<H", len(tris))
        for a, b, c in tris:
            buf += struct.pack("<HHH", a, b, c)
        total_verts += len(ring)
        total_tris += len(tris)

    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(bytes(buf))
    print(
        f"Wrote {out_path} ({len(buf):,} bytes): "
        f"{len(land_rings)} land + {len(water_rings)} water polygons, "
        f"{total_verts} vertices, {total_tris} triangles."
    )


if __name__ == "__main__":
    if len(sys.argv) != 4:
        print("usage: build_coastlines.py <ne_110m_land.geojson> <ne_110m_lakes.geojson> <out.bin>")
        sys.exit(2)
    compile_geojson(Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3]))
