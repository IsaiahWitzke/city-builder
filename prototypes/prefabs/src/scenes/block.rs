use bevy::asset::RenderAssetUsages;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::{in_scene, Ctx, SceneKind, ROAD, YARD};
use crate::bake::PieceCache;
use crate::block::{outward, Block, Roof};
use crate::kit::Pack;
use crate::pieces::{self, Module, MATERIAL_NAMES, PIECES};
use crate::SceneStatus;

const CORNERS: [Vec2; 4] = [Vec2::new(-4.8, -4.2), Vec2::new(4.6, -4.6), Vec2::new(5.0, 4.4), Vec2::new(-4.4, 4.7)];
const BULGES: [f32; 4] = [0.5, -0.35, 0.45, 0.3];
const COUNTS: [usize; 4] = [7, 6, 7, 6];
/// Corner 0, side 0, corner 1, side 1, and so on.
const START: [u8; 30] = [2, 2, 2, 2, 3, 3, 2, 1, 1, 2, 2, 1, 3, 1, 2, 0, 1, 2, 2, 0, 3, 2, 2, 3, 3, 3, 2, 1, 1, 2];
const ROAD_WIDTH: f32 = 1.1;
const GARDEN: &str = "#6fae5c";

#[derive(Resource)]
pub struct BlockState {
    block: Block,
    heights: Vec<u8>,
    looks: Vec<Module>,
    wfc: bool,
    deformed: bool,
    seed: u64,
    roots: Vec<Entity>,
    dirty: Vec<bool>,
    house: Handle<StandardMaterial>,
    yard: Handle<StandardMaterial>,
    garden: Handle<StandardMaterial>,
    hovered: Option<usize>,
}

impl BlockState {
    fn all_dirty(&mut self) {
        self.dirty.iter_mut().for_each(|d| *d = true);
    }

    fn change(&mut self, i: usize, delta: i32) {
        let height = (self.heights[i] as i32 + delta).clamp(0, 3) as u8;
        if height == self.heights[i] {
            return;
        }
        self.heights[i] = height;
        let old = self.looks.clone();
        self.looks = pieces::solve(&self.block, &self.heights, Some((&old, i)), self.seed);
        let mut touched = vec![i];
        touched.extend((0..old.len()).filter(|&j| old[j] != self.looks[j]));
        for j in touched {
            for k in [self.block.prev(j), j, self.block.next(j)] {
                self.dirty[k] = true;
            }
        }
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (keys, clicks, build, status).chain().run_if(resource_exists::<BlockState>).run_if(in_scene(SceneKind::Block)),
    );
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

fn fan(points: &[Vec2]) -> Vec<[Vec2; 3]> {
    let center = points.iter().copied().sum::<Vec2>() / points.len() as f32;
    (0..points.len()).map(|k| [center, points[k], points[(k + 1) % points.len()]]).collect()
}

fn road_ring(outline: &[Vec2]) -> Vec<[Vec2; 3]> {
    let n = outline.len();
    let outer: Vec<Vec2> = (0..n)
        .map(|k| {
            let (prev, here, next) = (outline[(k + n - 1) % n], outline[k], outline[(k + 1) % n]);
            let (a, b) = (outward(here - prev), outward(next - here));
            let miter = (a + b).normalize();
            here + miter * ROAD_WIDTH / miter.dot(b).max(0.5)
        })
        .collect();
    (0..n).flat_map(|k| {
        let j = (k + 1) % n;
        [[outline[k], outline[j], outer[j]], [outline[k], outer[j], outer[k]]]
    })
    .collect()
}

/// The cell's frame as a rigid placement: center of the footprint, +Z to the road.
fn frame(quad: &[Vec2; 4]) -> (Vec3, Quat) {
    let center = quad.iter().copied().sum::<Vec2>() / 4.0;
    let front = (quad[2] + quad[3] - quad[0] - quad[1]).normalize();
    (Vec3::new(center.x, 0.0, center.y), Quat::from_rotation_y(front.x.atan2(front.y)))
}

fn map(quad: &[Vec2; 4], deformed: bool, p: Vec3) -> Vec3 {
    if deformed {
        let (u, v) = (p.x + 0.5, p.z + 0.5);
        let xz = quad[0].lerp(quad[1], u).lerp(quad[3].lerp(quad[2], u), v);
        Vec3::new(xz.x, p.y, xz.y)
    } else {
        let (center, rotation) = frame(quad);
        center + rotation * p
    }
}

fn inside(quad: &[Vec2; 4], p: Vec2) -> bool {
    let sides: Vec<f32> = (0..4).map(|k| (quad[(k + 1) % 4] - quad[k]).perp_dot(p - quad[k])).collect();
    sides.iter().all(|&s| s >= 0.0) || sides.iter().all(|&s| s <= 0.0)
}

pub fn spawn(ctx: &mut Ctx, root: Entity) {
    let block = Block::new(CORNERS, BULGES, COUNTS);
    assert_eq!(block.cells.len(), START.len());
    ctx.town_grass(root);

    let road = ctx.flat(ROAD);
    let mesh = ctx.meshes.add(ground(road_ring(&block.outline), 0.001));
    ctx.commands.spawn((Mesh3d(mesh), MeshMaterial3d(road), NotShadowCaster, ChildOf(root)));
    let yard = ctx.flat(YARD);
    let mesh = ctx.meshes.add(ground(fan(&block.court), 0.002));
    ctx.commands.spawn((Mesh3d(mesh), MeshMaterial3d(yard.clone()), NotShadowCaster, ChildOf(root)));
    let center = block.court.iter().copied().sum::<Vec2>() / block.court.len() as f32;
    ctx.commands.spawn((
        Pack::Avramania.scene(&ctx.assets, "mdvl_village_well_01"),
        Transform::from_xyz(center.x, 0.0, center.y).with_scale(Vec3::splat(Pack::Avramania.scale())),
        ChildOf(root),
    ));

    let colormap: Handle<Image> = ctx.assets.load("town/Textures/colormap.png");
    let house = ctx.materials.add(StandardMaterial {
        base_color_texture: Some(colormap),
        perceptual_roughness: 0.9,
        reflectance: 0.2,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let garden = ctx.flat(GARDEN);
    let roots = (0..block.cells.len()).map(|_| ctx.commands.spawn((Transform::default(), Visibility::default(), ChildOf(root))).id()).collect();

    let seed = ctx.args.seed;
    let mut heights = START.to_vec();
    let mut looks = pieces::solve(&block, &heights, None, seed);
    for &(i, delta) in &ctx.args.clicks {
        heights[i] = (heights[i] as i32 + delta).clamp(0, 3) as u8;
        looks = pieces::solve(&block, &heights, Some((&looks, i)), seed);
    }
    let dirty = vec![true; block.cells.len()];
    ctx.commands.insert_resource(BlockState {
        block,
        heights,
        looks,
        wfc: ctx.args.wfc,
        deformed: !ctx.args.rectangular,
        seed,
        roots,
        dirty,
        house,
        yard,
        garden,
        hovered: None,
    });
    ctx.commands.insert_resource(SceneStatus(String::new()));
}

fn keys(keys: Res<ButtonInput<KeyCode>>, mut state: ResMut<BlockState>) {
    if keys.just_pressed(KeyCode::KeyR) {
        state.deformed = !state.deformed;
        state.all_dirty();
    }
    if keys.just_pressed(KeyCode::KeyC) {
        state.wfc = !state.wfc;
        state.all_dirty();
    }
    if keys.just_pressed(KeyCode::KeyN) {
        state.seed += 1;
        state.looks = pieces::solve(&state.block, &state.heights, None, state.seed);
        state.all_dirty();
    }
}

fn pick(state: &BlockState, ray: Ray3d) -> Option<usize> {
    let cells = &state.block.cells;
    for step in 0..4000 {
        let p = ray.get_point(step as f32 * 0.04);
        let xz = Vec2::new(p.x, p.z);
        if p.y < 0.0 {
            return (0..cells.len()).find(|&i| inside(&cells[i].quad, xz));
        }
        let hit = (0..cells.len()).find(|&i| {
            let h = state.heights[i];
            h > 0 && p.y <= h as f32 + 0.6 && inside(&cells[i].quad, xz)
        });
        if hit.is_some() {
            return hit;
        }
    }
    None
}

fn clicks(
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    mut state: ResMut<BlockState>,
    mut pressed: Local<[Option<Vec2>; 2]>,
) {
    let Ok(window) = windows.single() else { return };
    let Ok((camera, transform)) = cameras.single() else { return };
    let cursor = window.cursor_position();
    let hovered = cursor.and_then(|c| camera.viewport_to_world(transform, c).ok()).and_then(|ray| pick(&state, ray));
    if state.hovered != hovered {
        state.hovered = hovered;
    }
    for (k, button, delta) in [(0, MouseButton::Left, 1), (1, MouseButton::Right, -1)] {
        if mouse.just_pressed(button) {
            pressed[k] = cursor;
        }
        if mouse.just_released(button) {
            let still = matches!((pressed[k], cursor), (Some(a), Some(b)) if a.distance(b) < 5.0);
            if let (true, Some(i)) = (still, hovered) {
                state.change(i, delta);
            }
            pressed[k] = None;
        }
    }
}

fn build(
    mut commands: Commands,
    mut state: ResMut<BlockState>,
    mut cache: ResMut<PieceCache>,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for name in PIECES {
        cache.request(&assets, name);
    }
    if !state.dirty.contains(&true) || !PIECES.iter().all(|name| cache.has(name)) {
        return;
    }
    let state = &mut *state;
    for i in 0..state.dirty.len() {
        if !std::mem::take(&mut state.dirty[i]) {
            continue;
        }
        let root = state.roots[i];
        commands.entity(root).despawn_related::<Children>();
        let cell = &state.block.cells[i];
        let quad = cell.quad;
        let deformed = state.deformed;
        let garden = cell.corner && state.heights[i] == 0;
        let material = if garden { state.garden.clone() } else { state.yard.clone() };
        let mesh = meshes.add(ground([[quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]]], 0.003));
        commands.spawn((Mesh3d(mesh), MeshMaterial3d(material), NotShadowCaster, ChildOf(root)));

        let parts = pieces::parts(&state.block, &state.heights, &state.looks, state.wfc, i);
        if !parts.pieces.is_empty() {
            let mesh = cache.bake(&parts.pieces, |p| map(&quad, deformed, p));
            commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(state.house.clone()), ChildOf(root)));
        }
        let (_, rotation) = frame(&quad);
        for (pack, name, transform) in parts.props {
            let placed = Transform::from_translation(map(&quad, deformed, transform.translation))
                .with_rotation(rotation * transform.rotation)
                .with_scale(transform.scale);
            commands.spawn((pack.scene(&assets, name), placed, ChildOf(root)));
        }
    }
}

fn status(state: Res<BlockState>, mut status: ResMut<SceneStatus>) {
    if !state.is_changed() {
        return;
    }
    let pieces = if state.wfc { format!("WFC, seed {} (N: new seed)", state.seed) } else { "lookup table".into() };
    let footprints = if state.deformed { "deformed" } else { "rectangular" };
    let hover = match state.hovered {
        Some(i) => {
            let roof = match state.block.roof(&state.heights, i) {
                Roof::None => "no roof",
                Roof::AlongX => "ridge parallel to the road",
                Roof::AlongZ => "gable to the road",
                Roof::Turn => "roof turns the corner",
            };
            let look = state.looks[i];
            let wfc = if state.wfc && state.heights[i] > 0 {
                format!(
                    ", {}{}{}{}",
                    MATERIAL_NAMES[look.material()],
                    if look.small_windows() { ", small windows" } else { "" },
                    if look.chimney() { ", chimney" } else { "" },
                    if look.seam() { ", seam to next" } else { "" },
                )
            } else {
                String::new()
            };
            format!("cell {i}: {} storeys, {roof}{wfc}", state.heights[i])
        }
        None => "-".into(),
    };
    status.0 = format!("Pieces (C): {pieces}   Footprints (R): {footprints}   Hover: {hover}");
}
