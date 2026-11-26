use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::gltf::{Gltf, GltfMesh, GltfNode};
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;

use crate::kit::Pack;

/// One Fantasy Town model as one triangle list in model space, with its node transforms applied.
struct PieceMesh {
    positions: Vec<Vec3>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

/// Fantasy Town models for baked buildings: loaded once, then copied into new meshes.
#[derive(Resource, Default)]
pub struct PieceCache {
    ready: HashMap<&'static str, PieceMesh>,
    loading: HashMap<&'static str, Handle<Gltf>>,
}

impl PieceCache {
    pub fn request(&mut self, assets: &AssetServer, name: &'static str) {
        if !self.ready.contains_key(name) && !self.loading.contains_key(name) {
            self.loading.insert(name, assets.load(Pack::Town.path(name)));
        }
    }

    pub fn has(&self, name: &str) -> bool {
        self.ready.contains_key(name)
    }

    /// One mesh of all `parts`. Each vertex goes through the part transform, then through `map`.
    /// Normals are flat, computed after the mapping.
    pub fn bake(&self, parts: &[(&'static str, Transform)], map: impl Fn(Vec3) -> Vec3) -> Mesh {
        let mut positions = Vec::new();
        let mut uvs = Vec::new();
        let mut indices = Vec::new();
        for (name, transform) in parts {
            let Some(piece) = self.ready.get(name) else { continue };
            let affine = transform.compute_affine();
            let base = positions.len() as u32;
            positions.extend(piece.positions.iter().map(|&p| map(affine.transform_point3(p)).to_array()));
            uvs.extend_from_slice(&piece.uvs);
            indices.extend(piece.indices.iter().map(|i| i + base));
        }
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
            .with_inserted_indices(Indices::U32(indices));
        mesh.duplicate_vertices();
        mesh.compute_flat_normals();
        mesh
    }
}

pub fn load(
    mut cache: ResMut<PieceCache>,
    assets: Res<AssetServer>,
    gltfs: Res<Assets<Gltf>>,
    nodes: Res<Assets<GltfNode>>,
    gltf_meshes: Res<Assets<GltfMesh>>,
    meshes: Res<Assets<Mesh>>,
) {
    if cache.loading.is_empty() {
        return;
    }
    let loaded: Vec<&'static str> =
        cache.loading.iter().filter(|(_, h)| assets.is_loaded_with_dependencies(h.id())).map(|(&name, _)| name).collect();
    for name in loaded {
        let handle = cache.loading.remove(name).unwrap();
        let Some(gltf) = gltfs.get(&handle) else { continue };
        let mut piece = PieceMesh { positions: Vec::new(), uvs: Vec::new(), indices: Vec::new() };
        let children: Vec<AssetId<GltfNode>> =
            gltf.nodes.iter().filter_map(|n| nodes.get(n)).flat_map(|n| n.children.iter().map(|c| c.id())).collect();
        let mut stack: Vec<(Handle<GltfNode>, Transform)> =
            gltf.nodes.iter().filter(|n| !children.contains(&n.id())).map(|n| (n.clone(), Transform::IDENTITY)).collect();
        while let Some((node_handle, parent)) = stack.pop() {
            let Some(node) = nodes.get(&node_handle) else { continue };
            let world = parent.mul_transform(node.transform);
            for child in &node.children {
                stack.push((child.clone(), world));
            }
            let Some(gltf_mesh) = node.mesh.as_ref().and_then(|m| gltf_meshes.get(m)) else { continue };
            let affine = world.compute_affine();
            for primitive in &gltf_mesh.primitives {
                let Some(source) = meshes.get(&primitive.mesh) else { continue };
                let Some(VertexAttributeValues::Float32x3(positions)) = source.attribute(Mesh::ATTRIBUTE_POSITION) else { continue };
                let base = piece.positions.len() as u32;
                piece.positions.extend(positions.iter().map(|&p| affine.transform_point3(Vec3::from(p))));
                match source.attribute(Mesh::ATTRIBUTE_UV_0) {
                    Some(VertexAttributeValues::Float32x2(uvs)) => piece.uvs.extend_from_slice(uvs),
                    _ => piece.uvs.extend(std::iter::repeat_n([0.0, 0.0], positions.len())),
                }
                match source.indices() {
                    Some(indices) => piece.indices.extend(indices.iter().map(|i| i as u32 + base)),
                    None => piece.indices.extend((0..positions.len() as u32).map(|i| i + base)),
                }
            }
        }
        cache.ready.insert(name, piece);
    }
}
