use std::f32::consts::PI;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Road,
    Track,
    Desire,
}

impl Kind {
    pub fn width(self) -> f32 {
        match self {
            Kind::Road => 1.1,
            Kind::Track => 0.7,
            Kind::Desire => 0.45,
        }
    }

    fn height(self) -> f32 {
        match self {
            Kind::Road => 0.02,
            Kind::Track => 0.012,
            Kind::Desire => 0.008,
        }
    }
}

pub struct Edge {
    pub a: usize,
    pub b: usize,
    pub via: Vec<Vec2>,
    pub kind: Kind,
}

#[derive(Default)]
pub struct Network {
    pub nodes: Vec<Vec2>,
    pub edges: Vec<Edge>,
}

const SAMPLE_SPACING: f32 = 0.15;

impl Network {
    pub fn node(&mut self, p: Vec2) -> usize {
        self.nodes.push(p);
        self.nodes.len() - 1
    }

    pub fn edge(&mut self, a: usize, b: usize, via: Vec<Vec2>, kind: Kind) {
        self.edges.push(Edge { a, b, via, kind });
    }

    /// Catmull-Rom curve through the edge's control points, sampled about every `SAMPLE_SPACING`.
    pub fn curve(&self, edge: &Edge) -> Vec<Vec2> {
        let mut cp = vec![self.nodes[edge.a]];
        cp.extend(&edge.via);
        cp.push(self.nodes[edge.b]);
        let mut out = vec![cp[0]];
        for i in 0..cp.len() - 1 {
            let p0 = cp[i.saturating_sub(1)];
            let p1 = cp[i];
            let p2 = cp[i + 1];
            let p3 = cp[(i + 2).min(cp.len() - 1)];
            let steps = ((p2 - p1).length() / SAMPLE_SPACING).ceil().max(1.0) as usize;
            for s in 1..=steps {
                let t = s as f32 / steps as f32;
                let (t2, t3) = (t * t, t * t * t);
                out.push(0.5 * ((2.0 * p1) + (p2 - p0) * t + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2 + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t3));
            }
        }
        out
    }

    fn degree(&self, node: usize, kind: Kind) -> usize {
        self.edges.iter().filter(|e| e.kind == kind && (e.a == node || e.b == node)).count()
    }

    fn junction_radius(&self, node: usize, kind: Kind) -> f32 {
        if self.degree(node, kind) >= 3 { kind.width() * 0.75 } else { 0.0 }
    }

    fn trimmed_curve(&self, edge: &Edge) -> Vec<Vec2> {
        let curve = self.curve(edge);
        let (start, end) = (self.junction_radius(edge.a, edge.kind), self.junction_radius(edge.b, edge.kind));
        let (a, b) = (self.nodes[edge.a], self.nodes[edge.b]);
        let trimmed: Vec<Vec2> = curve.iter().copied().filter(|p| p.distance(a) >= start && p.distance(b) >= end).collect();
        if trimmed.len() >= 2 { trimmed } else { curve }
    }

    /// A ribbon along the edge. `extra` widens it; `soft` fades the outer edges to transparent.
    pub fn ribbon(&self, edge: &Edge, extra: f32, soft: bool, lift: f32) -> Mesh {
        let points = self.trimmed_curve(edge);
        let half = edge.kind.width() * 0.5 + extra;
        let offsets: Vec<(f32, f32)> = if soft { vec![(-half, 0.0), (-half * 0.45, 1.0), (half * 0.45, 1.0), (half, 0.0)] } else { vec![(-half, 1.0), (half, 1.0)] };
        let mut mesh = MeshData::default();
        for (i, &p) in points.iter().enumerate() {
            let prev = points[i.saturating_sub(1)];
            let next = points[(i + 1).min(points.len() - 1)];
            let tangent = (next - prev).normalize_or(Vec2::X);
            let normal = Vec2::new(-tangent.y, tangent.x);
            for &(offset, alpha) in &offsets {
                let q = p + normal * offset;
                mesh.vertex(Vec3::new(q.x, edge.kind.height() + lift, q.y), alpha);
            }
        }
        let columns = offsets.len() as u32;
        for i in 0..points.len() as u32 - 1 {
            for c in 0..columns - 1 {
                let a = i * columns + c;
                let b = a + columns;
                mesh.triangle(a, b, a + 1);
                mesh.triangle(a + 1, b, b + 1);
            }
        }
        mesh.build()
    }

    /// Polygons that fill the gap between the trimmed ends of the edges at each junction of `kind`.
    pub fn junctions(&self, kind: Kind, extra: f32, lift: f32) -> Vec<Mesh> {
        let mut meshes = Vec::new();
        for node in 0..self.nodes.len() {
            if self.degree(node, kind) < 3 {
                continue;
            }
            let center = self.nodes[node];
            let half = kind.width() * 0.5 + extra;
            let mut corners: Vec<Vec2> = Vec::new();
            for edge in self.edges.iter().filter(|e| e.kind == kind && (e.a == node || e.b == node)) {
                let curve = self.trimmed_curve(edge);
                let (end, inward) = if edge.a == node { (curve[0], curve[1]) } else { (curve[curve.len() - 1], curve[curve.len() - 2]) };
                let tangent = (end - inward).normalize_or(Vec2::X);
                let normal = Vec2::new(-tangent.y, tangent.x);
                corners.push(end + normal * half);
                corners.push(end - normal * half);
            }
            corners.sort_by(|a, b| {
                let angle = |p: &Vec2| (*p - center).to_angle().rem_euclid(2.0 * PI);
                angle(a).total_cmp(&angle(b))
            });
            let mut mesh = MeshData::default();
            let y = kind.height() + lift + 0.002;
            mesh.vertex(Vec3::new(center.x, y, center.y), 1.0);
            for c in &corners {
                mesh.vertex(Vec3::new(c.x, y, c.y), 1.0);
            }
            let n = corners.len() as u32;
            for i in 0..n {
                mesh.triangle(0, 1 + i, 1 + (i + 1) % n);
            }
            meshes.push(mesh.build());
        }
        meshes
    }

    /// Shortest path from node `from` to node `to` as a list of points. With `roads_only`, desire paths
    /// are not used (carts stay on roads and tracks).
    pub fn path(&self, from: usize, to: usize, roads_only: bool) -> Vec<Vec2> {
        let n = self.nodes.len();
        let mut dist = vec![f32::INFINITY; n];
        let mut prev: Vec<Option<(usize, usize)>> = vec![None; n];
        let mut done = vec![false; n];
        dist[from] = 0.0;
        let lengths: Vec<f32> = self.edges.iter().map(|e| self.curve(e).windows(2).map(|w| w[0].distance(w[1])).sum()).collect();
        for _ in 0..n {
            let Some(u) = (0..n).filter(|&i| !done[i]).min_by(|&a, &b| dist[a].total_cmp(&dist[b])) else { break };
            if dist[u].is_infinite() {
                break;
            }
            done[u] = true;
            for (k, e) in self.edges.iter().enumerate() {
                if roads_only && e.kind == Kind::Desire {
                    continue;
                }
                let v = if e.a == u { e.b } else if e.b == u { e.a } else { continue };
                if dist[u] + lengths[k] < dist[v] {
                    dist[v] = dist[u] + lengths[k];
                    prev[v] = Some((u, k));
                }
            }
        }
        let mut chain = Vec::new();
        let mut at = to;
        while let Some((u, k)) = prev[at] {
            chain.push((u, at, k));
            at = u;
        }
        chain.reverse();
        let mut points = vec![self.nodes[from]];
        for (u, _, k) in chain {
            let mut curve = self.curve(&self.edges[k]);
            if self.edges[k].a != u {
                curve.reverse();
            }
            points.extend(curve.into_iter().skip(1));
        }
        points
    }

    /// A closed loop through `stops`, on the right side of the way (offset `lane`).
    pub fn loop_through(&self, stops: &[usize], roads_only: bool, lane: f32) -> Vec<Vec3> {
        let mut points: Vec<Vec2> = Vec::new();
        for k in 0..stops.len() {
            let leg = self.path(stops[k], stops[(k + 1) % stops.len()], roads_only);
            points.extend(leg.into_iter().skip(if points.is_empty() { 0 } else { 1 }));
        }
        points.dedup_by(|a, b| a.distance(*b) < 0.01);
        let n = points.len();
        (0..n)
            .map(|i| {
                let tangent = (points[(i + 1) % n] - points[(i + n - 1) % n]).normalize_or(Vec2::X);
                let right = Vec2::new(-tangent.y, tangent.x);
                let p = points[i] + right * lane;
                Vec3::new(p.x, 0.0, p.y)
            })
            .collect()
    }
}

#[derive(Default)]
struct MeshData {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl MeshData {
    fn vertex(&mut self, p: Vec3, alpha: f32) {
        self.positions.push(p.to_array());
        self.colors.push([1.0, 1.0, 1.0, alpha]);
    }

    fn triangle(&mut self, a: u32, b: u32, c: u32) {
        let p = |i: u32| Vec3::from_array(self.positions[i as usize]);
        let up = (p(b) - p(a)).cross(p(c) - p(a)).y >= 0.0;
        self.indices.extend(if up { [a, b, c] } else { [a, c, b] });
    }

    fn build(self) -> Mesh {
        let normals = vec![[0.0, 1.0, 0.0]; self.positions.len()];
        let uvs = vec![[0.0, 0.0]; self.positions.len()];
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// Node indices of `town()`.
pub const WEST: usize = 0;
pub const JUNCTION_WEST: usize = 1;
pub const JUNCTION_EAST: usize = 2;
pub const EAST: usize = 3;
pub const NORTH: usize = 4;
pub const SOUTH: usize = 5;
pub const TRACK_END: usize = 6;

/// A small town: a curved main road from the spawn point in the west, two branch roads, a track, and
/// two desire paths across the grass.
pub fn town() -> Network {
    let mut net = Network::default();
    let w = net.node(Vec2::new(-19.0, 2.0));
    let j1 = net.node(Vec2::new(-5.5, 2.2));
    let j2 = net.node(Vec2::new(5.0, 1.4));
    let e = net.node(Vec2::new(19.0, 2.2));
    let n = net.node(Vec2::new(-9.5, -8.5));
    let s = net.node(Vec2::new(8.0, 9.5));
    let t = net.node(Vec2::new(3.0, -9.5));
    net.edge(w, j1, vec![Vec2::new(-11.0, 2.6)], Kind::Road);
    net.edge(j1, j2, vec![Vec2::new(0.0, 1.6)], Kind::Road);
    net.edge(j2, e, vec![Vec2::new(11.0, 0.8)], Kind::Road);
    net.edge(j1, n, vec![Vec2::new(-6.6, -2.0), Vec2::new(-8.5, -5.5)], Kind::Road);
    net.edge(j2, s, vec![Vec2::new(6.6, 5.0)], Kind::Road);
    net.edge(j2, t, vec![Vec2::new(4.6, -3.0), Vec2::new(3.6, -6.0)], Kind::Track);
    net.edge(n, t, vec![Vec2::new(-4.0, -9.3), Vec2::new(0.0, -9.9)], Kind::Desire);
    net.edge(s, j1, vec![Vec2::new(2.0, 8.2), Vec2::new(-3.0, 5.6)], Kind::Desire);
    net
}
