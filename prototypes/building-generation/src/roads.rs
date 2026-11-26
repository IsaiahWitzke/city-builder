use std::f32::consts::PI;

use bevy::asset::RenderAssetUsages;
use bevy::math::{Vec2, Vec3};
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};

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

    /// Strength of the ground wear, used for alpha on ribbons and for the painted ground.
    pub fn wear(self) -> f32 {
        match self {
            Kind::Road => 1.0,
            Kind::Track => 1.0,
            Kind::Desire => 0.55,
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
const TEXTURE_METERS: f32 = 1.0;

impl Network {
    pub fn node(&mut self, p: Vec2) -> usize {
        self.nodes.push(p);
        self.nodes.len() - 1
    }

    pub fn edge(&mut self, a: usize, b: usize, via: Vec<Vec2>, kind: Kind) {
        self.edges.push(Edge { a, b, via, kind });
    }

    pub fn control_points(&self, edge: &Edge) -> Vec<Vec2> {
        let mut points = vec![self.nodes[edge.a]];
        points.extend(&edge.via);
        points.push(self.nodes[edge.b]);
        points
    }

    /// Catmull-Rom curve through the edge's control points, sampled about every `SAMPLE_SPACING`.
    pub fn curve(&self, edge: &Edge) -> Vec<Vec2> {
        let cp = self.control_points(edge);
        let mut out = vec![cp[0]];
        for i in 0..cp.len() - 1 {
            let p0 = cp[i.saturating_sub(1)];
            let p1 = cp[i];
            let p2 = cp[i + 1];
            let p3 = cp[(i + 2).min(cp.len() - 1)];
            let steps = ((p2 - p1).length() / SAMPLE_SPACING).ceil().max(1.0) as usize;
            for s in 1..=steps {
                let t = s as f32 / steps as f32;
                let t2 = t * t;
                let t3 = t2 * t;
                out.push(
                    0.5 * ((2.0 * p1)
                        + (p2 - p0) * t
                        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                        + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t3),
                );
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

    /// The curve with its ends cut back where it meets a junction.
    pub fn trimmed_curve(&self, edge: &Edge) -> Vec<Vec2> {
        let curve = self.curve(edge);
        let start = self.junction_radius(edge.a, edge.kind);
        let end = self.junction_radius(edge.b, edge.kind);
        let a = self.nodes[edge.a];
        let b = self.nodes[edge.b];
        let trimmed: Vec<Vec2> = curve
            .iter()
            .copied()
            .filter(|p| p.distance(a) >= start && p.distance(b) >= end)
            .collect();
        if trimmed.len() >= 2 { trimmed } else { curve }
    }

    pub fn ribbon(&self, edge: &Edge, soft_edges: bool) -> Mesh {
        let points = self.trimmed_curve(edge);
        let half = edge.kind.width() * 0.5;
        let inner = if soft_edges { half * 0.45 } else { half };
        let offsets: Vec<(f32, f32)> = if soft_edges {
            vec![(-half, 0.0), (-inner, 1.0), (inner, 1.0), (half, 0.0)]
        } else {
            vec![(-half, 1.0), (half, 1.0)]
        };
        let alpha = edge.kind.wear();
        let mut mesh = MeshData::default();
        let mut distance = 0.0;
        for (i, &p) in points.iter().enumerate() {
            if i > 0 {
                distance += p.distance(points[i - 1]);
            }
            let prev = points[i.saturating_sub(1)];
            let next = points[(i + 1).min(points.len() - 1)];
            let tangent = (next - prev).normalize_or(Vec2::X);
            let normal = Vec2::new(-tangent.y, tangent.x);
            for &(offset, a) in &offsets {
                let q = p + normal * offset;
                mesh.vertex(
                    Vec3::new(q.x, edge.kind.height(), q.y),
                    [offset / TEXTURE_METERS + 0.5, distance / TEXTURE_METERS],
                    a * alpha,
                );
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

    /// Polygon that fills the gap between the trimmed ends of the edges at a junction.
    pub fn junctions(&self, kind: Kind) -> Vec<Mesh> {
        let mut meshes = Vec::new();
        for node in 0..self.nodes.len() {
            if self.degree(node, kind) < 3 {
                continue;
            }
            let center = self.nodes[node];
            let half = kind.width() * 0.5;
            let mut corners: Vec<Vec2> = Vec::new();
            for edge in self.edges.iter().filter(|e| e.kind == kind && (e.a == node || e.b == node)) {
                let curve = self.trimmed_curve(edge);
                let (end, inward) = if edge.a == node {
                    (curve[0], curve[1])
                } else {
                    (curve[curve.len() - 1], curve[curve.len() - 2])
                };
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
            let planar = |p: Vec2| [p.x / TEXTURE_METERS, p.y / TEXTURE_METERS];
            let y = kind.height() + 0.002;
            mesh.vertex(Vec3::new(center.x, y, center.y), planar(center), 1.0);
            for c in &corners {
                mesh.vertex(Vec3::new(c.x, y, c.y), planar(*c), 1.0);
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

#[derive(Default)]
struct MeshData {
    positions: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl MeshData {
    fn vertex(&mut self, p: Vec3, uv: [f32; 2], alpha: f32) {
        self.positions.push(p.to_array());
        self.uvs.push(uv);
        self.colors.push([1.0, 1.0, 1.0, alpha]);
    }

    /// Adds a triangle that faces up, whatever the order of its corners.
    fn triangle(&mut self, a: u32, b: u32, c: u32) {
        let p = |i: u32| Vec3::from_array(self.positions[i as usize]);
        let up = (p(b) - p(a)).cross(p(c) - p(a)).y >= 0.0;
        self.indices.extend(if up { [a, b, c] } else { [a, c, b] });
    }

    fn build(self) -> Mesh {
        let normals = vec![[0.0, 1.0, 0.0]; self.positions.len()];
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// The road layout for the test scene. Roads pass in front of the houses; a track and desire
/// paths cross the open ground between the rows.
pub fn test_network() -> Network {
    let mut net = Network::default();
    let n0 = net.node(Vec2::new(-13.0, 3.6));
    let j1 = net.node(Vec2::new(-5.0, 3.7));
    let j2 = net.node(Vec2::new(5.0, 3.8));
    let n3 = net.node(Vec2::new(13.0, 3.5));
    net.edge(n0, j1, vec![Vec2::new(-9.0, 3.9)], Kind::Road);
    net.edge(j1, j2, vec![Vec2::new(0.0, 3.55)], Kind::Road);
    net.edge(j2, n3, vec![Vec2::new(9.0, 3.4)], Kind::Road);

    let arc = |center: Vec2, radius: f32, angles: &[f32]| -> Vec<Vec2> {
        angles.iter().map(|a| center + Vec2::new(a.cos(), a.sin()) * radius).collect()
    };

    let left = arc(Vec2::new(-7.0, -1.5), 2.45, &[-0.85, -0.5, -0.15, 0.2, 0.55, 0.9]);
    let l0 = net.node(left[0]);
    net.edge(l0, j1, left[1..].to_vec(), Kind::Road);

    let right = arc(Vec2::new(7.0, -1.5), 2.45, &[PI - 0.95, PI - 0.6, PI - 0.25, PI + 0.1, PI + 0.45, PI + 0.8]);
    let r0 = net.node(*right.last().unwrap());
    net.edge(j2, r0, right[..right.len() - 1].to_vec(), Kind::Road);

    let t0 = net.node(Vec2::new(0.2, 3.0));
    let t1 = net.node(Vec2::new(-1.2, -9.5));
    net.edge(t0, t1, vec![Vec2::new(0.4, -1.5), Vec2::new(-0.6, -5.5)], Kind::Track);

    let d0 = net.node(left[0]);
    let d1 = net.node(*right.last().unwrap());
    net.edge(
        d0,
        d1,
        vec![Vec2::new(-3.9, -5.6), Vec2::new(-0.5, -6.1), Vec2::new(3.4, -5.7)],
        Kind::Desire,
    );

    let d2 = net.node(Vec2::new(-2.4, 3.1));
    let d3 = net.node(Vec2::new(-3.8, -6.5));
    net.edge(d2, d3, vec![Vec2::new(-2.3, -1.0)], Kind::Desire);

    net
}
