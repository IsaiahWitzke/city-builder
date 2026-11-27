use std::f32::consts::PI;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use crate::geom;

pub const WIDTH: f32 = 1.1;
pub const HALF: f32 = WIDTH * 0.5;
/// How far a footprint may reach into the road edge: a straight wall over a curved road edge.
pub const TOLERANCE: f32 = 0.08;
const SAMPLE_SPACING: f32 = 0.15;
const NODE_SNAP: f32 = 0.6;
/// Spacing of the control points of the two halves of a split edge.
const VIA_SPACING: f32 = 1.0;
/// A crossing closer than this to a node of either road is not a new junction.
const CROSSING_CLEARANCE: f32 = NODE_SNAP + 0.05;

pub struct Edge {
    pub a: usize,
    pub b: usize,
    pub via: Vec<Vec2>,
    pub curve: Vec<Vec2>,
}

/// Nodes and edges keep their ids when others are removed.
#[derive(Default)]
pub struct Network {
    nodes: Vec<Option<Vec2>>,
    edges: Vec<Option<Edge>>,
}

/// The nearest point on an edge. The point is on curve segment `segment`.
#[derive(Clone, Copy)]
pub struct Hit {
    pub edge: usize,
    pub segment: usize,
    pub point: Vec2,
    pub distance: f32,
}

/// Where the end of a new road goes.
#[derive(Clone, Copy)]
pub enum Anchor {
    Node(usize),
    Edge(Hit),
    Free(Vec2),
}

/// Catmull-Rom curve through the control points, sampled about every `SAMPLE_SPACING`.
pub fn curve(cp: &[Vec2]) -> Vec<Vec2> {
    let mut out = vec![cp[0]];
    for i in 0..cp.len().saturating_sub(1) {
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

/// Points of `points` about `VIA_SPACING` apart, not near `start` or `end`.
fn thin(points: &[Vec2], start: Vec2, end: Vec2) -> Vec<Vec2> {
    let mut out = Vec::new();
    let mut last = start;
    for &p in points {
        if p.distance(last) >= VIA_SPACING && p.distance(end) >= VIA_SPACING * 0.5 {
            out.push(p);
            last = p;
        }
    }
    out
}

impl Network {
    pub fn node(&self, n: usize) -> Vec2 {
        self.nodes[n].expect("removed node")
    }

    pub fn edge(&self, e: usize) -> &Edge {
        self.edges[e].as_ref().expect("removed edge")
    }

    pub fn nodes(&self) -> impl Iterator<Item = (usize, Vec2)> + '_ {
        self.nodes.iter().enumerate().filter_map(|(i, n)| n.map(|p| (i, p)))
    }

    pub fn edges(&self) -> impl Iterator<Item = (usize, &Edge)> + '_ {
        self.edges.iter().enumerate().filter_map(|(i, e)| e.as_ref().map(|e| (i, e)))
    }

    fn add_node(&mut self, p: Vec2) -> usize {
        self.nodes.push(Some(p));
        self.nodes.len() - 1
    }

    fn add_edge(&mut self, a: usize, b: usize, via: Vec<Vec2>) -> usize {
        let mut edge = Edge { a, b, via, curve: Vec::new() };
        self.refresh(&mut edge);
        self.edges.push(Some(edge));
        self.edges.len() - 1
    }

    fn refresh(&self, edge: &mut Edge) {
        let mut cp = vec![self.node(edge.a)];
        cp.extend(&edge.via);
        cp.push(self.node(edge.b));
        edge.curve = curve(&cp);
    }

    pub fn degree(&self, node: usize) -> usize {
        self.edges().filter(|(_, e)| e.a == node || e.b == node).count()
    }

    pub fn nearest_node(&self, p: Vec2, radius: f32) -> Option<usize> {
        self.nodes().filter(|(_, q)| q.distance(p) <= radius).min_by(|a, b| a.1.distance(p).total_cmp(&b.1.distance(p))).map(|(i, _)| i)
    }

    pub fn nearest_edge(&self, p: Vec2) -> Option<Hit> {
        let mut best: Option<Hit> = None;
        for (e, edge) in self.edges() {
            for (k, w) in edge.curve.windows(2).enumerate() {
                let ab = w[1] - w[0];
                let t = if ab.length_squared() > 0.0 { ((p - w[0]).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
                let q = w[0] + ab * t;
                let d = q.distance(p);
                if best.is_none_or(|b| d < b.distance) {
                    best = Some(Hit { edge: e, segment: k, point: q, distance: d });
                }
            }
        }
        best
    }

    pub fn anchor(&self, p: Vec2) -> Anchor {
        if let Some(n) = self.nearest_node(p, NODE_SNAP) {
            return Anchor::Node(n);
        }
        match self.nearest_edge(p) {
            Some(hit) if hit.distance <= HALF + 0.3 => Anchor::Edge(hit),
            _ => Anchor::Free(p),
        }
    }

    pub fn anchor_point(&self, anchor: Anchor) -> Vec2 {
        match anchor {
            Anchor::Node(n) => self.node(n),
            Anchor::Edge(hit) => hit.point,
            Anchor::Free(p) => p,
        }
    }

    fn resolve(&mut self, p: Vec2) -> usize {
        match self.anchor(p) {
            Anchor::Node(n) => n,
            Anchor::Edge(hit) => self.split(hit.edge, hit.segment, hit.point, None),
            Anchor::Free(p) => self.add_node(p),
        }
    }

    /// Splits edge `e` at `point` on curve segment `segment`, at a new node or at `node`. A point near an
    /// end of the edge returns that end.
    fn split(&mut self, e: usize, segment: usize, point: Vec2, node: Option<usize>) -> usize {
        let edge = self.edges[e].take().expect("removed edge");
        let (pa, pb) = (self.node(edge.a), self.node(edge.b));
        if node.is_none() {
            if point.distance(pa) < NODE_SNAP {
                self.edges[e] = Some(edge);
                return self.edges[e].as_ref().unwrap().a;
            }
            if point.distance(pb) < NODE_SNAP {
                self.edges[e] = Some(edge);
                return self.edges[e].as_ref().unwrap().b;
            }
        }
        let n = node.unwrap_or_else(|| self.add_node(point));
        let first = thin(&edge.curve[1..=segment], pa, point);
        let second = thin(&edge.curve[segment + 1..edge.curve.len() - 1], point, pb);
        self.add_edge(edge.a, n, first);
        self.add_edge(n, edge.b, second);
        n
    }

    /// A new road through `points`. The ends join existing nodes or roads; crossings with other roads
    /// become junctions. Returns the ids of the new edges.
    pub fn add_road(&mut self, points: &[Vec2]) -> Vec<usize> {
        if points.len() < 2 {
            return Vec::new();
        }
        let a = self.resolve(points[0]);
        let b = self.resolve(points[points.len() - 1]);
        if a == b {
            return Vec::new();
        }
        let mut new = vec![self.add_edge(a, b, points[1..points.len() - 1].to_vec())];
        for _ in 0..64 {
            let Some((ne, ns, oe, os, p)) = self.find_crossing(&new) else { break };
            let n = self.split(oe, os, p, None);
            if self.node(n).distance(p) > CROSSING_CLEARANCE {
                break;
            }
            let before = self.edges.len();
            self.split(ne, ns, self.node(n), Some(n));
            new.retain(|&e| e != ne);
            new.extend(before..self.edges.len());
        }
        new
    }

    fn find_crossing(&self, new: &[usize]) -> Option<(usize, usize, usize, usize, Vec2)> {
        for &ne in new {
            let n = self.edge(ne);
            let ends = [self.node(n.a), self.node(n.b)];
            for (oe, o) in self.edges().filter(|(e, _)| !new.contains(e)) {
                let other_ends = [self.node(o.a), self.node(o.b)];
                for (ns, w) in n.curve.windows(2).enumerate() {
                    for (os, v) in o.curve.windows(2).enumerate() {
                        let Some((t, _)) = geom::crossing(w[0], w[1], v[0], v[1]) else { continue };
                        let p = w[0].lerp(w[1], t);
                        if ends.iter().chain(&other_ends).all(|q| q.distance(p) > CROSSING_CLEARANCE) {
                            return Some((ne, ns, oe, os, p));
                        }
                    }
                }
            }
        }
        None
    }

    pub fn move_node(&mut self, n: usize, p: Vec2) {
        self.nodes[n] = Some(p);
        for e in 0..self.edges.len() {
            let Some(mut edge) = self.edges[e].take() else { continue };
            if edge.a == n || edge.b == n {
                self.refresh(&mut edge);
            }
            self.edges[e] = Some(edge);
        }
    }

    pub fn delete_edge(&mut self, e: usize) {
        let edge = self.edges[e].take().expect("removed edge");
        for n in [edge.a, edge.b] {
            if self.degree(n) == 0 {
                self.nodes[n] = None;
            }
        }
    }

    /// The edges that touch node `n`.
    pub fn edges_at(&self, n: usize) -> Vec<usize> {
        self.edges().filter(|(_, e)| e.a == n || e.b == n).map(|(i, _)| i).collect()
    }

    /// True when no road (or only the `edges` given) comes into the footprint `quad`.
    pub fn clear_of(&self, quad: &[Vec2], edges: Option<&[usize]>) -> bool {
        self.edges()
            .filter(|(e, _)| edges.is_none_or(|only| only.contains(e)))
            .all(|(_, edge)| geom::poly_polyline(quad, &edge.curve) >= HALF - TOLERANCE)
    }

    fn junction_radius(&self, node: usize) -> f32 {
        if self.degree(node) >= 2 { WIDTH * 0.75 } else { 0.0 }
    }

    fn trimmed_curve(&self, edge: &Edge) -> Vec<Vec2> {
        let (start, end) = (self.junction_radius(edge.a), self.junction_radius(edge.b));
        let (a, b) = (self.node(edge.a), self.node(edge.b));
        let trimmed: Vec<Vec2> = edge.curve.iter().copied().filter(|p| p.distance(a) >= start && p.distance(b) >= end).collect();
        if trimmed.len() >= 2 { trimmed } else { edge.curve.clone() }
    }

    pub fn ribbon(&self, e: usize, extra: f32, lift: f32) -> Mesh {
        ribbon(&self.trimmed_curve(self.edge(e)), HALF + extra, lift)
    }

    /// Polygons that fill the gap between the trimmed ends of the edges at each node with two or more edges.
    pub fn junctions(&self, extra: f32, lift: f32) -> Vec<Mesh> {
        let mut meshes = Vec::new();
        for (node, center) in self.nodes() {
            if self.degree(node) < 2 {
                continue;
            }
            let half = HALF + extra;
            let mut corners: Vec<Vec2> = Vec::new();
            for (_, edge) in self.edges().filter(|(_, e)| e.a == node || e.b == node) {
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
            let y = lift + 0.002;
            mesh.vertex(Vec3::new(center.x, y, center.y));
            for c in &corners {
                mesh.vertex(Vec3::new(c.x, y, c.y));
            }
            let n = corners.len() as u32;
            for i in 0..n {
                mesh.triangle(0, 1 + i, 1 + (i + 1) % n);
            }
            meshes.push(mesh.build());
        }
        meshes
    }
}

/// A flat band of half width `half` along `points`, `lift` above the ground.
pub fn ribbon(points: &[Vec2], half: f32, lift: f32) -> Mesh {
    let mut mesh = MeshData::default();
    for (i, &p) in points.iter().enumerate() {
        let prev = points[i.saturating_sub(1)];
        let next = points[(i + 1).min(points.len() - 1)];
        let tangent = (next - prev).normalize_or(Vec2::X);
        let normal = Vec2::new(-tangent.y, tangent.x);
        for offset in [-half, half] {
            let q = p + normal * offset;
            mesh.vertex(Vec3::new(q.x, 0.02 + lift, q.y));
        }
    }
    for i in 0..points.len().saturating_sub(1) as u32 {
        let a = i * 2;
        let b = a + 2;
        mesh.triangle(a, b, a + 1);
        mesh.triangle(a + 1, b, b + 1);
    }
    mesh.build()
}

#[derive(Default)]
struct MeshData {
    positions: Vec<[f32; 3]>,
    indices: Vec<u32>,
}

impl MeshData {
    fn vertex(&mut self, p: Vec3) {
        self.positions.push(p.to_array());
    }

    fn triangle(&mut self, a: u32, b: u32, c: u32) {
        let p = |i: u32| Vec3::from_array(self.positions[i as usize]);
        let up = (p(b) - p(a)).cross(p(c) - p(a)).y >= 0.0;
        self.indices.extend(if up { [a, b, c] } else { [a, c, b] });
    }

    fn build(self) -> Mesh {
        let count = self.positions.len();
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; count])
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; count])
            .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// A curved road across the map.
pub fn start() -> Network {
    let mut net = Network::default();
    net.add_road(&[Vec2::new(-34.0, 6.0), Vec2::new(-16.0, 9.0), Vec2::new(-2.0, 2.0), Vec2::new(12.0, -4.0), Vec2::new(34.0, -1.0)]);
    net
}
