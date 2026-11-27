use bevy::math::Affine3A;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::camera::OrbitCamera;
use crate::cases::Placed;
use crate::grid::{Board, Grid, Key, FAMILIES, KINDS};
use crate::params::Tuning;
use crate::pieces::{Detail, Slot};
use crate::render::{self, Cells, Materials};
use crate::rng::Lcg;
use crate::roofs::RoofStyle;

/// Press and release closer than this (pixels) is a click; farther is a camera drag.
const CLICK: f32 = 5.0;
const SLOT_SPACING: f32 = 3.2;
const PATTERNS_PER_ROW: usize = 5;
const ROW_DEPTH: i32 = 6;
/// The Townscaper grid: triangles from the center to a side of the hexagon, their length, and the
/// relax steps.
const HEX_RADIUS: i32 = 6;
const HEX_SIDE: f32 = 2.0;
const RELAX_STEPS: usize = 60;
const SQUARE_SIZE: i32 = 24;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SceneKind {
    Catalog,
    Sandbox,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GridKind {
    Townscaper,
    Square,
}

impl SceneKind {
    pub fn camera(self) -> OrbitCamera {
        match self {
            SceneKind::Catalog => OrbitCamera { focus: Vec3::new(0.0, 0.5, 1.0), yaw: 0.0, pitch: 58f32.to_radians(), distance: 30.0 },
            SceneKind::Sandbox => OrbitCamera { focus: Vec3::new(0.0, 0.5, 0.0), yaw: 25f32.to_radians(), pitch: 55f32.to_radians(), distance: 28.0 },
        }
    }
}

#[derive(Resource)]
pub struct Scenes {
    pub active: SceneKind,
    pub catalog: Board,
    pub sandbox: Board,
    pub grid_kind: GridKind,
    pub roof_style: RoofStyle,
    pub seed: u64,
    demo: bool,
    pub key: Key,
    pub hovered: Option<usize>,
    pressed: [Option<Vec2>; 2],
}

impl Scenes {
    pub fn new(active: SceneKind, demo: bool, grid_kind: GridKind, seed: u64, roof_style: RoofStyle) -> Self {
        Scenes {
            active,
            catalog: catalog_board(),
            sandbox: sandbox_board(grid_kind, seed, demo),
            grid_kind,
            roof_style,
            seed,
            demo,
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

    fn rebuild_sandbox(&mut self) {
        self.sandbox = sandbox_board(self.grid_kind, self.seed, self.demo);
    }
}

fn sandbox_board(kind: GridKind, seed: u64, demo: bool) -> Board {
    let grid = match kind {
        GridKind::Townscaper => Grid::townscaper(HEX_RADIUS, HEX_SIDE, seed, RELAX_STEPS),
        GridKind::Square => Grid::square(IVec2::splat(SQUARE_SIZE), Vec2::splat(-(SQUARE_SIZE - 1) as f32 * 0.5)),
    };
    let mut board = Board::new(grid);
    if demo {
        fill_demo(&mut board, seed);
    }
    board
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

/// Pattern positions on the square catalog board: the corner point, and the size in points.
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
    let mut board = Board::new(Grid::square(size, -(size - IVec2::ONE).as_vec2() * 0.5 + Vec2::new(0.0, 2.0)));
    for ((_, points), (at, _)) in patterns().into_iter().zip(layout) {
        for (q, key) in points {
            let id = board.grid.square_point(at + q);
            board.set(id, Some(key));
        }
    }
    board
}

const DEMO_KEYS: [Key; 6] = [A, B, C, Key { family: 1, kind: 1 }, Key { family: 2, kind: 4 }, Key { family: 0, kind: 3 }];

/// A point that can be filled and has no filled neighbors, so a new building does not touch others.
fn lonely(board: &Board, p: usize) -> bool {
    board.grid.fillable(p) && board.key(p).is_none() && board.grid.neighbors(p).iter().all(|&q| board.key(q).is_none())
}

fn random_start(board: &Board, rng: &mut Lcg) -> Option<usize> {
    (0..80).map(|_| rng.below(board.grid.points.len())).find(|&p| lonely(board, p))
}

/// A 2-wide building: a chain of `length` cells, each entered through the cell edge opposite the one
/// it was left by, so it bends with the grid.
fn fill_strip(board: &mut Board, rng: &mut Lcg, key: Key, length: usize) {
    let Some(a) = random_start(board, rng) else { return };
    let options: Vec<usize> = board.grid.neighbors(a).iter().copied().filter(|&q| lonely(board, q)).collect();
    if options.is_empty() {
        return;
    }
    let b = options[rng.below(options.len())];
    let cells: Vec<usize> = board.grid.cells_around(a).iter().copied().filter(|&c| board.grid.cells[c].contains(&b)).collect();
    if cells.is_empty() {
        return;
    }
    let mut cell = cells[rng.below(cells.len())];
    let (mut a, mut b) = (a, b);
    let mut points = vec![a, b];
    for _ in 0..length {
        let c = board.grid.cells[cell];
        let ia = c.iter().position(|&p| p == a).unwrap();
        let ib = c.iter().position(|&p| p == b).unwrap();
        let (na, nb) = if (ia + 1) % 4 == ib { (c[(ia + 3) % 4], c[(ib + 1) % 4]) } else { (c[(ia + 1) % 4], c[(ib + 3) % 4]) };
        if !lonely(board, na) || !lonely(board, nb) {
            break;
        }
        points.extend([na, nb]);
        let next = board.grid.cells_around(na).iter().copied().find(|&g| g != cell && board.grid.cells[g].contains(&nb));
        (a, b) = (na, nb);
        match next {
            Some(g) => cell = g,
            None => break,
        }
    }
    if points.len() >= 4 {
        for p in points {
            board.set(p, Some(key));
        }
    }
}

/// A 1-wide building that mostly runs straight along grid lines.
fn fill_row(board: &mut Board, rng: &mut Lcg, key: Key, length: usize) {
    let Some(start) = random_start(board, rng) else { return };
    let mut points = vec![start];
    let mut previous: Option<usize> = None;
    let mut at = start;
    for _ in 1..length {
        let straight = previous.and_then(|p| board.grid.opposite(at, p)).filter(|_| rng.next() < 0.75);
        let options: Vec<usize> = board.grid.neighbors(at).iter().copied().filter(|&q| lonely(board, q) && !points.contains(&q)).collect();
        let next = match straight.filter(|q| options.contains(q)) {
            Some(q) => q,
            None if !options.is_empty() => options[rng.below(options.len())],
            None => break,
        };
        points.push(next);
        previous = Some(at);
        at = next;
    }
    for p in points {
        board.set(p, Some(key));
    }
}

/// A blob that grows in random directions.
fn fill_blob(board: &mut Board, rng: &mut Lcg, key: Key, size: usize) {
    let Some(start) = random_start(board, rng) else { return };
    board.set(start, Some(key));
    let mut members = vec![start];
    for _ in 0..40 {
        if members.len() >= size {
            break;
        }
        let from = members[rng.below(members.len())];
        let options: Vec<usize> = board.grid.neighbors(from).iter().copied().filter(|&q| board.grid.fillable(q) && board.key(q).is_none()).collect();
        if options.is_empty() {
            continue;
        }
        let next = options[rng.below(options.len())];
        board.set(next, Some(key));
        members.push(next);
    }
}

/// 2-wide strips, 1-wide rows, and a few blobs, with different keys, for screenshots.
fn fill_demo(board: &mut Board, seed: u64) {
    let mut rng = Lcg(seed.wrapping_mul(31).wrapping_add(7));
    for i in 0..10 {
        let length = 1 + rng.below(5);
        fill_strip(board, &mut rng, DEMO_KEYS[i % DEMO_KEYS.len()], length);
    }
    for i in 0..8 {
        let length = 2 + rng.below(5);
        fill_row(board, &mut rng, DEMO_KEYS[(i + 2) % DEMO_KEYS.len()], length);
    }
    for i in 0..4 {
        let size = 5 + rng.below(5);
        fill_blob(board, &mut rng, DEMO_KEYS[(i + 4) % DEMO_KEYS.len()], size);
    }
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

/// Spawns the catalog extras again when the scene or the parameters change: each slot alone in a
/// standard cell, and the labels.
pub fn extras(
    mut commands: Commands,
    scenes: Res<Scenes>,
    tuning: Res<Tuning>,
    mut materials: ResMut<Materials>,
    mut standard: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    existing: Query<Entity, With<SceneExtra>>,
    mut built: Local<Option<(SceneKind, u32)>>,
) {
    let state = (scenes.active, tuning.version);
    if *built == Some(state) {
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
        let placed = [Placed { slot, key, frame: Affine3A::IDENTITY, detail: Detail::preview(slot, &tuning.params) }];
        let root = render::spawn_placed(&mut commands, &placed, &tuning.params, &mut materials, &mut standard, &mut meshes, |p| Vec3::new(p.x + at.x, p.y, p.z + at.y));
        commands.entity(root).insert(SceneExtra);
        spawn_label(&mut commands, slot.name(), Vec3::new(at.x - 0.6, 0.0, at.y + 0.9));
    }
    let grid = &scenes.catalog.grid;
    for ((name, _), (at, size)) in patterns().into_iter().zip(layout()) {
        let corner = grid.points[grid.square_point(at)];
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

/// Sandbox: click to fill the nearest point with the current key, right click to empty it. `T`
/// switches the grid, `N` makes a new Townscaper grid, and `X` clears the points.
pub fn edit(
    mut commands: Commands,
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
    if keys.just_pressed(KeyCode::KeyR) {
        scenes.roof_style = match scenes.roof_style {
            RoofStyle::Simple => RoofStyle::Townscaper,
            RoofStyle::Townscaper => RoofStyle::Simple,
        };
        let board = match scenes.active {
            SceneKind::Catalog => &scenes.catalog,
            SceneKind::Sandbox => &scenes.sandbox,
        };
        cells.mark_all(board);
    }
    if scenes.active != SceneKind::Sandbox {
        scenes.hovered = None;
        return;
    }
    let new_grid = if keys.just_pressed(KeyCode::KeyT) {
        scenes.grid_kind = match scenes.grid_kind {
            GridKind::Townscaper => GridKind::Square,
            GridKind::Square => GridKind::Townscaper,
        };
        true
    } else if keys.just_pressed(KeyCode::KeyN) {
        scenes.seed += 1;
        true
    } else {
        false
    };
    if new_grid {
        scenes.rebuild_sandbox();
        scenes.hovered = None;
        cells.reset(&mut commands);
        cells.mark_all(&scenes.sandbox);
    }
    if keys.just_pressed(KeyCode::KeyX) {
        scenes.sandbox.clear();
        cells.mark_all(&scenes.sandbox);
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
        && scenes.sandbox.set(p, value)
    {
        cells.mark_all(&scenes.sandbox);
    }
}

/// Faint grid lines, the hovered point, and the standard cells of the slot row.
pub fn lines(mut gizmos: Gizmos, scenes: Res<Scenes>) {
    let grid = &scenes.board().grid;
    let line = Color::srgba(1.0, 1.0, 1.0, 0.25);
    let y = 0.01;
    for (a, b) in grid.edges() {
        let (a, b) = (grid.points[a], grid.points[b]);
        gizmos.line(Vec3::new(a.x, y, a.y), Vec3::new(b.x, y, b.y), line);
    }
    if let Some(p) = scenes.hovered {
        let at = grid.points[p];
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
