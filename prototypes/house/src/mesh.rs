use bevy::asset::RenderAssetUsages;
use bevy::math::{DVec2, DVec3};
use bevy::mesh::{Mesh, PrimitiveTopology};

use crate::geom::beam::{BeamShape, NormalMode, Tri, beam_triangles, normals};

fn mesh(positions: Vec<[f32; 3]>, normals: Vec<[f32; 3]>) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
}

fn f32x3(v: DVec3) -> [f32; 3] {
    [v.x as f32, v.y as f32, v.z as f32]
}

pub fn triangles_mesh(tris: &[Tri], ns: &[[DVec3; 3]]) -> Mesh {
    let positions = tris.iter().flatten().map(|p| f32x3(*p)).collect();
    let normals = ns.iter().flatten().map(|n| f32x3(*n)).collect();
    mesh(positions, normals)
}

pub fn beam_mesh(shape: &BeamShape, mode: NormalMode, power: f64) -> Mesh {
    let tris = beam_triangles(shape);
    triangles_mesh(&tris, &normals(&tris, mode, power))
}

/// A convex, counterclockwise panel at depth z, facing +z.
pub fn panel_mesh(poly: &[DVec2], z: f64) -> Mesh {
    let mut positions = Vec::new();
    for i in 1..poly.len() - 1 {
        for p in [poly[0], poly[i], poly[i + 1]] {
            positions.push([p.x as f32, p.y as f32, z as f32]);
        }
    }
    let normals = vec![[0.0, 0.0, 1.0]; positions.len()];
    mesh(positions, normals)
}
