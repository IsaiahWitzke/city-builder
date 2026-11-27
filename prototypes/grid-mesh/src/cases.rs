use bevy::math::{Affine3A, Mat3};
use bevy::prelude::*;

use crate::grid::{Board, Grid, Key};
use crate::pieces::{Detail, Slot};
use crate::roofs;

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

/// Mirrors across the diagonal through c0 and c2: swaps c1 and c3.
fn mirror_diagonal() -> Affine3A {
    Affine3A::from_mat3(Mat3::from_cols(Vec3::Z, Vec3::Y, Vec3::X))
}

/// True when the roof quarter has a ridge on its line toward the next corner (`toward_u`) or toward
/// the previous corner.
fn ridge_on(quarter: (Slot, bool), toward_u: bool) -> bool {
    let (slot, on_v) = quarter;
    match slot {
        Slot::RoofFlat | Slot::RoofValley => true,
        Slot::RoofSlope | Slot::RoofGable => on_v != toward_u,
        _ => false,
    }
}

/// All pieces of one cell: walls and party walls on its 4 edges, the corner piece of its case, and a
/// roof quarter for each filled corner.
pub fn cell(board: &Board, cell: IVec2) -> Vec<Placed> {
    let corners = Grid::corners(cell);
    let keys = corners.map(|p| board.key(p));
    let quarters: [Option<(Slot, bool)>; 4] = std::array::from_fn(|k| {
        keys[k].map(|key| roofs::quarter(board, corners[k], corners[(k + 1) % 4], corners[(k + 3) % 4], corners[(k + 2) % 4], key))
    });
    let mut out = Vec::new();
    let place = |slot, key, frame| Placed { slot, key, frame, detail: Detail::default() };

    for k in 0..4 {
        let next = (k + 1) % 4;
        match (keys[k], keys[next]) {
            (Some(a), None) => out.push(place(Slot::WallHalf, a, turn(k))),
            (None, Some(b)) => out.push(place(Slot::WallHalf, b, turn(k) * mirror_x())),
            (Some(a), Some(b)) if a != b => {
                let (qa, qb) = (quarters[k].unwrap(), quarters[next].unwrap());
                let middle = ridge_on(qa, true) || ridge_on(qb, false);
                let center = qa.0 == Slot::RoofFlat || qb.0 == Slot::RoofFlat;
                let party = [middle as u8 as f32, center as u8 as f32];
                out.push(Placed { detail: Detail { party, ..default() }, ..place(Slot::PartyWallHalf, a, turn(k)) });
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
        out.push(place(slot, keys[k].unwrap(), turn(k)));
    }

    for k in 0..4 {
        let (Some(key), Some((slot, on_v))) = (keys[k], quarters[k]) else { continue };
        let open_u = keys[(k + 1) % 4].is_none();
        let open_v = keys[(k + 3) % 4].is_none();
        let (frame, overhang) = if on_v { (turn(k) * mirror_diagonal(), [open_v, open_u]) } else { (turn(k), [open_u, open_v]) };
        out.push(Placed { detail: Detail { overhang, ..default() }, ..place(slot, key, frame) });
    }
    out
}
