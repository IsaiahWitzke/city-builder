use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;

/// 1 world unit = 1 storey of the Retro Fantasy Kit (about 3 m).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pack {
    Retro,
    Town,
    Survival,
    Furniture,
    Characters,
    Avramania,
}

impl Pack {
    fn dir(self) -> &'static str {
        match self {
            Pack::Retro => "retro",
            Pack::Town => "town",
            Pack::Survival => "survival",
            Pack::Furniture => "furniture",
            Pack::Characters => "characters",
            Pack::Avramania => "avramania",
        }
    }

    pub fn scale(self) -> f32 {
        match self {
            Pack::Retro | Pack::Town => 1.0,
            Pack::Survival => 0.75,
            Pack::Furniture => 0.6,
            Pack::Characters => 0.75,
            Pack::Avramania => 0.33,
        }
    }

    pub fn path(self, name: &str) -> String {
        format!("{}/{name}.glb", self.dir())
    }

    pub fn scene(self, assets: &AssetServer, name: &str) -> WorldAssetRoot {
        WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(self.path(name))))
    }
}

/// Narrow Retro Fantasy wood pieces. On every face of their planks meshes, all vertices share one U, so
/// each face samples one column of `planks.png` and shows almost one flat color (see `Regrain`).
pub fn is_narrow_wood(pack: Pack, name: &str) -> bool {
    pack == Pack::Retro
        && ["structure", "wall-pane", "ladder", "fence-wood", "pulley", "overhang"].iter().any(|prefix| name.starts_with(prefix))
}

/// On a model whose `planks.png` meshes get new box-projected UVs, so that the wood grain shows.
#[derive(Component)]
pub struct Regrain;

/// Texture repeats for each world unit (storey).
const GRAIN_REPEATS: f32 = 2.0;

/// Regrained copies of glTF meshes, by the original mesh.
#[derive(Resource, Default)]
pub struct RegrainedMeshes(std::collections::HashMap<AssetId<Mesh>, Handle<Mesh>>);

pub fn regrain(
    ready: On<bevy::world_serialization::WorldInstanceReady>,
    tagged: Query<(), With<Regrain>>,
    children: Query<&Children>,
    mut parts: Query<(&mut Mesh3d, &MeshMaterial3d<StandardMaterial>)>,
    assets: Res<AssetServer>,
    materials: Res<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut regrained: ResMut<RegrainedMeshes>,
) {
    if tagged.get(ready.entity).is_err() {
        return;
    }
    for entity in children.iter_descendants(ready.entity) {
        let Ok((mut mesh, material)) = parts.get_mut(entity) else { continue };
        if let Some(copy) = regrained.0.get(&mesh.0.id()) {
            mesh.0 = copy.clone();
            continue;
        }
        let is_planks = materials
            .get(material.0.id())
            .and_then(|m| m.base_color_texture.as_ref())
            .and_then(|t| assets.get_path(t.id()))
            .is_some_and(|p| p.path().ends_with("planks.png"));
        if !is_planks {
            continue;
        }
        let Some(mut copy) = meshes.get(mesh.0.id()).cloned() else { continue };
        box_uvs(&mut copy);
        let copy = meshes.add(copy);
        regrained.0.insert(mesh.0.id(), copy.clone());
        mesh.0 = copy;
    }
}

/// Projects UVs onto each triangle from the axis nearest its normal, with V (the grain direction of
/// `planks.png`) along the longer side of the triangle. The kit meshes have separate vertices for each
/// face, so writing through the indices does not mix faces.
fn box_uvs(mesh: &mut Mesh) {
    let Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
        return;
    };
    let positions: Vec<Vec3> = positions.iter().map(|&p| Vec3::from(p)).collect();
    let triangles: Vec<[usize; 3]> = match mesh.indices() {
        Some(indices) => indices.iter().collect::<Vec<_>>().chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect(),
        None => (0..positions.len() / 3).map(|t| [t * 3, t * 3 + 1, t * 3 + 2]).collect(),
    };
    let mut uvs = vec![[0.0f32; 2]; positions.len()];
    for tri in triangles {
        let p = tri.map(|i| positions[i]);
        let n = (p[1] - p[0]).cross(p[2] - p[0]).abs();
        let (a, b) = if n.y >= n.x && n.y >= n.z {
            (0, 2)
        } else if n.x >= n.z {
            (2, 1)
        } else {
            (0, 1)
        };
        let extent = |axis: usize| {
            let values = p.map(|q| q[axis]);
            values.iter().cloned().fold(f32::MIN, f32::max) - values.iter().cloned().fold(f32::MAX, f32::min)
        };
        let (u_axis, v_axis) = if extent(a) > extent(b) { (b, a) } else { (a, b) };
        for k in 0..3 {
            uvs[tri[k]] = [p[k][u_axis] * GRAIN_REPEATS, -p[k][v_axis] * GRAIN_REPEATS];
        }
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
}
