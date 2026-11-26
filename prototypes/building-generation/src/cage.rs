use std::collections::BTreeMap;

use bevy::asset::RenderAssetUsages;
use bevy::math::{Affine3A, Vec2, Vec3};
use bevy::mesh::{Mesh, PrimitiveTopology};

use crate::obj::Piece;

/// Corners of an irregular quad in world XZ, in the order of the unit cell corners
/// (-0.5,-0.5), (0.5,-0.5), (0.5,0.5), (-0.5,0.5).
pub type Cell = [Vec2; 4];

#[derive(Clone, Copy, Debug)]
pub enum Roof {
    Default,
    Moss,
    Thatch,
    OrangeTile,
    RedTile,
    Slate,
}

impl Roof {
    /// Offset from the default roof strip (lower row, first pair) to the variant strip (upper row).
    fn uv_offset(self) -> Vec2 {
        let pair = match self {
            Roof::Default => return Vec2::ZERO,
            Roof::Moss => 0.0,
            Roof::Thatch => 1.0,
            Roof::OrangeTile => 2.0,
            Roof::RedTile => 3.0,
            Roof::Slate => 6.0,
        };
        Vec2::new(pair * 0.125, -0.25)
    }
}

fn is_default_roof_uv(uv: Vec2) -> bool {
    uv.x < 0.125 && uv.y >= 0.75
}

pub fn bilinear(cell: &Cell, u: f32, w: f32) -> Vec2 {
    cell[0] * (1.0 - u) * (1.0 - w) + cell[1] * u * (1.0 - w) + cell[2] * u * w + cell[3] * (1.0 - u) * w
}

fn signed_area(cell: &Cell) -> f32 {
    (0..4)
        .map(|i| {
            let a = cell[i];
            let b = cell[(i + 1) % 4];
            a.x * b.y - b.x * a.y
        })
        .sum::<f32>()
        * 0.5
}

fn rotate_quarter_turns(p: Vec3, turns: u8) -> Vec3 {
    (0..turns % 4).fold(p, |p, _| Vec3::new(-p.z, p.y, p.x))
}

#[derive(Default)]
struct Buffers {
    positions: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
}

/// Collects deformed pieces into one mesh for each material.
#[derive(Default)]
pub struct MeshBuilder {
    parts: BTreeMap<String, Buffers>,
}

impl MeshBuilder {
    pub fn add(&mut self, piece: &Piece, cell: &Cell, base_y: f32, turns: u8, roof: Option<Roof>) {
        self.add_transformed(piece, Affine3A::IDENTITY, cell, base_y, turns, roof);
    }

    /// Like `add`, but `local` first moves the piece inside the unit cell (for example, a window into its opening).
    pub fn add_transformed(
        &mut self,
        piece: &Piece,
        local: Affine3A,
        cell: &Cell,
        base_y: f32,
        turns: u8,
        roof: Option<Roof>,
    ) {
        let flip = signed_area(cell) < 0.0;
        let roof_offset = roof.map(Roof::uv_offset);
        for (t, tri) in piece.triangles.iter().enumerate() {
            let material = &piece.materials[piece.triangle_materials[t]];
            if !self.parts.contains_key(material) {
                self.parts.insert(material.clone(), Buffers::default());
            }
            let part = self.parts.get_mut(material).unwrap();
            let uvs = tri.map(|(_, t)| piece.uvs[t]);
            let shift = match roof_offset {
                Some(offset) if uvs.iter().all(|&uv| is_default_roof_uv(uv)) => offset,
                _ => Vec2::ZERO,
            };
            let order = if flip { [0, 2, 1] } else { [0, 1, 2] };
            for i in order {
                let p = rotate_quarter_turns(local.transform_point3(piece.positions[tri[i].0]), turns);
                let xz = bilinear(cell, p.x + 0.5, p.z + 0.5);
                part.positions.push([xz.x, p.y + base_y, xz.y]);
                part.uvs.push((uvs[i] + shift).to_array());
            }
        }
    }

    /// One `(material name, mesh)` pair for each material that the added pieces use.
    pub fn build(self) -> Vec<(String, Mesh)> {
        self.parts
            .into_iter()
            .map(|(material, part)| {
                let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
                    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, part.positions)
                    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, part.uvs);
                mesh.compute_flat_normals();
                (material, mesh)
            })
            .collect()
    }
}
