//! Houses built from the Kenney "Retro Fantasy Kit": stone or plaster ground floors (full blocks),
//! timber-frame upper floors (one thin pane for each outside wall, plus corner posts), and roofs.

use bevy::math::{Affine3A, Vec2, Vec3};
use bevy::mesh::Mesh;

use crate::cage::{Cell, MeshBuilder};
use crate::obj::Library;

pub const STOREY: f32 = 1.0;

/// Full wall blocks have their window or door on local -Z. Three quarter turns move it to local -X,
/// the front of a building.
const BLOCK_TURNS: u8 = 3;

/// Walls of a cell. Panes face +Z at Z = 0; these turns move a pane to each side of the cell.
#[derive(Clone, Copy)]
pub enum Side {
    Front,
    Back,
    Left,
    Right,
}

impl Side {
    fn turns(self) -> u8 {
        match self {
            Side::Right => 0,
            Side::Front => 1,
            Side::Left => 2,
            Side::Back => 3,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Upper {
    /// Timber-frame panes on the outside walls, with corner posts.
    Timber { window: bool },
    /// A full plaster block.
    Plaster,
}

/// Which sides of a cell touch a neighbor in the same building or row. Shared sides get no wall.
#[derive(Clone, Copy, Default)]
pub struct Shared {
    pub left: bool,
    pub right: bool,
    pub back: bool,
}

pub struct Builder<'a> {
    lib: &'a mut Library,
    mesh: MeshBuilder,
}

impl<'a> Builder<'a> {
    pub fn new(lib: &'a mut Library) -> Self {
        Builder { lib, mesh: MeshBuilder::default() }
    }

    fn piece(&mut self, name: &str, cell: &Cell, y: f32, turns: u8, local: Affine3A) {
        self.mesh.add_transformed(self.lib.get(name), local, cell, y, turns, None);
    }

    pub fn block(&mut self, name: &str, cell: &Cell, storey: u32) {
        self.piece(name, cell, storey as f32 * STOREY, BLOCK_TURNS, Affine3A::IDENTITY);
    }

    pub fn pane(&mut self, name: &str, cell: &Cell, storey: u32, side: Side) {
        let local = Affine3A::from_translation(Vec3::new(0.0, 0.0, 0.5));
        self.piece(name, cell, storey as f32 * STOREY, side.turns(), local);
    }

    pub fn upper(&mut self, upper: Upper, cell: &Cell, storey: u32, shared: Shared) {
        match upper {
            Upper::Plaster => self.block("wall-paint-window", cell, storey),
            Upper::Timber { window } => {
                let front = if window { "wall-pane-painted-wood-window" } else { "wall-pane-painted-wood" };
                self.pane(front, cell, storey, Side::Front);
                if !shared.back {
                    self.pane("wall-pane-painted-wood", cell, storey, Side::Back);
                }
                if !shared.left {
                    self.pane("wall-pane-painted-wood", cell, storey, Side::Left);
                }
                if !shared.right {
                    self.pane("wall-pane-painted-wood", cell, storey, Side::Right);
                }
                for (x, z) in [(-0.5, -0.5), (-0.5, 0.5), (0.5, -0.5), (0.5, 0.5)] {
                    let local = Affine3A::from_translation(Vec3::new(x, 0.0, z));
                    self.piece("structure-pole", cell, storey as f32 * STOREY, 0, local);
                }
            }
        }
    }

    /// Gable roof with its ridge along local Z (along a row), so the slopes face front and back.
    pub fn roof(&mut self, cell: &Cell, storey: u32) {
        self.piece("roof", cell, storey as f32 * STOREY, 0, Affine3A::IDENTITY);
    }

    pub fn roof_turned(&mut self, name: &str, cell: &Cell, storey: u32, turns: u8) {
        self.piece(name, cell, storey as f32 * STOREY, turns, Affine3A::IDENTITY);
    }

    /// A small object at a local position in the cell; `turns` rotates it.
    pub fn prop(&mut self, name: &str, cell: &Cell, at: Vec2, turns: u8) {
        let local = Affine3A::from_translation(Vec3::new(at.x, 0.0, at.y));
        self.piece(name, cell, 0.0, turns, local);
    }

    pub fn overhang(&mut self, cell: &Cell, height: f32) {
        let local = Affine3A::from_translation(Vec3::new(0.0, height, 0.65));
        self.piece("overhang", cell, 0.0, 1, local);
    }

    pub fn build(self) -> Vec<(String, Mesh)> {
        self.mesh.build()
    }
}

/// One house in a row of conjoined houses: a block ground floor, an upper floor, and a roof.
pub fn row_house(lib: &mut Library, cell: &Cell, ground: &str, upper: Upper, shared: Shared) -> Vec<(String, Mesh)> {
    let mut b = Builder::new(lib);
    b.block(ground, cell, 0);
    b.upper(upper, cell, 1, shared);
    b.roof(cell, 2);
    b.build()
}

/// A unit cell whose front (local -X) faces north (-Z), at `x..x+1`, `z..z+1`.
pub fn north_cell(x: f32, z: f32, skew: f32) -> Cell {
    [
        Vec2::new(x + 1.0, z),
        Vec2::new(x + 1.0 + skew, z + 1.0),
        Vec2::new(x + skew, z + 1.0),
        Vec2::new(x, z),
    ]
}

/// Houses that use only the fantasy kit, in a strip south of the single houses.
pub fn showcase(lib: &mut Library) -> Vec<Vec<(String, Mesh)>> {
    let z = 8.0;
    let mut houses = Vec::new();

    let mut b = Builder::new(lib);
    let cottage = north_cell(-10.5, z, 0.0);
    b.block("wall-paint-door", &cottage, 0);
    b.roof(&cottage, 1);
    b.prop("tree-shrub", &cottage, Vec2::new(-0.8, -0.7), 0);
    houses.push(b.build());

    let mut b = Builder::new(lib);
    let (east, west) = (north_cell(-7.0, z, 0.15), north_cell(-8.0, z, 0.15));
    b.block("wall-door", &east, 0);
    b.block("wall-window", &west, 0);
    b.upper(Upper::Timber { window: true }, &east, 1, Shared { right: true, ..Shared::default() });
    b.upper(Upper::Timber { window: true }, &west, 1, Shared { left: true, ..Shared::default() });
    b.roof(&east, 2);
    b.roof(&west, 2);
    houses.push(b.build());

    let mut b = Builder::new(lib);
    let (east, west) = (north_cell(-3.5, z, 0.0), north_cell(-4.5, z, 0.0));
    b.block("wall-paint-door", &east, 0);
    b.block("wall-paint-window", &west, 0);
    b.overhang(&east, 0.7);
    b.overhang(&west, 0.7);
    b.upper(Upper::Timber { window: true }, &east, 1, Shared { right: true, ..Shared::default() });
    b.upper(Upper::Timber { window: false }, &west, 1, Shared { left: true, ..Shared::default() });
    b.roof(&east, 2);
    b.roof(&west, 2);
    b.prop("barrels", &west, Vec2::new(-0.85, 0.0), 1);
    b.prop("detail-crate", &east, Vec2::new(-0.8, -0.3), 0);
    b.prop("detail-crate-small", &east, Vec2::new(-0.85, -0.05), 0);
    houses.push(b.build());

    let mut b = Builder::new(lib);
    let corner = north_cell(1.5, z, 0.0);
    let wing_west = north_cell(0.5, z, 0.0);
    let wing_back = north_cell(1.5, z + 1.0, 0.0);
    b.block("wall-paint-window", &corner, 0);
    b.block("wall-paint-door", &wing_west, 0);
    b.block("wall-paint", &wing_back, 0);
    // The corner roof's ridges run toward its local -X and -Z sides; turn it so they meet the wings at +X and +Z.
    b.roof_turned("roof-corner", &corner, 1, 2);
    b.roof(&wing_west, 1);
    b.roof_turned("roof", &wing_back, 1, 1);
    houses.push(b.build());

    let mut b = Builder::new(lib);
    for (i, x) in [5.0, 4.0].into_iter().enumerate() {
        let cell = north_cell(x, z, -0.1);
        b.block("structure", &cell, 0);
        b.roof(&cell, 1);
        if i == 0 {
            b.prop("detail-barrel", &cell, Vec2::new(0.1, 0.2), 0);
            b.prop("detail-crate-ropes", &cell, Vec2::new(-0.2, -0.2), 0);
        }
    }
    houses.push(b.build());

    let mut b = Builder::new(lib);
    let tall = north_cell(7.5, z, 0.0);
    b.block("wall-fortified-paint-door", &tall, 0);
    b.block("wall-fortified-paint-window", &tall, 1);
    b.upper(Upper::Timber { window: true }, &tall, 2, Shared::default());
    b.roof(&tall, 3);
    houses.push(b.build());

    houses
}