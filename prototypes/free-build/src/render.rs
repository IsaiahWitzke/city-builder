use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use crate::bake::PieceCache;
use crate::pieces::{self, PIECES};
use crate::roads;
use crate::sandbox::Sandbox;
use crate::tools::{Shape, Tools};

const GROUND: f32 = 80.0;
const GRASS: &str = "#7cb86a";
const YARD: &str = "#d9b98c";
const ROAD: &str = "#c3c3d6";
const ROAD_EDGE: &str = "#9b9bb3";

#[derive(Resource)]
pub struct Palette {
    house: Handle<StandardMaterial>,
    yard: Handle<StandardMaterial>,
    road: Handle<StandardMaterial>,
    road_edge: Handle<StandardMaterial>,
    ok: Handle<StandardMaterial>,
    bad: Handle<StandardMaterial>,
    node: Handle<StandardMaterial>,
    hot: Handle<StandardMaterial>,
}

#[derive(Resource, Default)]
pub struct Roots {
    units: HashMap<usize, Entity>,
    roads: Option<Entity>,
}

#[derive(Component)]
pub struct PreviewPart;

fn flat(materials: &mut Assets<StandardMaterial>, hex: &str) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial { base_color: Srgba::hex(hex).unwrap().into(), perceptual_roughness: 1.0, reflectance: 0.1, ..default() })
}

fn glass(materials: &mut Assets<StandardMaterial>, hex: &str, alpha: f32) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: Srgba::hex(hex).unwrap().with_alpha(alpha).into(),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        double_sided: true,
        cull_mode: None,
        ..default()
    })
}

pub fn setup(mut commands: Commands, assets: Res<AssetServer>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let grass = flat(&mut materials, GRASS);
    commands.spawn((Mesh3d(meshes.add(Plane3d::default().mesh().size(GROUND, GROUND))), MeshMaterial3d(grass), NotShadowCaster));
    let colormap: Handle<Image> = assets.load("town/Textures/colormap.png");
    let house = materials.add(StandardMaterial {
        base_color_texture: Some(colormap),
        perceptual_roughness: 0.9,
        reflectance: 0.2,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    commands.insert_resource(Palette {
        house,
        yard: flat(&mut materials, YARD),
        road: flat(&mut materials, ROAD),
        road_edge: flat(&mut materials, ROAD_EDGE),
        ok: glass(&mut materials, "#7dff8a", 0.45),
        bad: glass(&mut materials, "#ff5a4a", 0.5),
        node: glass(&mut materials, "#ffffff", 0.8),
        hot: glass(&mut materials, "#ffd84a", 0.9),
    });
}

fn ground(triangles: impl IntoIterator<Item = [Vec2; 3]>, y: f32) -> Mesh {
    let mut positions = Vec::new();
    for [a, b, c] in triangles {
        let (a, mut b, mut c) = (Vec3::new(a.x, y, a.y), Vec3::new(b.x, y, b.y), Vec3::new(c.x, y, c.y));
        if (b - a).cross(c - a).y < 0.0 {
            std::mem::swap(&mut b, &mut c);
        }
        positions.extend([a.to_array(), b.to_array(), c.to_array()]);
    }
    let count = positions.len();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; count])
        .with_inserted_indices(Indices::U32((0..count as u32).collect()))
}

/// A box with the footprint `quad`, from `y0` to `y1`.
fn prism(quad: &[Vec2; 4], y0: f32, y1: f32) -> Mesh {
    let at = |p: Vec2, y: f32| [p.x, y, p.y];
    let mut positions = vec![at(quad[0], y1), at(quad[1], y1), at(quad[2], y1), at(quad[0], y1), at(quad[2], y1), at(quad[3], y1)];
    for k in 0..4 {
        let (a, b) = (quad[k], quad[(k + 1) % 4]);
        positions.extend([at(a, y0), at(b, y0), at(b, y1), at(a, y0), at(b, y1), at(a, y1)]);
    }
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.compute_flat_normals();
    mesh
}

/// Bilinear map of the unit frame (x and z from -0.5 to 0.5) into the footprint.
fn map(quad: &[Vec2; 4], p: Vec3) -> Vec3 {
    let (u, v) = (p.x + 0.5, p.z + 0.5);
    let xz = quad[0].lerp(quad[1], u).lerp(quad[3].lerp(quad[2], u), v);
    Vec3::new(xz.x, p.y, xz.y)
}

pub fn units(
    mut commands: Commands,
    mut sandbox: ResMut<Sandbox>,
    mut cache: ResMut<PieceCache>,
    mut roots: ResMut<Roots>,
    palette: Res<Palette>,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for name in PIECES {
        cache.request(&assets, name);
    }
    if sandbox.dirty.is_empty() || !PIECES.iter().all(|name| cache.has(name)) {
        return;
    }
    let dirty: Vec<usize> = sandbox.dirty.drain().collect();
    for i in dirty {
        if let Some(root) = roots.units.remove(&i) {
            commands.entity(root).despawn();
        }
        let Some(unit) = sandbox.town.get(i) else { continue };
        let quad = unit.quad;
        let root = commands.spawn((Transform::default(), Visibility::default())).id();
        let yard = meshes.add(ground([[quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]]], 0.003));
        commands.spawn((Mesh3d(yard), MeshMaterial3d(palette.yard.clone()), NotShadowCaster, ChildOf(root)));
        let parts = pieces::parts(&sandbox.town, &sandbox.looks, sandbox.wfc, i);
        let mesh = cache.bake(&parts.0, |p| map(&quad, p));
        commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(palette.house.clone()), ChildOf(root)));
        roots.units.insert(i, root);
    }
}

pub fn roads(mut commands: Commands, mut sandbox: ResMut<Sandbox>, mut roots: ResMut<Roots>, palette: Res<Palette>, mut meshes: ResMut<Assets<Mesh>>) {
    if !sandbox.roads_dirty {
        return;
    }
    sandbox.roads_dirty = false;
    if let Some(root) = roots.roads.take() {
        commands.entity(root).despawn();
    }
    let root = commands.spawn((Transform::default(), Visibility::default())).id();
    roots.roads = Some(root);
    let net = &sandbox.roads;
    let mut parts: Vec<(Mesh, Handle<StandardMaterial>)> = Vec::new();
    for (e, _) in net.edges() {
        parts.push((net.ribbon(e, 0.07, -0.004), palette.road_edge.clone()));
        parts.push((net.ribbon(e, 0.0, 0.0), palette.road.clone()));
    }
    parts.extend(net.junctions(0.07, -0.004).into_iter().map(|m| (m, palette.road_edge.clone())));
    parts.extend(net.junctions(0.0, 0.0).into_iter().map(|m| (m, palette.road.clone())));
    for (mesh, material) in parts {
        commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(material), NotShadowCaster, ChildOf(root)));
    }
}

/// Spawns the preview shapes again when they change.
pub fn previews(
    mut commands: Commands,
    tools: Res<Tools>,
    palette: Res<Palette>,
    mut meshes: ResMut<Assets<Mesh>>,
    parts: Query<Entity, With<PreviewPart>>,
    mut last: Local<Vec<Shape>>,
) {
    if *last == tools.shapes {
        return;
    }
    *last = tools.shapes.clone();
    for entity in &parts {
        commands.entity(entity).despawn();
    }
    for shape in &tools.shapes {
        let (mesh, material) = match shape {
            Shape::Unit { quad, height, ok } => (prism(quad, 0.01, *height), if *ok { &palette.ok } else { &palette.bad }),
            Shape::Ribbon { points, ok } => (roads::ribbon(points, roads::HALF, 0.03), if *ok { &palette.ok } else { &palette.bad }),
            Shape::Doomed { points } => (roads::ribbon(points, roads::HALF + 0.05, 0.04), &palette.bad),
            Shape::Node { at, hot } => {
                let mesh = Mesh::from(Circle::new(0.35)).rotated_by(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)).translated_by(Vec3::new(at.x, 0.06, at.y));
                (mesh, if *hot { &palette.hot } else { &palette.node })
            }
        };
        commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(material.clone()), NotShadowCaster, PreviewPart));
    }
}
