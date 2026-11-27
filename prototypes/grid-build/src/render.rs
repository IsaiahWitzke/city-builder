use std::collections::{HashMap, HashSet};

use bevy::math::Affine3A;
use bevy::prelude::*;

use crate::bake::PieceCache;
use crate::cases::{self, Group, Placed};
use crate::grid::Board;
use crate::library::{Library, Pieces};

/// Wall tints for each kind (multiplied with the Kenney color map).
const KIND_TINTS: [&str; 5] = ["#ffffff", "#fff0c8", "#ffd9c2", "#dff2cf", "#dde6ff"];
/// Roof tints for each family.
const FAMILY_TINTS: [&str; 3] = ["#a9c4ff", "#ffe08a", "#d9b3ff"];
const PARTY_TINT: &str = "#d8d2c8";

#[derive(Resource)]
pub struct Materials {
    colormap: Handle<Image>,
    cache: HashMap<Group, Handle<StandardMaterial>>,
}

impl Materials {
    pub fn new(assets: &AssetServer) -> Self {
        Materials { colormap: assets.load("town/Textures/colormap.png"), cache: HashMap::new() }
    }

    fn get(&mut self, group: Group, materials: &mut Assets<StandardMaterial>) -> Handle<StandardMaterial> {
        let colormap = self.colormap.clone();
        self.cache
            .entry(group)
            .or_insert_with(|| {
                let hex = match group {
                    Group::Walls(kind) => KIND_TINTS[kind as usize % KIND_TINTS.len()],
                    Group::Roof(family) => FAMILY_TINTS[family as usize % FAMILY_TINTS.len()],
                    Group::Party => PARTY_TINT,
                };
                materials.add(StandardMaterial {
                    base_color: Srgba::hex(hex).unwrap().into(),
                    base_color_texture: Some(colormap),
                    perceptual_roughness: 0.9,
                    reflectance: 0.2,
                    double_sided: true,
                    cull_mode: None,
                    ..default()
                })
            })
            .clone()
    }
}

/// The meshes of the cells of the active board. `dirty` cells are built again.
#[derive(Resource, Default)]
pub struct Cells {
    roots: HashMap<IVec2, Entity>,
    pub dirty: HashSet<IVec2>,
    built_version: u32,
}

impl Cells {
    pub fn mark_around(&mut self, board: &Board, p: IVec2) {
        for q in [p, p + IVec2::X, p - IVec2::X, p + IVec2::Y, p - IVec2::Y] {
            self.dirty.extend(board.grid.cells_around(q));
        }
    }

    pub fn reset(&mut self, commands: &mut Commands) {
        for (_, root) in self.roots.drain() {
            commands.entity(root).despawn();
        }
        self.dirty.clear();
        self.built_version = 0;
    }
}

/// Each library part of each placed slot, by material group, in the standard cell frame.
pub fn parts_by_group(placed: &[Placed], library: &Library) -> HashMap<Group, Vec<(String, Affine3A)>> {
    let mut out: HashMap<Group, Vec<(String, Affine3A)>> = HashMap::new();
    for p in placed {
        for part in library.parts(p.slot) {
            out.entry(p.group).or_default().push((part.model.clone(), p.frame * part.affine()));
        }
    }
    out
}

/// Bilinear map of the standard cell (x and z from -0.5 to 0.5) into the cell quad c0..c3.
pub fn map(quad: &[Vec2; 4], p: Vec3) -> Vec3 {
    let (u, v) = (p.x + 0.5, p.z + 0.5);
    let xz = quad[0].lerp(quad[1], u).lerp(quad[3].lerp(quad[2], u), v);
    Vec3::new(xz.x, p.y, xz.y)
}

pub fn ready(cache: &mut PieceCache, assets: &AssetServer, library: &Library) -> bool {
    let mut all = true;
    for model in library.models() {
        cache.request(assets, model);
        all &= cache.has(model);
    }
    all
}

/// Spawns one entity with a mesh for each material group of `parts`, under a new root.
pub fn spawn_parts(
    commands: &mut Commands,
    cache: &PieceCache,
    materials: &mut Materials,
    standard: &mut Assets<StandardMaterial>,
    meshes: &mut Assets<Mesh>,
    parts: HashMap<Group, Vec<(String, Affine3A)>>,
    map: impl Fn(Vec3) -> Vec3,
) -> Entity {
    let root = commands.spawn((Transform::default(), Visibility::default())).id();
    for (group, list) in parts {
        let Some(mesh) = cache.bake(&list, &map) else { continue };
        let material = materials.get(group, standard);
        commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(material), ChildOf(root)));
    }
    root
}

pub fn build(
    mut commands: Commands,
    scenes: Res<crate::Scenes>,
    pieces: Res<Pieces>,
    mut cache: ResMut<PieceCache>,
    mut cells: ResMut<Cells>,
    mut materials: ResMut<Materials>,
    mut standard: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    assets: Res<AssetServer>,
) {
    let board = scenes.board();
    if cells.built_version != pieces.version {
        cells.built_version = pieces.version;
        let all: Vec<IVec2> = board.grid.cells().collect();
        cells.dirty.extend(all);
    }
    if cells.dirty.is_empty() || !ready(&mut cache, &assets, &pieces.library) {
        return;
    }
    let dirty: Vec<IVec2> = cells.dirty.drain().collect();
    for cell in dirty {
        if let Some(root) = cells.roots.remove(&cell) {
            commands.entity(root).despawn();
        }
        let placed = cases::cell(board, cell);
        if placed.is_empty() {
            continue;
        }
        let quad = board.grid.quad(cell);
        let parts = parts_by_group(&placed, &pieces.library);
        let root = spawn_parts(&mut commands, &cache, &mut materials, &mut standard, &mut meshes, parts, |p| map(&quad, p));
        cells.roots.insert(cell, root);
    }
}
