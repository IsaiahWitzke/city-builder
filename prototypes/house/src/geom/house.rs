use std::f64::consts::PI;

use bevy::math::{DVec2, DVec3, Quat, Vec3};
use bevy::prelude::Transform;

use super::beam::{BeamShape, NormalMode};
use super::wall::{self, Layout, WallBeam, WallSettings};

#[derive(Clone, Debug)]
pub enum PartKind {
    /// A beam with the wood shader. `planks` splits its top face into boards.
    Wood { shape: BeamShape, normals: NormalMode, planks: bool, seed: f64 },
    /// A flat plaster panel at depth z, in the object x/y plane.
    Plaster { poly: Vec<DVec2>, z: f64, seed: f64 },
    /// A flat slab with the tile shader on its top face. With a row, it is one row strip of tiles.
    Tile { shape: BeamShape, grid: bool, row: Option<f64> },
    /// The dark underlay under the tile rows.
    Underlay { shape: BeamShape },
}

#[derive(Clone, Debug)]
pub struct Part {
    pub kind: PartKind,
    pub transform: Transform,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Covering {
    Planks,
    Tiles,
}

#[derive(Clone, Copy, Debug)]
pub struct BuildParams {
    pub pitch: f64,
    pub normals: NormalMode,
    pub tile_height: f64,
    pub tile_exposure: f64,
    pub tile_thick: f64,
}

pub struct RoofParams {
    pub pitch: f64,
    pub half_span: f64,
    pub eave_y: f64,
    pub eave: f64,
    pub length: f64,
    pub gable_overhang: f64,
    pub covering: Covering,
}

pub const RIDGE_WIDTH: f64 = 0.22;
const RIDGE_HEIGHT: f64 = 0.34;
const RIDGE_REVEAL: f64 = 0.1;
const SLAB_THICKNESS: f64 = 0.12;
pub const HOUSE_WIDTH: f64 = 2.6;
pub const HOUSE_DEPTH: f64 = 3.2;

fn v3(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::new(x as f32, y as f32, z as f32)
}

fn at(x: f64, y: f64, z: f64) -> Transform {
    Transform::from_translation(v3(x, y, z))
}

pub struct Builder {
    pub parts: Vec<Part>,
    pub params: BuildParams,
}

impl Builder {
    pub fn new(params: BuildParams) -> Self {
        Builder { parts: Vec::new(), params }
    }

    fn push(&mut self, parent: &Transform, local: Transform, kind: PartKind) {
        self.parts.push(Part { kind, transform: parent.mul_transform(local) });
    }

    /// A wood beam stands on the ground by default: its center is half its height up.
    pub fn wood(&mut self, parent: &Transform, shape: BeamShape, planks: bool, seed: f64) {
        let normals = self.params.normals;
        self.push(parent, at(0.0, shape.height / 2.0, 0.0), PartKind::Wood { shape, normals, planks, seed });
    }

    /// A beam of a wall layout: its length runs from a to b in the wall plane, its width lies in the wall
    /// plane, and its depth stands out of the wall (+z) from z = 0.
    pub fn wall_beam(&mut self, parent: &Transform, b: &WallBeam, seed: f64) {
        let d = b.b - b.a;
        let len = d.length();
        let shape = BeamShape::new(b.width, b.depth, len + 2.0 * b.extend, 0.03);
        let along = DVec3::new(d.x / len, d.y / len, 0.0);
        let out = DVec3::Z;
        let across = out.cross(along);
        let rotation = Quat::from_mat3(&bevy::math::Mat3::from_cols(across.as_vec3(), out.as_vec3(), along.as_vec3()));
        let mid = (b.a + b.b) / 2.0;
        let local = Transform::from_translation(v3(mid.x, mid.y, b.depth / 2.0)).with_rotation(rotation);
        let normals = self.params.normals;
        self.push(parent, local, PartKind::Wood { shape, normals, planks: false, seed });
    }

    pub fn plaster(&mut self, parent: &Transform, local: Transform, poly: Vec<DVec2>, z: f64, seed: f64) {
        self.push(parent, local, PartKind::Plaster { poly, z, seed });
    }

    pub fn wall_group(&mut self, parent: &Transform, layout: &Layout, seed: f64) {
        for (i, b) in layout.beams.iter().enumerate() {
            self.wall_beam(parent, b, seed * 17.0 + i as f64 + 1.0);
        }
        for (i, p) in layout.panels.iter().enumerate() {
            self.plaster(parent, Transform::IDENTITY, p.clone(), layout.settings.inset, seed * 7.0 + i as f64);
        }
    }

    /// Each tile row is a thin strip on the underlay, tilted so its lower edge rests on the row below. The top
    /// row at the ridge shows half a row spacing. Rows near the ridge are cut so they stop at the ridge.
    fn tile_rows(&mut self, frame: &Transform, slab: &BeamShape, t: f64, first: f64) {
        let h = self.params.tile_height;
        let e = self.params.tile_exposure;
        let th = self.params.tile_thick;
        let top = e / 2.0;
        let count = ((slab.width - top) / e).ceil() as i32 + 1;
        let random = |n: f64| {
            let x = (n * 12.9898 + 78.233).sin() * 43758.5453;
            x - x.floor()
        };
        for r in 0..count {
            let r = r as f64;
            let lower = -slab.width / 2.0 + top + r * e;
            let height = h.min(top + r * e);
            let before = 0.01 + 0.04 * random(first + r + 0.5);
            let after = 0.01 + 0.04 * random(first + r + 0.25);
            let shape = BeamShape::new(height, th, slab.length + before + after, 0.006);
            let local = at(lower - height / 2.0, t / 2.0 + th, (after - before) / 2.0).with_rotation(Quat::from_rotation_z(th.atan2(height) as f32));
            self.push(frame, local, PartKind::Tile { shape, grid: true, row: Some(first + r) });
        }
    }

    /// A gable roof along z: 2 slabs joined to the sides of a ridge beam. The underside of each slab passes
    /// through (half_span, eave_y), the outer top edge of the wall below it. Each slab has its own frame: x
    /// down the slope, y out of the roof, z along the ridge, with the origin at the slab center.
    pub fn roof(&mut self, parent: &Transform, r: &RoofParams) {
        let t = SLAB_THICKNESS;
        let ridge = BeamShape::new(RIDGE_WIDTH, RIDGE_HEIGHT, r.length + 2.0 * r.gable_overhang + 0.3, 0.035);
        let (sin, cos) = r.pitch.sin_cos();
        let join_y = r.eave_y + t / cos + (r.half_span - ridge.width / 2.0) * r.pitch.tan();
        let slab = BeamShape::new((r.half_span + r.eave - ridge.width / 2.0) / cos, t, r.length + 2.0 * r.gable_overhang, 0.015);
        for side in [1.0, -1.0] {
            let down = DVec3::new(cos, -sin, 0.0);
            let up = DVec3::new(sin, cos, 0.0);
            let origin = DVec3::new(ridge.width / 2.0, join_y, 0.0) + down * (slab.width / 2.0) - up * (t / 2.0);
            let turn = Transform::from_rotation(Quat::from_rotation_y(if side > 0.0 { 0.0 } else { PI as f32 }));
            let frame_local = Transform::from_translation(origin.as_vec3()).with_rotation(Quat::from_rotation_z(-r.pitch as f32));
            let frame = parent.mul_transform(turn).mul_transform(frame_local);
            match r.covering {
                Covering::Tiles => {
                    self.push(&frame, Transform::IDENTITY, PartKind::Underlay { shape: slab });
                    self.tile_rows(&frame, &slab, t, if side > 0.0 { 0.0 } else { 100.0 });
                }
                Covering::Planks => {
                    let normals = self.params.normals;
                    self.push(&frame, Transform::IDENTITY, PartKind::Wood { shape: slab, normals, planks: true, seed: if side > 0.0 { 101.0 } else { 102.0 } });
                }
            }
        }
        let normals = self.params.normals;
        self.push(parent, at(0.0, join_y + RIDGE_REVEAL - ridge.height / 2.0, 0.0), PartKind::Wood { shape: ridge, normals, planks: false, seed: 103.0 });
    }

    /// A small house: 2 long walls with corner posts, 2 gable walls between them with gables above, and a roof.
    pub fn house(&mut self, parent: &Transform, covering: Covering, seed: f64) {
        let s = WallSettings::default();
        let width = HOUSE_WIDTH;
        let depth = HOUSE_DEPTH;
        let pitch = self.params.pitch;
        let inset = width / 2.0 - s.depth;
        let long = WallSettings { width: depth, ..s };
        let gable_wall = WallSettings { width: width - 2.0 * s.depth, ..s };
        let gable = wall::gable(gable_wall, width, pitch, RIDGE_WIDTH);
        let half_pi = PI / 2.0;
        let walls = [
            (wall::layout(long, true), half_pi, DVec3::new(inset, 0.0, 0.0), false),
            (wall::layout(long, true), -half_pi, DVec3::new(-inset, 0.0, 0.0), false),
            (wall::layout(gable_wall, false), 0.0, DVec3::new(0.0, 0.0, depth / 2.0 - s.depth), true),
            (wall::layout(gable_wall, false), PI, DVec3::new(0.0, 0.0, -(depth / 2.0 - s.depth)), true),
        ];
        for (i, (layout, turn, position, has_gable)) in walls.iter().enumerate() {
            let local = Transform::from_translation(position.as_vec3()).with_rotation(Quat::from_rotation_y(*turn as f32));
            let g = parent.mul_transform(local);
            self.wall_group(&g, layout, seed + i as f64 + 1.0);
            if *has_gable {
                self.wall_group(&g, &gable, seed + i as f64 + 11.0);
            }
        }
        let roof = RoofParams { pitch, half_span: width / 2.0, eave_y: s.height, eave: 0.15, length: depth, gable_overhang: 0.12, covering };
        self.roof(parent, &roof);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum View {
    Beam,
    Plank,
    Roof,
    Panel,
    Wall,
    House,
    Tile,
    Tiles,
}

impl View {
    pub const ALL: [View; 8] = [View::Beam, View::Plank, View::Roof, View::Panel, View::Wall, View::House, View::Tile, View::Tiles];

    pub fn name(self) -> &'static str {
        match self {
            View::Beam => "beam",
            View::Plank => "plank",
            View::Roof => "roof",
            View::Panel => "panel",
            View::Wall => "wall",
            View::House => "house",
            View::Tile => "tile",
            View::Tiles => "tiles",
        }
    }

    pub fn parse(name: &str) -> Option<View> {
        View::ALL.into_iter().find(|v| v.name() == name)
    }

    /// The camera position and target.
    pub fn camera(self) -> (Vec3, Vec3) {
        match self {
            View::Plank => (Vec3::new(0.0, 2.4, 0.01), Vec3::ZERO),
            View::Panel => (Vec3::new(0.0, 3.6, 0.01), Vec3::ZERO),
            View::Roof => (Vec3::new(2.6, 2.3, 3.0), Vec3::new(0.0, 0.55, 0.0)),
            View::Wall => (Vec3::new(1.9, 1.8, 4.4), Vec3::new(0.0, 1.2, 0.0)),
            View::House => (Vec3::new(7.5, 5.6, 9.5), Vec3::new(0.0, 1.5, 0.0)),
            View::Tile => (Vec3::new(0.0, 1.0, 0.001), Vec3::ZERO),
            View::Tiles => (Vec3::new(0.0, 2.4, 0.001), Vec3::ZERO),
            View::Beam => (Vec3::new(2.0, 1.6, 2.4), Vec3::new(0.0, 0.12, 0.0)),
        }
    }
}

pub const PLANK: BeamShape = BeamShape { width: 0.3, height: 0.04, length: 2.0, bevel: 0.01, segments: 1, length_segments: 1 };

/// The parts of a view. `beam` is the shape for the beam view, `compare` shows flat, smooth and weighted
/// normals side by side.
pub fn build_view(view: View, params: BuildParams, beam: BeamShape, compare: bool) -> Vec<Part> {
    let mut b = Builder::new(params);
    let root = Transform::IDENTITY;
    let from_above = |rotation: Quat| Transform::from_xyz(0.0, 0.1, 0.0).with_rotation(rotation);
    match view {
        View::Tiles => {
            let shape = BeamShape::new(1.0, 0.02, 1.4, 0.004);
            b.push(&root, from_above(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2)), PartKind::Tile { shape, grid: true, row: None });
        }
        View::Tile => {
            let shape = BeamShape::new(0.4, 0.02, 0.5, 0.004);
            b.push(&root, from_above(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2)), PartKind::Tile { shape, grid: false, row: None });
        }
        View::House => {
            b.house(&at(-2.1, 0.0, 0.0), Covering::Planks, 0.0);
            b.house(&at(2.1, 0.0, 0.0), Covering::Tiles, 40.0);
        }
        View::Wall => {
            let layout = wall::layout(WallSettings::default(), true);
            for beam in &layout.beams {
                b.wall_beam(&root, beam, 0.0);
            }
            for p in &layout.panels {
                b.plaster(&root, Transform::IDENTITY, p.clone(), layout.settings.inset, 0.0);
            }
        }
        View::Panel => {
            let local = Transform::from_xyz(0.0, 0.2, 0.0).with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2));
            b.plaster(&root, local, wall::rect(-0.6, 0.6, -0.8, 0.8), 0.0, 0.0);
        }
        View::Roof => {
            let roof = RoofParams { pitch: params.pitch, half_span: 0.8, eave_y: 0.1, eave: 0.2, length: 2.0, gable_overhang: 0.0, covering: Covering::Planks };
            b.roof(&root, &roof);
        }
        View::Plank => {
            b.wood(&Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)), PLANK, false, 0.0);
        }
        View::Beam => {
            let modes = if compare { vec![NormalMode::Flat, NormalMode::Smooth, NormalMode::Weighted] } else { vec![params.normals] };
            let count = modes.len();
            for (i, mode) in modes.into_iter().enumerate() {
                let x = (i as f64 - (count as f64 - 1.0) / 2.0) * 0.7;
                b.push(&root, at(x, beam.height / 2.0, 0.0), PartKind::Wood { shape: beam, normals: mode, planks: false, seed: 0.0 });
            }
        }
    }
    b.parts
}
