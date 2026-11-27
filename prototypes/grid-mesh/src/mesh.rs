use bevy::asset::RenderAssetUsages;
use bevy::math::Affine3A;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;

/// A triangle list: every 3 positions are one triangle. UVs are in world units.
#[derive(Default, Clone, Debug)]
pub struct MeshData {
    pub positions: Vec<Vec3>,
    pub uvs: Vec<Vec2>,
}

impl MeshData {
    pub fn is_empty(&self) -> bool {
        self.positions.is_empty()
    }

    pub fn tri(&mut self, p: [Vec3; 3], uv: [Vec2; 3]) {
        self.positions.extend(p);
        self.uvs.extend(uv);
    }

    pub fn quad(&mut self, p: [Vec3; 4], uv: [Vec2; 4]) {
        self.tri([p[0], p[1], p[2]], [uv[0], uv[1], uv[2]]);
        self.tri([p[0], p[2], p[3]], [uv[0], uv[2], uv[3]]);
    }

    /// A flat rectangle from `origin` along `along` and `up`, divided into panels about `panel` wide.
    /// Each panel is its own quad, so a later step can replace a panel with a detail (a window, a
    /// beam, an inset).
    pub fn panels(&mut self, origin: Vec3, along: Vec3, up: Vec3, panel: f32) {
        let length = along.length();
        let count = (length / panel).round().max(1.0) as usize;
        let height = up.length();
        for i in 0..count {
            let (a, b) = (i as f32 / count as f32, (i + 1) as f32 / count as f32);
            let (p0, p1) = (origin + along * a, origin + along * b);
            self.quad(
                [p0, p1, p1 + up, p0 + up],
                [Vec2::new(a * length, 0.0), Vec2::new(b * length, 0.0), Vec2::new(b * length, height), Vec2::new(a * length, height)],
            );
        }
    }

    /// Adds `other` through `affine` and then `map`. A mirrored affine reverses each triangle, so the
    /// faces keep their outward normals.
    pub fn append(&mut self, other: &MeshData, affine: Affine3A, map: impl Fn(Vec3) -> Vec3) {
        let mirrored = affine.matrix3.determinant() < 0.0;
        for (p, uv) in other.positions.chunks_exact(3).zip(other.uvs.chunks_exact(3)) {
            let p = p.iter().map(|&q| map(affine.transform_point3(q))).collect::<Vec<_>>();
            if mirrored {
                self.tri([p[0], p[2], p[1]], [uv[0], uv[2], uv[1]]);
            } else {
                self.tri([p[0], p[1], p[2]], [uv[0], uv[1], uv[2]]);
            }
        }
    }

    pub fn into_mesh(self) -> Mesh {
        let positions: Vec<[f32; 3]> = self.positions.iter().map(|p| p.to_array()).collect();
        let uvs: Vec<[f32; 2]> = self.uvs.iter().map(|u| u.to_array()).collect();
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
        mesh.compute_flat_normals();
        mesh
    }
}
