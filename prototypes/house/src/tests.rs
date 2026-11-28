use bevy::math::{DVec2, DVec3};
use bevy::platform::collections::HashMap;

use crate::geom::beam::{BeamShape, NormalMode, beam_triangles, normals};
use crate::geom::house::{BuildParams, PartKind, View, build_view};
use crate::geom::wall::{self, WallSettings, area, panel_distances, panel_edges};

const BASE: BeamShape = BeamShape { width: 0.25, height: 0.25, length: 2.0, bevel: 0.03, segments: 1, length_segments: 1 };

fn key(p: DVec3) -> (i64, i64, i64) {
    ((p.x * 1e5).round() as i64, (p.y * 1e5).round() as i64, (p.z * 1e5).round() as i64)
}

#[test]
fn beam_is_closed_and_inside_its_size() {
    for segments in [1, 2, 4] {
        for length_segments in [1, 5] {
            let tris = beam_triangles(&BeamShape { segments, length_segments, ..BASE });
            let mut edges: HashMap<_, u32> = HashMap::default();
            for t in &tris {
                for k in 0..3 {
                    *edges.entry((key(t[k]), key(t[(k + 1) % 3]))).or_default() += 1;
                }
            }
            for (&(a, b), &n) in &edges {
                assert_eq!(n, 1, "segments {segments}, length segments {length_segments}: an edge is used twice in one direction");
                assert_eq!(edges.get(&(b, a)), Some(&1), "segments {segments}, length segments {length_segments}: an edge has no opposite");
            }
            let inside = tris.iter().flatten().all(|p| p.x.abs() <= 0.125 + 1e-9 && p.y.abs() <= 0.125 + 1e-9 && p.z.abs() <= 1.0 + 1e-9);
            assert!(inside, "segments {segments}: a point is outside the beam size");
        }
    }
}

#[test]
fn weighted_normals_keep_the_top_flat() {
    let tris = beam_triangles(&BASE);
    let top: Vec<usize> = (0..tris.len()).filter(|&i| tris[i].iter().all(|p| (p.y - 0.125).abs() < 1e-9)).collect();
    let worst = |mode, power| {
        let ns = normals(&tris, mode, power);
        top.iter().flat_map(|&i| ns[i]).map(|n| n.y.min(1.0).acos().to_degrees()).fold(0.0, f64::max)
    };
    assert!(worst(NormalMode::Flat, 1.0) < 0.01);
    assert!(worst(NormalMode::Smooth, 1.0) > 20.0);
    assert!(worst(NormalMode::Weighted, 4.0) < 0.5);
}

#[test]
fn wall_panels() {
    let layout = wall::layout(WallSettings::default(), true);
    let s = layout.settings;
    assert_eq!(layout.panels.len(), 5);
    assert!(layout.panels.iter().all(|p| area(p) > 0.0), "every panel is counterclockwise");
    let bay = (s.width / 2.0 - s.post - s.post / 2.0) * (s.rail_y - s.sill);
    let split = area(&layout.panels[0]) + area(&layout.panels[1]);
    assert!(split < bay && split > 0.6 * bay, "the brace takes a strip out of its opening ({split:.3} of {bay:.3} m²)");

    for poly in &layout.panels {
        let edges = panel_edges(poly);
        for p in poly {
            let d = panel_distances(*p, &edges, 1.0, 1.0);
            let min = d.iter().cloned().fold(f64::MAX, f64::min);
            assert!(min.abs() < 1e-6, "panel with {} corners: each corner lies on an edge and inside all others", poly.len());
        }
        let center = poly.iter().fold(DVec2::ZERO, |c, p| c + *p) / poly.len() as f64;
        let d = panel_distances(center, &edges, 1.0, 1.0);
        assert!(d.iter().all(|&x| x > 0.0), "the center is inside every edge");
    }
}

#[test]
fn gable_panels() {
    let gable_wall = WallSettings { width: 2.6 - 0.4, ..WallSettings::default() };
    let gable = wall::gable(gable_wall, 2.6, 38f64.to_radians(), 0.22);
    assert_eq!(gable.beams.len(), 3, "a king post and 2 braces");
    assert_eq!(gable.panels.len(), 4);
    assert!(gable.panels.iter().all(|p| area(p) > 0.0 && p.len() <= 6));
}

fn params() -> BuildParams {
    BuildParams { pitch: 38f64.to_radians(), normals: NormalMode::Weighted, tile_height: 0.48, tile_exposure: 0.24, tile_thick: 0.04 }
}

#[test]
fn tile_roof_rows() {
    let parts = build_view(View::House, params(), BASE, false);
    let rows: Vec<(f64, f64)> = parts
        .iter()
        .filter_map(|p| match &p.kind {
            PartKind::Tile { shape, row: Some(r), .. } => Some((*r, shape.width)),
            _ => None,
        })
        .collect();
    let side = |first: f64| rows.iter().filter(|(r, _)| (*r - first) >= 0.0 && (*r - first) < 100.0).cloned().collect::<Vec<_>>();
    for first in [0.0, 100.0] {
        let rows = side(first);
        assert!(rows.len() >= 7, "at least 7 rows on a roof side ({})", rows.len());
        assert!((rows[0].1 - 0.12).abs() < 1e-9, "the top row is half a row spacing high ({})", rows[0].1);
        assert!(rows[1..].iter().all(|(_, h)| *h <= 0.48 + 1e-9));
        assert!(rows.last().unwrap().1 > 0.47, "the lower rows are full tiles");
    }
    let underlays = parts.iter().filter(|p| matches!(p.kind, PartKind::Underlay { .. })).count();
    assert_eq!(underlays, 2);
}

#[test]
fn house_has_both_coverings() {
    let parts = build_view(View::House, params(), BASE, false);
    let planks = parts.iter().filter(|p| matches!(p.kind, PartKind::Wood { planks: true, .. })).count();
    assert_eq!(planks, 2, "the plank house has 2 plank slabs");
    let plaster = parts.iter().filter(|p| matches!(p.kind, PartKind::Plaster { .. })).count();
    assert_eq!(plaster, 2 * (4 * 5 + 2 * 4), "per house: 5 panels in each of 4 walls, 4 in each of 2 gables");
}
