use bevy::math::DVec3;
use bevy::platform::collections::HashMap;
use serde::{Deserialize, Serialize};

/// A box with beveled edges, along z. Each surface point is a point on the inner box (the box made smaller
/// by the bevel c) plus c times a direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeamShape {
    pub width: f64,
    pub height: f64,
    pub length: f64,
    pub bevel: f64,
    pub segments: u32,
    pub length_segments: u32,
}

impl BeamShape {
    pub fn new(width: f64, height: f64, length: f64, bevel: f64) -> Self {
        BeamShape { width, height, length, bevel, segments: 1, length_segments: 1 }
    }
}

pub type Tri = [DVec3; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NormalMode {
    Flat,
    Smooth,
    Weighted,
}

fn push_tri(tris: &mut Vec<Tri>, p0: DVec3, p1: DVec3, p2: DVec3) {
    let normal = (p1 - p0).cross(p2 - p0);
    if normal.length() < 1e-10 {
        return;
    }
    let center = (p0 + p1 + p2) / 3.0;
    tris.push(if normal.dot(center) < 0.0 { [p0, p2, p1] } else { [p0, p1, p2] });
}

fn push_quad(tris: &mut Vec<Tri>, p0: DVec3, p1: DVec3, p2: DVec3, p3: DVec3) {
    push_tri(tris, p0, p1, p2);
    push_tri(tris, p0, p2, p3);
}

fn norm(v: DVec3) -> DVec3 {
    let l = v.length();
    if l == 0.0 { v } else { v / l }
}

fn others(k: usize) -> (usize, usize) {
    match k {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    }
}

pub fn beam_triangles(s: &BeamShape) -> Vec<Tri> {
    let c = s.bevel.min(s.width / 2.0 - 1e-4).min(s.height / 2.0 - 1e-4).min(s.length / 2.0 - 1e-4).max(0.0);
    let n = s.segments.max(1) as usize;
    let m = s.length_segments.max(1) as usize;
    let a = [s.width / 2.0 - c, s.height / 2.0 - c, s.length / 2.0 - c];
    let point = |q: [f64; 3], d: DVec3| DVec3::new(q[0], q[1], q[2]) + c * d;
    let dir = |signs: [f64; 3], w: [f64; 3]| norm(DVec3::new(signs[0] * w[0], signs[1] * w[1], signs[2] * w[2]));
    let zs: Vec<f64> = (0..=m).map(|i| -a[2] + 2.0 * a[2] * i as f64 / m as f64).collect();
    let along = |k: usize| if k == 2 { zs.clone() } else { vec![-a[k], a[k]] };
    let mut tris = Vec::new();

    for axis in 0..3 {
        let (u, v) = others(axis);
        let vs = along(v);
        for s in [-1.0, 1.0] {
            let mut d = DVec3::ZERO;
            d[axis] = s;
            let at = |su: f64, sv: f64| {
                let mut q = [0.0; 3];
                q[axis] = s * a[axis];
                q[u] = su * a[u];
                q[v] = sv;
                point(q, d)
            };
            for z in 0..vs.len() - 1 {
                push_quad(&mut tris, at(-1.0, vs[z]), at(1.0, vs[z]), at(1.0, vs[z + 1]), at(-1.0, vs[z + 1]));
            }
        }
    }

    for k in 0..3 {
        let (i, j) = others(k);
        let ks = along(k);
        for si in [-1.0, 1.0] {
            for sj in [-1.0, 1.0] {
                let mut signs = [0.0; 3];
                signs[i] = si;
                signs[j] = sj;
                let at = |step: usize, z: f64| {
                    let mut q = [0.0; 3];
                    q[i] = si * a[i];
                    q[j] = sj * a[j];
                    q[k] = z;
                    let mut w = [0.0; 3];
                    w[i] = (n - step) as f64;
                    w[j] = step as f64;
                    point(q, dir(signs, w))
                };
                for t in 0..n {
                    for z in 0..ks.len() - 1 {
                        push_quad(&mut tris, at(t, ks[z]), at(t + 1, ks[z]), at(t + 1, ks[z + 1]), at(t, ks[z + 1]));
                    }
                }
            }
        }
    }

    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            for sz in [-1.0, 1.0] {
                let q = [sx * a[0], sy * a[1], sz * a[2]];
                let at = |i: usize, j: usize| point(q, dir([sx, sy, sz], [i as f64, j as f64, (n - i - j) as f64]));
                for i in 0..n {
                    for j in 0..n - i {
                        push_tri(&mut tris, at(i, j), at(i + 1, j), at(i, j + 1));
                        if i + j + 1 < n {
                            push_tri(&mut tris, at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
                        }
                    }
                }
            }
        }
    }
    tris
}

/// Vertex normals. `Weighted`: the average of the face normals around each point, each counted with
/// area^power, so large faces stay flat and the bevel takes all of the curve.
pub fn normals(tris: &[Tri], mode: NormalMode, power: f64) -> Vec<[DVec3; 3]> {
    let face = |t: &Tri| norm((t[1] - t[0]).cross(t[2] - t[0]));
    if mode == NormalMode::Flat {
        return tris.iter().map(|t| [face(t); 3]).collect();
    }
    let key = |p: DVec3| ((p.x * 1e5).round() as i64, (p.y * 1e5).round() as i64, (p.z * 1e5).round() as i64);
    let mut sums: HashMap<(i64, i64, i64), DVec3> = HashMap::default();
    for t in tris {
        let raw = (t[1] - t[0]).cross(t[2] - t[0]);
        let weight = if mode == NormalMode::Weighted { (raw.length() / 2.0).powf(power) } else { 1.0 };
        let f = norm(raw);
        for p in t {
            *sums.entry(key(*p)).or_insert(DVec3::ZERO) += f * weight;
        }
    }
    tris.iter().map(|t| t.map(|p| norm(sums[&key(p)]))).collect()
}
