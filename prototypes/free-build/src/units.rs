use std::cmp::Ordering;

use bevy::prelude::*;

use crate::geom;
use crate::roads::{Network, HALF};

pub const FRONT: usize = 0;
pub const BACK: usize = 1;
pub const LEFT: usize = 2;
pub const RIGHT: usize = 3;
pub const SIDES: [usize; 4] = [FRONT, BACK, LEFT, RIGHT];

/// The quad corners of each side: back-left 0, back-right 1, front-right 2, front-left 3.
const SIDE_CORNERS: [[usize; 2]; 4] = [[3, 2], [0, 1], [0, 3], [1, 2]];
/// Corners closer than this are the same corner.
pub const SAME: f32 = 1e-3;
/// A side this close to a road center line (plus the half width) faces the road.
const ON_ROAD: f32 = 0.15;

/// Direction of a side in the unit's frame (x, z). The front is +Z.
pub fn dir(side: usize) -> Vec2 {
    [Vec2::Y, Vec2::NEG_Y, Vec2::NEG_X, Vec2::X][side]
}

pub fn corners(side: usize) -> [usize; 2] {
    SIDE_CORNERS[side]
}

pub fn side_points(quad: &[Vec2; 4], side: usize) -> (Vec2, Vec2) {
    let [a, b] = SIDE_CORNERS[side];
    (quad[a], quad[b])
}

/// The unit normal of a side, away from the quad.
pub fn outward(quad: &[Vec2; 4], side: usize) -> Vec2 {
    let (a, b) = side_points(quad, side);
    let n = Vec2::new(-(b - a).y, (b - a).x).normalize_or_zero();
    if n.dot((a + b) * 0.5 - geom::centroid(quad)) < 0.0 { -n } else { n }
}

/// What is on the other side of a side of a unit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edge {
    Road,
    Open,
    /// Another unit, and the side of that unit.
    Cell(usize, usize),
}

#[derive(Clone, Copy)]
pub struct Unit {
    /// Back-left, back-right, front-right, front-left, in world x/z.
    pub quad: [Vec2; 4],
    pub height: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Roof {
    /// Ridge along the unit's X: parallel to the front.
    AlongX,
    /// Ridge along the unit's Z: the gable faces the front.
    AlongZ,
    /// The ridge turns from the lateral arm to the back.
    Turn,
}

/// What the end of a ridge does at a side.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum End {
    Gable,
    /// The roof continues into the neighbor, or stops at its taller wall.
    Open,
    /// Same height as the neighbor, but a separate roof.
    Seam,
}

/// Units keep their ids when others are removed.
#[derive(Default)]
pub struct Town {
    units: Vec<Option<Unit>>,
    edges: Vec<[Edge; 4]>,
}

impl Town {
    pub fn unit(&self, i: usize) -> &Unit {
        self.units[i].as_ref().expect("removed unit")
    }

    pub fn get(&self, i: usize) -> Option<&Unit> {
        self.units.get(i).and_then(Option::as_ref)
    }

    pub fn ids(&self) -> impl Iterator<Item = usize> + '_ {
        self.units.iter().enumerate().filter(|(_, u)| u.is_some()).map(|(i, _)| i)
    }

    pub fn slots(&self) -> usize {
        self.units.len()
    }

    pub fn edges(&self, i: usize) -> [Edge; 4] {
        self.edges[i]
    }

    pub fn add(&mut self, unit: Unit) -> usize {
        self.units.push(Some(unit));
        self.edges.push([Edge::Open; 4]);
        self.units.len() - 1
    }

    pub fn remove(&mut self, i: usize) {
        self.units[i] = None;
    }

    pub fn set_height(&mut self, i: usize, height: u8) {
        if let Some(unit) = self.units[i].as_mut() {
            unit.height = height;
        }
    }

    pub fn neighbors(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        self.edges[i].into_iter().filter_map(|e| match e {
            Edge::Cell(n, _) => Some(n),
            _ => None,
        })
    }

    /// Free sides of all units (not shared with another unit): unit, side, the two corners.
    pub fn free_sides(&self) -> impl Iterator<Item = (usize, usize, Vec2, Vec2)> + '_ {
        self.ids().flat_map(move |i| {
            SIDES.into_iter().filter(move |&s| !matches!(self.edges[i][s], Edge::Cell(..))).map(move |s| {
                let (a, b) = side_points(&self.unit(i).quad, s);
                (i, s, a, b)
            })
        })
    }

    /// Recomputes every side. Returns the units whose sides changed.
    pub fn relink(&mut self, roads: &Network) -> Vec<usize> {
        let ids: Vec<usize> = self.ids().collect();
        let mut changed = Vec::new();
        for &i in &ids {
            let quad = self.unit(i).quad;
            let mut edges = [Edge::Open; 4];
            for side in SIDES {
                let (a, b) = side_points(&quad, side);
                let shared = ids.iter().filter(|&&n| n != i).find_map(|&n| {
                    let other = self.unit(n).quad;
                    SIDES.into_iter().find(|&s| {
                        let (c, d) = side_points(&other, s);
                        (a.distance(c) < SAME && b.distance(d) < SAME) || (a.distance(d) < SAME && b.distance(c) < SAME)
                    })
                    .map(|s| Edge::Cell(n, s))
                });
                edges[side] = shared.unwrap_or_else(|| {
                    let near = |p: Vec2| roads.nearest_edge(p).is_some_and(|h| h.distance <= HALF + ON_ROAD);
                    if near(a) && near(b) && near((a + b) * 0.5) { Edge::Road } else { Edge::Open }
                });
            }
            if edges != self.edges[i] {
                self.edges[i] = edges;
                changed.push(i);
            }
        }
        changed
    }

    fn height_at(&self, i: usize, side: usize) -> Option<u8> {
        match self.edges[i][side] {
            Edge::Cell(n, _) => Some(self.unit(n).height),
            _ => None,
        }
    }

    fn same(&self, i: usize, side: usize) -> bool {
        self.height_at(i, side) == Some(self.unit(i).height)
    }

    /// The lateral side (LEFT or RIGHT) that joins the arm of an L-house.
    pub fn arm_side(&self, i: usize) -> usize {
        if self.same(i, LEFT) { LEFT } else { RIGHT }
    }

    pub fn roof(&self, i: usize) -> Roof {
        let h = self.unit(i).height;
        let back_arm = matches!(self.edges[i][BACK], Edge::Cell(_, s) if s == LEFT || s == RIGHT) && self.same(i, BACK);
        if back_arm && self.same(i, LEFT) != self.same(i, RIGHT) && !self.same(i, FRONT) {
            return Roof::Turn;
        }
        let lower = |side| self.height_at(i, side).is_none_or(|n| n < h);
        if lower(LEFT) && lower(RIGHT) { Roof::AlongZ } else { Roof::AlongX }
    }

    pub fn end(&self, i: usize, side: usize, seam: bool) -> End {
        match self.height_at(i, side) {
            None => End::Gable,
            Some(n) => match n.cmp(&self.unit(i).height) {
                Ordering::Less => End::Gable,
                Ordering::Equal if seam => End::Seam,
                _ => End::Open,
            },
        }
    }

    /// Neighbors of the same height: one house unless a seam separates them.
    pub fn joined(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        let h = self.unit(i).height;
        self.neighbors(i).filter(move |&n| self.unit(n).height == h)
    }
}
