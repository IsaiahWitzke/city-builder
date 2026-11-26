use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use crate::kit::Pack;
use crate::wood::{self, Piece};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Stage {
    Site,
    Frame,
    Walls,
    Operating,
}

impl Stage {
    pub const ALL: [Stage; 4] = [Stage::Site, Stage::Frame, Stage::Walls, Stage::Operating];

    pub fn name(self) -> &'static str {
        match self {
            Stage::Site => "1 site",
            Stage::Frame => "2 frame",
            Stage::Walls => "3 walls",
            Stage::Operating => "4 operating",
        }
    }
}

/// Which kit builds the buildings.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BuildingKit {
    /// Kenney Retro Fantasy Kit: pixel-art textures.
    Retro,
    /// Kenney Fantasy Town Kit: flat colors.
    Town,
}

impl BuildingKit {
    pub const ALL: [BuildingKit; 2] = [BuildingKit::Retro, BuildingKit::Town];
}

/// In Retro Fantasy buildings: which variant of a few models to show. Fantasy Town Kit models, or
/// substitutes built from Retro Fantasy Kit pieces.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Variant {
    Town,
    Retro,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Wall {
    Stone,
    Plaster,
    Timber,
    Planks,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Opening {
    Plain,
    Door,
    Window,
    Gate,
}

fn wall_name(kit: BuildingKit, wall: Wall, opening: Opening) -> &'static str {
    use Opening::*;
    match (kit, wall, opening) {
        (BuildingKit::Retro, Wall::Stone, Plain) => "wall",
        (BuildingKit::Retro, Wall::Stone, Door) => "wall-door",
        (BuildingKit::Retro, Wall::Stone, Window) => "wall-window",
        (BuildingKit::Retro, Wall::Stone | Wall::Plaster, Gate) => "wall-gate",
        (BuildingKit::Retro, Wall::Plaster, Plain) => "wall-paint",
        (BuildingKit::Retro, Wall::Plaster, Door) => "wall-paint-door",
        (BuildingKit::Retro, Wall::Plaster, Window) => "wall-paint-window",
        (BuildingKit::Retro, Wall::Timber, Plain) => "wall-pane-painted-wood",
        (BuildingKit::Retro, Wall::Timber, Door) => "wall-pane-painted-wood-door",
        (BuildingKit::Retro, Wall::Timber, Window | Gate) => "wall-pane-painted-wood-window",
        (BuildingKit::Retro, Wall::Planks, Window) => "wall-pane-wood-window",
        (BuildingKit::Retro, Wall::Planks, _) => "wall-pane-wood",
        (BuildingKit::Town, Wall::Stone | Wall::Plaster, Plain) => "wall",
        (BuildingKit::Town, Wall::Stone | Wall::Plaster, Door) => "wall-door",
        (BuildingKit::Town, Wall::Stone | Wall::Plaster, Window) => "wall-window-shutters",
        (BuildingKit::Town, Wall::Stone | Wall::Plaster, Gate) => "wall-doorway-square-wide",
        (BuildingKit::Town, Wall::Timber | Wall::Planks, Plain) => "wall-wood",
        (BuildingKit::Town, Wall::Timber | Wall::Planks, Door) => "wall-wood-door",
        (BuildingKit::Town, Wall::Timber | Wall::Planks, Window) => "wall-wood-window-shutters",
        (BuildingKit::Town, Wall::Timber | Wall::Planks, Gate) => "wall-wood-doorway-square-wide",
    }
}

#[derive(Clone, Copy)]
pub enum Side {
    Front,
    Back,
    Left,
    Right,
}

impl Side {
    pub const ALL: [Side; 4] = [Side::Front, Side::Back, Side::Left, Side::Right];

    pub fn normal(self) -> Vec3 {
        match self {
            Side::Front => Vec3::Z,
            Side::Back => Vec3::NEG_Z,
            Side::Left => Vec3::NEG_X,
            Side::Right => Vec3::X,
        }
    }

    /// Rotation about Y that turns local +Z to this side.
    fn yaw(self) -> f32 {
        match self {
            Side::Front => 0.0,
            Side::Right => FRAC_PI_2,
            Side::Back => PI,
            Side::Left => -FRAC_PI_2,
        }
    }
}

/// Fantasy Town `roof-high` pieces with a gable-end wall on one end of the ridge.
const TOWN_GABLE_A: &str = "roof-high-left";
const TOWN_GABLE_B: &str = "roof-high-right";

/// Turns around `axis` (in the building's space) through `pivot` while the part is visible.
#[derive(Component, Clone, Copy)]
pub struct Spin {
    pub pivot: Vec3,
    pub axis: Dir3,
    pub speed: f32,
}

#[derive(Clone, Copy)]
pub enum Model {
    Gltf(Pack, &'static str),
    Wood(Piece),
}

/// An animation that a part gets when it is spawned.
#[derive(Clone, Copy)]
pub enum Mark {
    /// Smoke rises from the part's position plus `offset`.
    Smoke { offset: Vec3, size: f32 },
    /// The part gets shorter along its local Z, then starts again (a log being sawn).
    Shrink,
}

pub struct Part {
    pub model: Model,
    pub transform: Transform,
    pub from: Stage,
    pub until: Stage,
    pub variant: Option<Variant>,
    pub spin: Option<Spin>,
    pub mark: Option<Mark>,
}

/// Visible for one building kit, from `from` to `until`, and only for one `variant` when it is set.
#[derive(Component)]
pub struct Shown {
    pub kit: BuildingKit,
    pub from: Stage,
    pub until: Stage,
    pub variant: Option<Variant>,
}

impl Shown {
    pub fn visible(&self, kit: BuildingKit, stage: Stage, variant: Variant) -> bool {
        self.kit == kit && (self.from..=self.until).contains(&stage) && self.variant.is_none_or(|v| v == variant)
    }
}

/// Collects the parts of one building. The footprint is `width` cells along X by `depth` cells along
/// Z, centered on the origin, with the front facing +Z. One cell is 1 x 1 x 1 (one storey).
pub struct Builder {
    pub kit: BuildingKit,
    pub width: u32,
    pub depth: u32,
    pub parts: Vec<Part>,
    from: Stage,
    until: Stage,
    variant: Option<Variant>,
    spin: Option<Spin>,
}

impl Builder {
    pub fn new(kit: BuildingKit, width: u32, depth: u32) -> Self {
        Builder {
            kit,
            width,
            depth,
            parts: Vec::new(),
            from: Stage::Operating,
            until: Stage::Operating,
            variant: None,
            spin: None,
        }
    }

    pub fn stages(&mut self, from: Stage, until: Stage) -> &mut Self {
        self.from = from;
        self.until = until;
        self
    }

    pub fn variant(&mut self, variant: Option<Variant>) -> &mut Self {
        self.variant = variant;
        self
    }

    pub fn spin(&mut self, spin: Option<Spin>) -> &mut Self {
        self.spin = spin;
        self
    }

    pub fn half(&self) -> Vec2 {
        Vec2::new(self.width as f32, self.depth as f32) * 0.5
    }

    pub fn cell(&self, i: u32, j: u32, storey: u32) -> Vec3 {
        Vec3::new(i as f32 + 0.5 - self.width as f32 * 0.5, storey as f32, j as f32 + 0.5 - self.depth as f32 * 0.5)
    }

    /// Sides of cell `(i, j)` on the outside of the footprint.
    pub fn outer_sides(&self, i: u32, j: u32) -> Vec<Side> {
        Side::ALL
            .into_iter()
            .filter(|side| match side {
                Side::Front => j + 1 == self.depth,
                Side::Back => j == 0,
                Side::Left => i == 0,
                Side::Right => i + 1 == self.width,
            })
            .collect()
    }

    /// `transform.scale` is relative to the pack scale.
    pub fn add(&mut self, pack: Pack, name: &'static str, mut transform: Transform) -> &mut Self {
        transform.scale *= pack.scale();
        self.push(Model::Gltf(pack, name), transform)
    }

    pub fn log_pile(&mut self, at: Vec3, yaw_degrees: f32) -> &mut Self {
        for transform in wood::log_pile(at, yaw_degrees) {
            self.push(Model::Wood(Piece::Log), transform);
        }
        self
    }

    pub fn log(&mut self, at: Vec3, yaw_degrees: f32) -> &mut Self {
        let transform = Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw_degrees.to_radians()));
        self.push(Model::Wood(Piece::Log), transform)
    }

    pub fn plank_stack(&mut self, at: Vec3, yaw_degrees: f32, layers: u32) -> &mut Self {
        for transform in wood::plank_stack(at, yaw_degrees, layers) {
            self.push(Model::Wood(Piece::Plank), transform);
        }
        self
    }

    fn push(&mut self, model: Model, transform: Transform) -> &mut Self {
        self.parts.push(Part {
            model,
            transform,
            from: self.from,
            until: self.until,
            variant: self.variant,
            spin: self.spin,
            mark: None,
        });
        self
    }

    /// Adds `mark` to the part that was added last.
    pub fn mark(&mut self, mark: Mark) -> &mut Self {
        if let Some(part) = self.parts.last_mut() {
            part.mark = Some(mark);
        }
        self
    }

    pub fn prop(&mut self, pack: Pack, name: &'static str, at: Vec3, yaw_degrees: f32) -> &mut Self {
        self.add(pack, name, Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw_degrees.to_radians())))
    }

    /// A full Retro Fantasy wall block. Its door or window faces `facing`.
    fn block(&mut self, name: &'static str, i: u32, j: u32, storey: u32, facing: Side) -> &mut Self {
        let rotation = Quat::from_rotation_y(facing.yaw() + PI);
        self.add(Pack::Retro, name, Transform::from_translation(self.cell(i, j, storey)).with_rotation(rotation))
    }

    /// One wall on one side of a cell, facing outward. Retro Fantasy panes sit on the cell edge;
    /// Fantasy Town walls are panels on the local +X edge of the cell.
    pub fn side_wall(&mut self, wall: Wall, opening: Opening, i: u32, j: u32, storey: u32, side: Side) -> &mut Self {
        let name = wall_name(self.kit, wall, opening);
        match self.kit {
            BuildingKit::Retro => {
                let at = self.cell(i, j, storey) + side.normal() * 0.5;
                self.add(Pack::Retro, name, Transform::from_translation(at).with_rotation(Quat::from_rotation_y(side.yaw())))
            }
            BuildingKit::Town => {
                let rotation = Quat::from_rotation_y(side.yaw() - FRAC_PI_2);
                self.add(Pack::Town, name, Transform::from_translation(self.cell(i, j, storey)).with_rotation(rotation))
            }
        }
    }

    /// One storey of walls. Front cell `i` gets `front(i)`; the other outside walls are plain. Retro
    /// Fantasy stone and plaster are full blocks; timber and planks are thin panes.
    pub fn storey(&mut self, storey: u32, wall: Wall, front: impl Fn(u32) -> Opening) -> &mut Self {
        let blocks = self.kit == BuildingKit::Retro && matches!(wall, Wall::Stone | Wall::Plaster);
        for j in 0..self.depth {
            for i in 0..self.width {
                let sides = self.outer_sides(i, j);
                if blocks {
                    let Some(&first) = sides.first() else { continue };
                    let is_front = j + 1 == self.depth;
                    let opening = if is_front { front(i) } else { Opening::Plain };
                    let facing = if is_front { Side::Front } else { first };
                    self.block(wall_name(self.kit, wall, opening), i, j, storey, facing);
                } else {
                    for side in sides {
                        let opening = if matches!(side, Side::Front) { front(i) } else { Opening::Plain };
                        self.side_wall(wall, opening, i, j, storey, side);
                    }
                }
            }
        }
        self
    }

    /// A gable roof on top of storey `storey - 1`. The ridge runs along the longer side of a 2-cell span.
    pub fn roof(&mut self, storey: u32) -> &mut Self {
        match self.kit {
            BuildingKit::Retro => self.retro_roof(storey),
            BuildingKit::Town => self.town_roof(storey),
        }
    }

    /// Two mirrored `roof-high` slopes (red, steep) across the span. Their low eave is on local -X and
    /// their high side on +X. The cells at both ends of the ridge use the pieces with a gable end.
    fn town_roof(&mut self, storey: u32) -> &mut Self {
        let ridge_along_x = self.width > self.depth;
        for j in 0..self.depth {
            for i in 0..self.width {
                let (across, along, length) = if ridge_along_x { (j, i, self.width) } else { (i, j, self.depth) };
                let low_side = if across == 0 { 0 } else { 1 };
                let yaw = match (ridge_along_x, low_side) {
                    (false, 0) => 0.0,
                    (false, _) => PI,
                    (true, 0) => -FRAC_PI_2,
                    (true, _) => FRAC_PI_2,
                };
                let start = along == 0;
                let end = along + 1 == length;
                let flip = (low_side == 1) != ridge_along_x;
                let name = match (start, end) {
                    (true, true) => "roof-high-gable",
                    (true, false) => if flip { TOWN_GABLE_B } else { TOWN_GABLE_A },
                    (false, true) => if flip { TOWN_GABLE_A } else { TOWN_GABLE_B },
                    (false, false) => "roof-high",
                };
                let at = self.cell(i, j, storey);
                self.add(Pack::Town, name, Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw)));
            }
        }
        self
    }

    /// Retro Fantasy: a 2-cell span uses two mirrored `roof-high-side` slopes, a 1-cell span uses `roof`.
    fn retro_roof(&mut self, storey: u32) -> &mut Self {
        let ridge_along_x = self.width > self.depth;
        let span = if ridge_along_x { self.depth } else { self.width };
        for j in 0..self.depth {
            for i in 0..self.width {
                let at = self.cell(i, j, storey);
                let across = if ridge_along_x { j } else { i };
                let (name, yaw) = match (span, across) {
                    (1, _) => ("roof", if ridge_along_x { FRAC_PI_2 } else { 0.0 }),
                    (_, 0) => ("roof-high-side", if ridge_along_x { -FRAC_PI_2 } else { 0.0 }),
                    _ => ("roof-high-side", if ridge_along_x { FRAC_PI_2 } else { PI }),
                };
                self.add(Pack::Retro, name, Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw)));
            }
        }
        self
    }

    /// Stage 1 to 3 parts that every building shares: stakes on the outline, piles of materials,
    /// the frame, and scaffolding at the front.
    pub fn construction(&mut self, storeys: u32) -> &mut Self {
        match self.kit {
            BuildingKit::Retro => self.retro_construction(storeys),
            BuildingKit::Town => self.town_construction(storeys),
        }
    }

    fn town_construction(&mut self, storeys: u32) -> &mut Self {
        let h = self.half();

        self.stages(Stage::Site, Stage::Site);
        for j in 0..self.depth {
            for i in 0..self.width {
                for side in self.outer_sides(i, j) {
                    let rotation = Quat::from_rotation_y(side.yaw() - FRAC_PI_2);
                    self.add(Pack::Town, "fence", Transform::from_translation(self.cell(i, j, 0)).with_rotation(rotation));
                }
            }
        }

        self.stages(Stage::Site, Stage::Walls);
        let pile = Vec3::new(h.x + 0.55, 0.0, h.y - 0.3);
        for (offset, yaw) in [(Vec3::ZERO, 0.0), (Vec3::new(0.05, 0.0, -0.35), 70.0)] {
            let transform = Transform::from_translation(pile + offset)
                .with_rotation(Quat::from_rotation_y(f32::to_radians(yaw)))
                .with_scale(Vec3::splat(0.35));
            self.add(Pack::Town, "rock-small", transform);
        }
        self.plank_stack(pile + Vec3::new(0.05, 0.0, -1.0), 0.0, 4);

        self.stages(Stage::Frame, Stage::Frame);
        for storey in 0..storeys {
            for j in 0..self.depth {
                for i in 0..self.width {
                    for side in self.outer_sides(i, j) {
                        let rotation = Quat::from_rotation_y(side.yaw() - FRAC_PI_2);
                        let at = self.cell(i, j, storey);
                        self.add(Pack::Town, "poles-horizontal", Transform::from_translation(at).with_rotation(rotation));
                    }
                    if storey > 0 {
                        self.add(Pack::Town, "planks", Transform::from_translation(self.cell(i, j, storey)));
                    }
                }
            }
        }

        self.stages(Stage::Frame, Stage::Walls);
        for storey in 0..storeys {
            for x in 0..=self.width {
                let at = Vec3::new(x as f32 - h.x, storey as f32, h.y + 0.55);
                self.add(Pack::Town, "pillar-wood", Transform::from_translation(at));
            }
            if storey > 0 {
                for i in 0..self.width {
                    let at = self.cell(i, self.depth - 1, storey) + Vec3::Z * 0.75;
                    self.add(Pack::Town, "planks", Transform::from_translation(at).with_scale(Vec3::new(1.0, 1.0, 0.5)));
                }
            }
        }
        self.prop(Pack::Town, "stairs-wood", Vec3::new(-h.x - 0.5, 0.0, h.y + 0.75), 0.0);

        self.stages(Stage::Operating, Stage::Operating);
        self
    }

    fn retro_construction(&mut self, storeys: u32) -> &mut Self {
        let h = self.half();

        self.stages(Stage::Site, Stage::Site);
        for i in 0..self.width {
            let x = i as f32 + 0.5 - h.x;
            self.prop(Pack::Retro, "fence-wood", Vec3::new(x, 0.0, h.y), 0.0);
            self.prop(Pack::Retro, "fence-wood", Vec3::new(x, 0.0, -h.y), 0.0);
        }
        for j in 0..self.depth {
            let z = j as f32 + 0.5 - h.y;
            self.prop(Pack::Retro, "fence-wood", Vec3::new(h.x, 0.0, z), 90.0);
            self.prop(Pack::Retro, "fence-wood", Vec3::new(-h.x, 0.0, z), 90.0);
        }

        self.stages(Stage::Site, Stage::Walls);
        let pile = Vec3::new(h.x + 0.55, 0.0, h.y - 0.2);
        for (k, offset) in [(0.0, 0.0), (0.0, -0.3), (0.0, -0.6)].into_iter().enumerate() {
            let at = pile + Vec3::new(offset.0, 0.0, offset.1);
            self.prop(Pack::Retro, "bricks", at, k as f32 * 35.0);
            self.prop(Pack::Retro, "bricks", at + Vec3::Y * 0.16, k as f32 * 35.0 + 80.0);
        }
        self.plank_stack(pile + Vec3::new(0.05, 0.0, -1.0), 0.0, 4);

        self.stages(Stage::Frame, Stage::Frame);
        for storey in 0..storeys {
            for j in 0..self.depth {
                for i in 0..self.width {
                    let at = self.cell(i, j, storey);
                    self.add(Pack::Retro, "structure", Transform::from_translation(at));
                }
            }
        }

        self.stages(Stage::Frame, Stage::Walls);
        for storey in 0..storeys {
            for i in 0..self.width {
                let at = self.cell(i, self.depth - 1, storey) + Vec3::Z * 0.75;
                self.add(Pack::Retro, "structure", Transform::from_translation(at).with_scale(Vec3::new(1.0, 1.0, 0.45)));
            }
        }
        let ladder = Vec3::new(-h.x + 0.3, 0.0, h.y + 1.05);
        self.add(
            Pack::Retro,
            "ladder",
            Transform::from_translation(ladder)
                .with_rotation(Quat::from_rotation_x(-0.25))
                .with_scale(Vec3::new(1.0, storeys as f32 * 1.05, 1.0)),
        );
        let pulley = Vec3::new(h.x - 0.4, storeys as f32, h.y + 0.95);
        self.prop(Pack::Retro, "pulley-crate", pulley, 180.0);

        self.stages(Stage::Operating, Stage::Operating);
        self
    }
}
