use std::collections::{HashMap, HashSet};

use bevy::prelude::*;

use crate::cases::{self, Placed};
use crate::grid::Board;
use crate::mesh::MeshData;
use crate::params::{Params, Tuning};
use crate::pieces::{self, Part};

/// Which material a mesh gets.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Group {
    Walls(u8),
    Roof(u8),
    Party,
}

pub fn group(part: Part, placed: &Placed) -> Group {
    match part {
        Part::Wall => Group::Walls(placed.key.kind),
        Part::Roof => Group::Roof(placed.key.family),
        Part::Party => Group::Party,
    }
}

/// Materials for each group, made again when the colors change.
#[derive(Resource, Default)]
pub struct Materials {
    cache: HashMap<Group, Handle<StandardMaterial>>,
    version: u32,
}

impl Materials {
    fn get(&mut self, group: Group, params: &Params, materials: &mut Assets<StandardMaterial>) -> Handle<StandardMaterial> {
        self.cache
            .entry(group)
            .or_insert_with(|| {
                let hex = match group {
                    Group::Walls(kind) => &params.wall_colors[kind as usize % params.wall_colors.len()],
                    Group::Roof(family) => &params.roof_colors[family as usize % params.roof_colors.len()],
                    Group::Party => &params.party_color,
                };
                materials.add(StandardMaterial {
                    base_color: Srgba::hex(hex).unwrap().into(),
                    perceptual_roughness: 0.85,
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

/// Bilinear map of the standard cell (x and z from -0.5 to 0.5) into the cell quad c0..c3.
pub fn map(quad: &[Vec2; 4], p: Vec3) -> Vec3 {
    let (u, v) = (p.x + 0.5, p.z + 0.5);
    let xz = quad[0].lerp(quad[1], u).lerp(quad[3].lerp(quad[2], u), v);
    Vec3::new(xz.x, p.y, xz.y)
}

/// Generates the pieces of `placed`, joins them into one mesh for each material group, and spawns them
/// under a new root.
pub fn spawn_placed(
    commands: &mut Commands,
    placed: &[Placed],
    params: &Params,
    materials: &mut Materials,
    standard: &mut Assets<StandardMaterial>,
    meshes: &mut Assets<Mesh>,
    map: impl Fn(Vec3) -> Vec3,
) -> Entity {
    let mut by_group: HashMap<Group, MeshData> = HashMap::new();
    for p in placed {
        for (part, data) in pieces::piece(p.slot, p.detail, params) {
            by_group.entry(group(part, p)).or_default().append(&data, p.frame, &map);
        }
    }
    let root = commands.spawn((Transform::default(), Visibility::default())).id();
    for (group, data) in by_group {
        if data.is_empty() {
            continue;
        }
        let material = materials.get(group, params, standard);
        commands.spawn((Mesh3d(meshes.add(data.into_mesh())), MeshMaterial3d(material), ChildOf(root)));
    }
    root
}

pub fn build(
    mut commands: Commands,
    scenes: Res<crate::Scenes>,
    tuning: Res<Tuning>,
    mut cells: ResMut<Cells>,
    mut materials: ResMut<Materials>,
    mut standard: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let board = scenes.board();
    if materials.version != tuning.version {
        materials.cache.clear();
        materials.version = tuning.version;
    }
    if cells.built_version != tuning.version {
        cells.built_version = tuning.version;
        let all: Vec<IVec2> = board.grid.cells().collect();
        cells.dirty.extend(all);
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
        let root = spawn_placed(&mut commands, &placed, &tuning.params, &mut materials, &mut standard, &mut meshes, |p| map(&quad, p));
        cells.roots.insert(cell, root);
    }
}
