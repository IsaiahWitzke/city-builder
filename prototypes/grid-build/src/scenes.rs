use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::bake::PieceCache;
use crate::camera::OrbitCamera;
use crate::cases::{walls, Group, Placed};
use crate::grid::{Board, Grid, Key, FAMILIES, KINDS};
use crate::library::{Pieces, Slot};
use crate::render::{self, Cells, Materials};

/// Press and release closer than this (pixels) is a click; farther is a camera drag.
const CLICK: f32 = 5.0;
const SLOT_SPACING: f32 = 3.2;
const PATTERNS_PER_ROW: usize = 5;
const ROW_DEPTH: i32 = 6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SceneKind {
    Catalog,
    Sandbox,
}

impl SceneKind {
    pub fn name(self) -> &'static str {
        match self {
            SceneKind::Catalog => "catalog",
            SceneKind::Sandbox => "sandbox",
        }
    }

    pub fn camera(self) -> OrbitCamera {
        match self {
            SceneKind::Catalog => OrbitCamera { focus: Vec3::new(0.0, 0.5, 1.0), yaw: 0.0, pitch: 58f32.to_radians(), distance: 30.0 },
            SceneKind::Sandbox => OrbitCamera { focus: Vec3::new(0.0, 0.5, 0.0), yaw: 25f32.to_radians(), pitch: 50f32.to_radians(), distance: 16.0 },
        }
    }
}

#[derive(Resource)]
pub struct Scenes {
    pub active: SceneKind,
    pub catalog: Board,
    pub sandbox: Board,
    pub key: Key,
    pub hovered: Option<IVec2>,
    pressed: [Option<Vec2>; 2],
}

impl Scenes {
    pub fn new(active: SceneKind, demo: bool) -> Self {
        let mut sandbox = Board::new(Grid::new(IVec2::splat(12), Vec2::splat(-5.5)));
        if demo {
            fill_demo(&mut sandbox);
        }
        Scenes {
            active,
            catalog: catalog_board(),
            sandbox,
            key: Key { family: 0, kind: 0 },
            hovered: None,
            pressed: [None; 2],
        }
    }

    pub fn board(&self) -> &Board {
        match self.active {
            SceneKind::Catalog => &self.catalog,
            SceneKind::Sandbox => &self.sandbox,
        }
    }
}

const A: Key = Key { family: 0, kind: 0 };
const B: Key = Key { family: 1, kind: 2 };
const C: Key = Key { family: 2, kind: 0 };

/// Small patterns that use the slots together. Points are relative to the pattern's corner.
pub fn patterns() -> Vec<(&'static str, Vec<(IVec2, Key)>)> {
    let p = |x, y| IVec2::new(x, y);
    let all = |points: &[IVec2], key| points.iter().map(|&q| (q, key)).collect::<Vec<_>>();
    vec![
        ("single", all(&[p(0, 0)], A)),
        ("row of 3", all(&[p(0, 0), p(1, 0), p(2, 0)], A)),
        ("L", all(&[p(0, 0), p(1, 0), p(2, 0), p(0, 1), p(0, 2)], A)),
        ("T", all(&[p(0, 0), p(1, 0), p(2, 0), p(1, 1), p(1, 2)], A)),
        ("plus", all(&[p(1, 0), p(0, 1), p(1, 1), p(2, 1), p(1, 2)], A)),
        ("2 x 2", all(&[p(0, 0), p(1, 0), p(0, 1), p(1, 1)], A)),
        ("diagonal", all(&[p(0, 0), p(1, 1)], A)),
        ("courtyard", all(&[p(0, 0), p(1, 0), p(2, 0), p(0, 1), p(2, 1), p(0, 2), p(1, 2), p(2, 2)], A)),
        ("party wall (type)", vec![(p(0, 0), A), (p(1, 0), B), (p(2, 0), B)]),
        ("party wall (family)", vec![(p(0, 0), A), (p(1, 0), A), (p(0, 1), C), (p(1, 1), C)]),
    ]
}

/// Pattern positions on the catalog board: the corner point, and the size in points. Rows of
/// `PATTERNS_PER_ROW`.
fn layout() -> Vec<(IVec2, IVec2)> {
    let mut x = 2;
    patterns()
        .iter()
        .enumerate()
        .map(|(i, (_, points))| {
            if i % PATTERNS_PER_ROW == 0 {
                x = 2;
            }
            let size = points.iter().fold(IVec2::ZERO, |m, (q, _)| m.max(*q)) + IVec2::ONE;
            let at = IVec2::new(x, 1 + (i / PATTERNS_PER_ROW) as i32 * ROW_DEPTH);
            x += size.x + 3;
            (at, size)
        })
        .collect()
}

fn catalog_board() -> Board {
    let layout = layout();
    let right = layout.iter().map(|(at, size)| at.x + size.x).max().unwrap() + 2;
    let bottom = layout.iter().map(|(at, size)| at.y + size.y).max().unwrap() + 2;
    let size = IVec2::new(right, bottom);
    let mut board = Board::new(Grid::new(size, -(size - IVec2::ONE).as_vec2() * 0.5 + Vec2::new(0.0, 2.0)));
    for ((_, points), (at, _)) in patterns().into_iter().zip(layout) {
        for (q, key) in points {
            board.set(at + q, Some(key));
        }
    }
    board
}

/// A town of patterns in the sandbox for screenshots.
fn fill_demo(board: &mut Board) {
    let fill = |board: &mut Board, points: &[(i32, i32)], key: Key| {
        for &(x, y) in points {
            board.set(IVec2::new(x, y), Some(key));
        }
    };
    fill(board, &[(1, 1), (2, 1), (3, 1), (4, 1), (1, 2), (1, 3), (1, 4)], A);
    fill(board, &[(5, 1), (6, 1)], B);
    fill(board, &[(7, 1), (8, 1), (9, 1), (8, 2), (8, 3)], C);
    fill(board, &[(3, 3), (4, 3), (3, 4), (4, 4)], Key { family: 1, kind: 1 });
    fill(board, &[(6, 4), (7, 5), (6, 6), (7, 6), (8, 6), (9, 6), (9, 7), (9, 8)], Key { family: 2, kind: 4 });
    fill(board, &[(2, 7), (3, 7), (4, 7), (2, 8), (4, 8), (2, 9), (3, 9), (4, 9)], Key { family: 0, kind: 3 });
}

#[derive(Component)]
pub struct SceneExtra;

/// A UI label that follows a point in the world.
#[derive(Component)]
pub struct Label(pub Vec3);

fn spawn_label(commands: &mut Commands, text: &str, at: Vec3) {
    commands.spawn((
        SceneExtra,
        Label(at),
        Text::new(text),
        TextFont { font_size: 13.0.into(), ..default() },
        TextColor(Color::srgb(0.1, 0.1, 0.12)),
        Node { position_type: PositionType::Absolute, ..default() },
    ));
}

/// The world position of slot `i` in the catalog's slot row (the center of its standard cell).
pub fn slot_position(i: usize) -> Vec2 {
    Vec2::new((i as f32 - (Slot::ALL.len() - 1) as f32 * 0.5) * SLOT_SPACING, -6.5)
}

/// Spawns the catalog extras again when the scene or the library changes: each slot alone in a
/// standard cell, and the labels.
pub fn extras(
    mut commands: Commands,
    scenes: Res<Scenes>,
    pieces: Res<Pieces>,
    mut cache: ResMut<PieceCache>,
    mut materials: ResMut<Materials>,
    mut standard: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    assets: Res<AssetServer>,
    existing: Query<Entity, With<SceneExtra>>,
    mut built: Local<Option<(SceneKind, u32)>>,
) {
    let state = (scenes.active, pieces.version);
    if *built == Some(state) || !render::ready(&mut cache, &assets, &pieces.library) {
        return;
    }
    *built = Some(state);
    for entity in &existing {
        commands.entity(entity).despawn();
    }
    if scenes.active != SceneKind::Catalog {
        return;
    }
    let key = Key { family: 0, kind: 0 };
    for (i, slot) in Slot::ALL.into_iter().enumerate() {
        let at = slot_position(i);
        let placed = [Placed { slot, group: if slot == Slot::PartyWallHalf { Group::Party } else if slot.name().starts_with("roof") { crate::cases::roof(key) } else { walls(key) }, frame: default() }];
        let parts = render::parts_by_group(&placed, &pieces.library);
        let root = render::spawn_parts(&mut commands, &cache, &mut materials, &mut standard, &mut meshes, parts, |p| Vec3::new(p.x + at.x, p.y, p.z + at.y));
        commands.entity(root).insert(SceneExtra);
        spawn_label(&mut commands, slot.name(), Vec3::new(at.x - 0.6, 0.0, at.y + 0.9));
    }
    let board = &scenes.catalog;
    for ((name, _), (at, size)) in patterns().into_iter().zip(layout()) {
        let corner = board.grid.position(at);
        spawn_label(&mut commands, name, Vec3::new(corner.x + (size.x - 1) as f32 * 0.5 - 0.6, 0.0, corner.y + size.y as f32 + 0.2));
    }
}

pub fn place_labels(mut labels: Query<(&Label, &mut Node)>, cameras: Query<(&Camera, &GlobalTransform)>) {
    let Ok((camera, transform)) = cameras.single() else { return };
    for (label, mut node) in &mut labels {
        if let Ok(p) = camera.world_to_viewport(transform, label.0) {
            node.left = Val::Px(p.x);
            node.top = Val::Px(p.y);
        }
    }
}

pub fn switch(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut scenes: ResMut<Scenes>,
    mut cells: ResMut<Cells>,
    mut cameras: Query<&mut OrbitCamera>,
) {
    if !keys.just_pressed(KeyCode::Tab) {
        return;
    }
    scenes.active = match scenes.active {
        SceneKind::Catalog => SceneKind::Sandbox,
        SceneKind::Sandbox => SceneKind::Catalog,
    };
    cells.reset(&mut commands);
    for mut camera in &mut cameras {
        *camera = scenes.active.camera();
    }
}

fn ground(ray: Ray3d) -> Option<Vec2> {
    if ray.direction.y >= -1e-4 {
        return None;
    }
    let p = ray.get_point(-ray.origin.y / ray.direction.y);
    Some(Vec2::new(p.x, p.z))
}

/// Sandbox: click to fill the nearest point with the current key, right click to empty it.
pub fn edit(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    mut scenes: ResMut<Scenes>,
    mut cells: ResMut<Cells>,
) {
    for (k, key) in [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5].into_iter().enumerate() {
        if keys.just_pressed(key) {
            scenes.key.kind = k as u8;
        }
    }
    if keys.just_pressed(KeyCode::KeyG) {
        scenes.key.family = (scenes.key.family + 1) % FAMILIES.len() as u8;
    }
    if scenes.active != SceneKind::Sandbox {
        scenes.hovered = None;
        return;
    }
    if keys.just_pressed(KeyCode::KeyX) {
        scenes.sandbox.clear();
        let all: Vec<IVec2> = scenes.sandbox.grid.cells().collect();
        cells.dirty.extend(all);
    }

    let Ok(window) = windows.single() else { return };
    let Ok((camera, transform)) = cameras.single() else { return };
    let cursor = window.cursor_position();
    let at = cursor.and_then(|c| camera.viewport_to_world(transform, c).ok()).and_then(ground);
    let hovered = at.map(|p| scenes.sandbox.grid.nearest_point(p)).filter(|&p| scenes.sandbox.grid.fillable(p));
    if scenes.hovered != hovered {
        scenes.hovered = hovered;
    }

    let mut clicks = [false; 2];
    for (k, button) in [(0, MouseButton::Left), (1, MouseButton::Right)] {
        if mouse.just_pressed(button) {
            scenes.pressed[k] = cursor;
        }
        if mouse.just_released(button) {
            clicks[k] = matches!((scenes.pressed[k], cursor), (Some(a), Some(b)) if a.distance(b) < CLICK);
            scenes.pressed[k] = None;
        }
    }
    let Some(p) = hovered else { return };
    let value = if clicks[0] {
        Some(Some(scenes.key))
    } else if clicks[1] {
        Some(None)
    } else {
        None
    };
    if let Some(value) = value
        && scenes.sandbox.set(p, value) {
            cells.mark_around(&scenes.sandbox, p);
        }
}

/// Faint grid lines, the hovered point, and the standard cells of the slot row.
pub fn lines(mut gizmos: Gizmos, scenes: Res<Scenes>) {
    let grid = &scenes.board().grid;
    let line = Color::srgba(1.0, 1.0, 1.0, 0.25);
    let y = 0.01;
    for i in 0..grid.size.x {
        let (a, b) = (grid.position(IVec2::new(i, 0)), grid.position(IVec2::new(i, grid.size.y - 1)));
        gizmos.line(Vec3::new(a.x, y, a.y), Vec3::new(b.x, y, b.y), line);
    }
    for j in 0..grid.size.y {
        let (a, b) = (grid.position(IVec2::new(0, j)), grid.position(IVec2::new(grid.size.x - 1, j)));
        gizmos.line(Vec3::new(a.x, y, a.y), Vec3::new(b.x, y, b.y), line);
    }
    if let Some(p) = scenes.hovered {
        let at = grid.position(p);
        let color = if scenes.board().key(p).is_some() { Color::srgb(1.0, 0.4, 0.3) } else { Color::srgb(1.0, 0.9, 0.3) };
        gizmos.circle(Isometry3d::new(Vec3::new(at.x, 0.02, at.y), Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)), 0.2, color);
    }
    if scenes.active == SceneKind::Catalog {
        for (i, slot) in Slot::ALL.into_iter().enumerate() {
            let c = slot_position(i);
            let corners = [Vec2::new(-0.5, -0.5), Vec2::new(0.5, -0.5), Vec2::new(0.5, 0.5), Vec2::new(-0.5, 0.5)];
            for k in 0..4 {
                let (a, b) = (c + corners[k], c + corners[(k + 1) % 4]);
                gizmos.line(Vec3::new(a.x, y, a.y), Vec3::new(b.x, y, b.y), Color::WHITE);
                if slot.filled()[k] {
                    let at = c + corners[k];
                    gizmos.sphere(Isometry3d::from_translation(Vec3::new(at.x, 0.05, at.y)), 0.07, Color::srgb(0.9, 0.2, 0.2));
                }
            }
        }
    }
}

pub fn key_name(key: Key) -> String {
    format!("{} ({} family)", KINDS[key.kind as usize], FAMILIES[key.family as usize])
}
