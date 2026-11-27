use bevy::math::Affine3A;
use bevy::prelude::*;

use crate::grid::{Board, Key};
use crate::params::Params;
use crate::pieces::{Detail, Slot};
use crate::roofs::{self, Model, Plan};

/// A slot placed in the standard cell: `frame` turns or mirrors it to its corner or edge. `key` is the
/// building that the piece belongs to.
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    pub slot: Slot,
    pub key: Key,
    pub frame: Affine3A,
    pub detail: Detail,
}

/// The turn of the standard cell that moves corner c0 to corner ck (and edge c0-c1 to edge ck-ck+1).
pub fn turn(k: usize) -> Affine3A {
    Affine3A::from_rotation_y(-std::f32::consts::FRAC_PI_2 * k as f32)
}

/// Mirrors x: swaps c0 and c1.
fn mirror_x() -> Affine3A {
    Affine3A::from_scale(Vec3::new(-1.0, 1.0, 1.0))
}

/// The roof over the quarter of one filled corner, in the real cell: heights above the wall top at the
/// corner, the middle of the edge toward the next corner (u), the center, and the middle of the edge
/// toward the previous corner (v). `rim` is the parapet of a terrace.
#[derive(Clone, Copy)]
struct Quarter {
    slot: Slot,
    heights: [f32; 4],
    rim: f32,
}

/// A wall under a roof stops this far below the roof surface, so the two do not overlap.
const UNDER_ROOF: f32 = 0.03;

impl Quarter {
    /// How high a wall reaches at the middle of the u edge (1), the center (2), or the middle of the v
    /// edge (3): just under the roof, or to the top of a terrace parapet.
    fn top(&self, index: usize) -> f32 {
        if self.rim > 0.0 { self.rim } else { (self.heights[index] - UNDER_ROOF).max(0.0) }
    }

    /// The height of the roof or parapet itself, for party walls that stand above it.
    fn peak(&self, index: usize) -> f32 {
        self.heights[index] + self.rim
    }
}

fn quarter(board: &Board, plan: &Plan, params: &Params, corners: [usize; 4], k: usize, key: Key) -> Quarter {
    let (p, u, opposite, v) = (corners[k], corners[(k + 1) % 4], corners[(k + 2) % 4], corners[(k + 3) % 4]);
    let r = params.roof_rise;
    match plan.model(p) {
        Model::Rows => {
            let (slot, on_v) = roofs::quarter(board, p, u, v, opposite, key);
            Quarter { slot, heights: roofs::row_levels(slot, on_v).map(|l| l * r), rim: 0.0 }
        }
        Model::Strip => {
            let levels = [1.0, roofs::strip_level(board, plan, p, u, key), roofs::strip_center(board, plan, corners, key), roofs::strip_level(board, plan, p, v, key)];
            Quarter { slot: Slot::RoofStrip, heights: levels.map(|l| l * r), rim: 0.0 }
        }
        Model::Terrace => Quarter { slot: Slot::RoofTerrace, heights: [0.0; 4], rim: params.terrace_parapet },
    }
}

/// All pieces of one cell: walls and party walls on its 4 edges, the corner piece of its case, and a
/// roof quarter for each filled corner.
pub fn cell(board: &Board, plan: &Plan, params: &Params, cell: usize) -> Vec<Placed> {
    let corners = board.grid.cells[cell];
    let keys = corners.map(|p| board.key(p));
    let quarters: [Option<Quarter>; 4] = std::array::from_fn(|k| keys[k].map(|key| quarter(board, plan, params, corners, k, key)));
    let mut out = Vec::new();
    let place = |slot, key, frame, detail| Placed { slot, key, frame, detail };

    for k in 0..4 {
        let next = (k + 1) % 4;
        match (keys[k], keys[next]) {
            (Some(a), None) => {
                let q = quarters[k].unwrap();
                out.push(place(Slot::WallHalf, a, turn(k), Detail { fill: [q.top(1), q.top(2)], ..default() }));
            }
            (None, Some(b)) => {
                let q = quarters[next].unwrap();
                out.push(place(Slot::WallHalf, b, turn(k) * mirror_x(), Detail { fill: [q.top(3), q.top(2)], ..default() }));
            }
            (Some(a), Some(b)) if a != b => {
                let (qa, qb) = (quarters[k].unwrap(), quarters[next].unwrap());
                let party = [qa.peak(1).max(qb.peak(3)), qa.peak(2).max(qb.peak(2))];
                out.push(place(Slot::PartyWallHalf, a, turn(k), Detail { party, ..default() }));
            }
            _ => {}
        }
    }

    let filled: Vec<usize> = (0..4).filter(|&k| keys[k].is_some()).collect();
    let corner = match filled.as_slice() {
        [k] => Some((Slot::CornerOuter, *k)),
        [a, b] if (b - a) == 2 => Some((Slot::CornerDiagonal, *a)),
        [0, 3] => Some((Slot::JointStraight, 3)),
        [a, _] => Some((Slot::JointStraight, *a)),
        [_, _, _] => {
            let empty = (0..4).find(|k| keys[*k].is_none()).unwrap();
            Some((Slot::CornerInner, (empty + 2) % 4))
        }
        _ => None,
    };
    if let Some((slot, k)) = corner {
        out.push(place(slot, keys[k].unwrap(), turn(k), Detail::default()));
    }

    for k in 0..4 {
        let (Some(key), Some(q)) = (keys[k], quarters[k]) else { continue };
        let terrace = q.slot == Slot::RoofTerrace;
        let open_u = keys[(k + 1) % 4].is_none() && !terrace;
        let open_v = keys[(k + 3) % 4].is_none() && !terrace;
        let detail = Detail { overhang: [open_u, open_v], heights: q.heights, terrace, ..default() };
        out.push(place(q.slot, key, turn(k), detail));
    }
    out
}
