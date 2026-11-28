use bevy::pbr::ExtendedMaterial;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::geom::house::{PartKind, build_view};
use crate::materials::*;
use crate::mesh::{beam_mesh, panel_mesh};
use crate::settings::{GeometryKey, Settings, linear};

#[derive(Component)]
pub struct SceneRoot;

#[derive(Resource, Default)]
pub struct Built {
    key: Option<GeometryKey>,
    underlays: Vec<Handle<PlainMaterial>>,
    pub rebuilt: bool,
}

fn underlay_color(s: &Settings) -> Color {
    Color::LinearRgba(LinearRgba::from_vec3(linear(s.tile.color) * 0.55))
}

fn beam_color(s: &Settings) -> Color {
    let c = s.beam.color;
    Color::srgb_u8(c[0], c[1], c[2])
}

pub fn scale_factor(windows: &Query<&Window, With<PrimaryWindow>>) -> f32 {
    windows.single().map(|w| w.scale_factor()).unwrap_or(1.0)
}

#[allow(clippy::too_many_arguments)]
pub fn rebuild(
    mut commands: Commands,
    settings: Res<Settings>,
    mut built: ResMut<Built>,
    roots: Query<Entity, With<SceneRoot>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut wood: ResMut<Assets<WoodMaterial>>,
    mut plaster: ResMut<Assets<PlasterMaterial>>,
    mut tiles: ResMut<Assets<TileMaterial>>,
    mut plain_materials: ResMut<Assets<PlainMaterial>>,
) {
    built.rebuilt = false;
    let key = settings.geometry_key();
    if built.key.as_ref() == Some(&key) {
        return;
    }
    built.key = Some(key);
    built.rebuilt = true;
    built.underlays.clear();
    for root in &roots {
        commands.entity(root).despawn();
    }
    let s = &*settings;
    let power = s.beam.power as f64;
    let wood_shared = WoodShared::new(s);
    let plaster_shared = PlasterShared::new(s);
    let tile_shared = TileShared::new(s, scale_factor(&windows));
    let root = commands.spawn((SceneRoot, Transform::default(), Visibility::default())).id();
    for part in build_view(s.view, s.build_params(), s.beam_shape(), s.beam.compare) {
        let mut entity = commands.spawn((part.transform, ChildOf(root)));
        match part.kind {
            PartKind::Wood { shape, normals, planks, seed } => {
                entity.insert(Mesh3d(meshes.add(beam_mesh(&shape, normals, power))));
                if s.wood.on {
                    let own = WoodOwn {
                        offset: Vec3::new((seed * 1.37) as f32, (seed * 2.11) as f32, (seed * 3.73) as f32),
                        plank_on: if planks { 1.0 } else { 0.0 },
                        beam_half: Vec2::new(shape.width as f32 / 2.0, shape.height as f32 / 2.0),
                    };
                    let base = StandardMaterial { perceptual_roughness: s.beam.roughness, ..default() };
                    entity.insert(MeshMaterial3d(wood.add(ExtendedMaterial { base, extension: WoodExt { shared: wood_shared, own } })));
                } else {
                    entity.insert(MeshMaterial3d(plain_materials.add(plain(beam_color(s), s.beam.roughness))));
                }
            }
            PartKind::Plaster { poly, z, seed } => {
                let base = StandardMaterial { perceptual_roughness: 0.95, ..default() };
                let own = PlasterOwn::new(&poly, seed);
                entity.insert((Mesh3d(meshes.add(panel_mesh(&poly, z))), MeshMaterial3d(plaster.add(ExtendedMaterial { base, extension: PlasterExt { shared: plaster_shared, own } }))));
            }
            PartKind::Tile { shape, grid, row } => {
                let own = TileOwn {
                    grid: if grid { 1.0 } else { 0.0 },
                    row_mode: if row.is_some() { 1.0 } else { 0.0 },
                    row_index: row.unwrap_or(0.0) as f32,
                    row_half: shape.length as f32 / 2.0,
                    row_height: if row.is_some() { shape.width as f32 } else { 0.0 },
                };
                let base = StandardMaterial { perceptual_roughness: 0.85, alpha_mode: AlphaMode::Mask(0.5), ..default() };
                let mesh = beam_mesh(&shape, crate::geom::beam::NormalMode::Weighted, power);
                entity.insert((Mesh3d(meshes.add(mesh)), MeshMaterial3d(tiles.add(ExtendedMaterial { base, extension: TileExt { shared: tile_shared, own } }))));
            }
            PartKind::Underlay { shape } => {
                let handle = plain_materials.add(plain(underlay_color(s), 0.9));
                built.underlays.push(handle.clone());
                let mesh = beam_mesh(&shape, crate::geom::beam::NormalMode::Weighted, power);
                entity.insert((Mesh3d(meshes.add(mesh)), MeshMaterial3d(handle)));
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn update_materials(
    settings: Res<Settings>,
    built: Res<Built>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut wood: ResMut<Assets<WoodMaterial>>,
    mut plaster: ResMut<Assets<PlasterMaterial>>,
    mut tiles: ResMut<Assets<TileMaterial>>,
    mut plain_materials: ResMut<Assets<PlainMaterial>>,
) {
    if !settings.is_changed() || built.rebuilt {
        return;
    }
    let s = &*settings;
    let wood_shared = WoodShared::new(s);
    for (_, m) in wood.iter_mut() {
        m.extension.shared = wood_shared;
        m.base.perceptual_roughness = s.beam.roughness;
    }
    let plaster_shared = PlasterShared::new(s);
    for (_, m) in plaster.iter_mut() {
        m.extension.shared = plaster_shared;
    }
    let tile_shared = TileShared::new(s, scale_factor(&windows));
    for (_, m) in tiles.iter_mut() {
        m.extension.shared = tile_shared;
    }
    for handle in &built.underlays {
        if let Some(mut m) = plain_materials.get_mut(handle) {
            m.base.base_color = underlay_color(s);
        }
    }
}
