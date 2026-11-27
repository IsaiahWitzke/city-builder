use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::camera::CameraLock;
use crate::geom;
use crate::pieces::MATERIAL_NAMES;
use crate::placement;
use crate::roads::{self, Anchor, HALF};
use crate::sandbox::{Sandbox, MAX_STOREYS};
use crate::units::Roof;

/// Press and release closer than this (pixels) is a click; farther is a camera drag.
const CLICK: f32 = 5.0;
const DOUBLE_CLICK_SECONDS: f32 = 0.35;
const NODE_PICK: f32 = 0.6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    House,
    Road,
    Edit,
    Delete,
}

impl Tool {
    pub const ALL: [Tool; 4] = [Tool::House, Tool::Road, Tool::Edit, Tool::Delete];

    pub fn name(self) -> &'static str {
        match self {
            Tool::House => "House",
            Tool::Road => "Road",
            Tool::Edit => "Edit nodes",
            Tool::Delete => "Delete road",
        }
    }

    pub fn help(self) -> &'static str {
        match self {
            Tool::House => "Click: place a house unit, or +1 storey   Right click: -1 storey (0 removes)   R: turn (away from roads)",
            Tool::Road => "Click: add a point   Double-click or Enter: finish   Right click: remove last point   Esc: cancel",
            Tool::Edit => "Drag a node to move it. Houses stay where they are.",
            Tool::Delete => "Click a road to delete it.",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Shape {
    Unit { quad: [Vec2; 4], height: f32, ok: bool },
    Ribbon { points: Vec<Vec2>, ok: bool },
    Doomed { points: Vec<Vec2> },
    Node { at: Vec2, hot: bool },
}

#[derive(Resource)]
pub struct Tools {
    pub tool: Tool,
    pub angle: f32,
    draft: Vec<Vec2>,
    drag: Option<(usize, Vec2)>,
    pressed: [Option<Vec2>; 2],
    last_click: Option<(f32, Vec2)>,
    pub shapes: Vec<Shape>,
    pub status: String,
}

impl Default for Tools {
    fn default() -> Self {
        Tools { tool: Tool::House, angle: 0.0, draft: Vec::new(), drag: None, pressed: [None; 2], last_click: None, shapes: Vec::new(), status: String::new() }
    }
}

fn ground(ray: Ray3d) -> Option<Vec2> {
    if ray.direction.y >= -1e-4 {
        return None;
    }
    let p = ray.get_point(-ray.origin.y / ray.direction.y);
    Some(Vec2::new(p.x, p.z))
}

/// The first unit along the ray, as a box up to the ridge.
fn pick_unit(sandbox: &Sandbox, ray: Ray3d) -> Option<usize> {
    if ray.direction.y >= -1e-4 {
        return None;
    }
    let top = MAX_STOREYS as f32 + 0.8;
    let (t0, t1) = ((ray.origin.y - top).max(0.0) / -ray.direction.y, ray.origin.y / -ray.direction.y);
    let steps = ((t1 - t0) / 0.04).ceil() as usize;
    let town = &sandbox.town;
    for k in 0..=steps {
        let p = ray.get_point(t0 + (t1 - t0) * k as f32 / steps.max(1) as f32);
        let xz = Vec2::new(p.x, p.z);
        let hit = town.ids().find(|&i| {
            let unit = town.unit(i);
            p.y <= unit.height as f32 + 0.6 && geom::inside(&unit.quad, xz)
        });
        if hit.is_some() {
            return hit;
        }
    }
    None
}

fn describe(sandbox: &Sandbox, i: usize) -> String {
    let unit = sandbox.town.unit(i);
    let roof = match sandbox.town.roof(i) {
        Roof::AlongX => "ridge parallel to the front",
        Roof::AlongZ => "gable to the front",
        Roof::Turn => "roof turns the corner",
    };
    let look = if sandbox.wfc {
        let look = sandbox.looks.of[i];
        format!(
            ", {}{}{}",
            MATERIAL_NAMES[look.material],
            if look.small_windows { ", small windows" } else { "" },
            if look.chimney { ", chimney" } else { "" },
        )
    } else {
        String::new()
    };
    let walls = sandbox.town.neighbors(i).count();
    format!("House unit {i}: {} storeys, {roof}{look}, {walls} shared walls", unit.height)
}

pub fn input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    time: Res<Time>,
    mut tools: ResMut<Tools>,
    mut sandbox: ResMut<Sandbox>,
    mut lock: ResMut<CameraLock>,
) {
    for (key, tool) in [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4].into_iter().zip(Tool::ALL) {
        if keys.just_pressed(key) && tools.tool != tool {
            tools.tool = tool;
            tools.draft.clear();
        }
    }
    if keys.just_pressed(KeyCode::KeyR) {
        tools.angle += 15f32.to_radians();
    }
    if keys.just_pressed(KeyCode::KeyC) {
        sandbox.wfc = !sandbox.wfc;
        sandbox.mark_all();
    }
    if keys.just_pressed(KeyCode::KeyN) {
        sandbox.seed += 1;
        sandbox.resolve_all();
    }

    let Ok(window) = windows.single() else { return };
    let Ok((camera, transform)) = cameras.single() else { return };
    let cursor = window.cursor_position();
    let ray = cursor.and_then(|c| camera.viewport_to_world(transform, c).ok());
    let at = ray.and_then(ground);

    let mut clicks = [false; 2];
    for (k, button) in [(0, MouseButton::Left), (1, MouseButton::Right)] {
        if mouse.just_pressed(button) {
            tools.pressed[k] = cursor;
        }
        if mouse.just_released(button) {
            clicks[k] = matches!((tools.pressed[k], cursor), (Some(a), Some(b)) if a.distance(b) < CLICK);
            tools.pressed[k] = None;
        }
    }

    let mut shapes = Vec::new();
    let status;
    match tools.tool {
        Tool::House => {
            let hovered = ray.and_then(|r| pick_unit(&sandbox, r));
            if let Some(i) = hovered {
                status = describe(&sandbox, i);
                if clicks[0] {
                    sandbox.change_height(i, 1);
                }
                if clicks[1] {
                    sandbox.change_height(i, -1);
                }
            } else if let Some(p) = at {
                let preview = placement::preview(p, tools.angle, &sandbox.town, &sandbox.roads);
                let place = if preview.road { "front on a road" } else { "away from roads" };
                status = match preview.problem {
                    None => format!("Place: {place}, {} shared walls", preview.walls),
                    Some(problem) => format!("Cannot place: {problem}"),
                };
                if clicks[0] && preview.problem.is_none() {
                    sandbox.place(preview.quad);
                }
                shapes.push(Shape::Unit { quad: preview.quad, height: 1.0, ok: preview.problem.is_none() });
            } else {
                status = String::new();
            }
        }
        Tool::Road => {
            if keys.just_pressed(KeyCode::Escape) {
                tools.draft.clear();
            }
            if clicks[1] {
                tools.draft.pop();
            }
            let anchor = at.map(|p| sandbox.roads.anchor(p));
            let point = anchor.map(|a| sandbox.roads.anchor_point(a));
            let mut finish = keys.just_pressed(KeyCode::Enter);
            if clicks[0] {
                let now = time.elapsed_secs();
                let double = matches!((tools.last_click, cursor), (Some((t, c)), Some(p)) if now - t < DOUBLE_CLICK_SECONDS && c.distance(p) < 8.0);
                if double {
                    finish = true;
                    tools.last_click = None;
                } else if let (Some(p), Some(c)) = (point, cursor) {
                    tools.draft.push(p);
                    tools.last_click = Some((now, c));
                }
            }
            let mut points = tools.draft.clone();
            if !finish {
                points.extend(point);
            }
            points.dedup_by(|a, b| a.distance(*b) < 0.05);
            let ok = points.len() < 2 || sandbox.road_clear(&roads::curve(&points));
            if finish {
                if points.len() >= 2 && ok {
                    sandbox.roads.add_road(&points);
                    sandbox.roads_changed();
                    tools.draft.clear();
                    status = "Road built.".into();
                } else if !ok {
                    status = "Cannot build: the road goes through a house".into();
                } else {
                    tools.draft.clear();
                    status = String::new();
                }
            } else {
                status = match (tools.draft.len(), ok, anchor) {
                    (_, false, _) => "The road goes through a house".into(),
                    (0, _, Some(Anchor::Node(_))) => "Start at this node".into(),
                    (0, _, Some(Anchor::Edge(_))) => "Start on this road (a new junction)".into(),
                    (0, _, _) => "Click to start a road".into(),
                    (n, _, Some(Anchor::Node(_))) => format!("{n} points. End at this node: double-click"),
                    (n, _, Some(Anchor::Edge(_))) => format!("{n} points. End on this road (a new junction): double-click"),
                    (n, _, _) => format!("{n} points. Double-click or Enter to finish"),
                };
                if points.len() >= 2 {
                    shapes.push(Shape::Ribbon { points: roads::curve(&points), ok });
                }
                if let Some(p) = point {
                    shapes.push(Shape::Node { at: p, hot: !matches!(anchor, Some(Anchor::Free(_))) });
                }
            }
        }
        Tool::Edit => {
            let hovered = at.and_then(|p| sandbox.roads.nearest_node(p, NODE_PICK));
            if mouse.just_pressed(MouseButton::Left)
                && let Some(n) = hovered {
                    tools.drag = Some((n, sandbox.roads.node(n)));
                    lock.0 = true;
                }
            let mut clear = true;
            if let Some((n, original)) = tools.drag {
                if let Some(p) = at
                    && sandbox.roads.node(n) != p {
                        sandbox.roads.move_node(n, p);
                        sandbox.roads_dirty = true;
                    }
                clear = sandbox.node_clear(n);
                if mouse.just_released(MouseButton::Left) {
                    if !clear {
                        sandbox.roads.move_node(n, original);
                    }
                    sandbox.roads_changed();
                    tools.drag = None;
                    lock.0 = false;
                }
                if !clear {
                    for e in sandbox.roads.edges_at(n) {
                        shapes.push(Shape::Doomed { points: sandbox.roads.edge(e).curve.clone() });
                    }
                }
            }
            let active = tools.drag.map(|(n, _)| n).or(hovered);
            for (n, p) in sandbox.roads.nodes() {
                shapes.push(Shape::Node { at: p, hot: Some(n) == active });
            }
            status = match (tools.drag, clear) {
                (Some(_), false) => "The road goes through a house. Release to undo.".into(),
                (Some(_), true) => "Moving node".into(),
                (None, _) if hovered.is_some() => "Drag to move this node".into(),
                (None, _) => "Point at a node".into(),
            };
        }
        Tool::Delete => {
            let hit = at.and_then(|p| sandbox.roads.nearest_edge(p)).filter(|h| h.distance <= HALF + 0.2);
            if let Some(hit) = hit {
                if clicks[0] {
                    sandbox.roads.delete_edge(hit.edge);
                    sandbox.roads_changed();
                    status = "Road deleted.".into();
                } else {
                    shapes.push(Shape::Doomed { points: sandbox.roads.edge(hit.edge).curve.clone() });
                    status = "Click to delete this road".into();
                }
            } else {
                status = "Point at a road".into();
            }
        }
    }
    if tools.shapes != shapes {
        tools.shapes = shapes;
    }
    if tools.status != status {
        tools.status = status;
    }
}
