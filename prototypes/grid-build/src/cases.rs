use bevy::math::{Affine3A, Mat3};
use bevy::prelude::*;

use crate::grid::{Board, Grid, Key};
use crate::library::Slot;
use crate::roofs;

/// Which material a piece gets.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Group {
    Walls(u8),
    Roof(u8),
    Party,
}

/// A library slot placed in the standard cell: `frame` turns or mirrors it to its corner or edge.
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    pub slot: Slot,
    pub group: Group,
    pub frame: Affine3A,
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

pub fn walls(key: Key) -> Group {
    Group::Walls(key.kind)
}

pub fn roof(key: Key) -> Group {
    Group::Roof(key.family)
}

/// All pieces of one cell: walls and party walls on its 4 edges, the corner piece of its case, and a
/// roof quarter for each filled corner.
pub fn cell(board: &Board, cell: IVec2) -> Vec<Placed> {
    let corners = Grid::corners(cell);
    let keys = corners.map(|p| board.key(p));
    let mut out = Vec::new();

    for k in 0..4 {
        let next = (k + 1) % 4;
        match (keys[k], keys[next]) {
            (Some(a), None) => out.push(Placed { slot: Slot::WallHalf, group: walls(a), frame: turn(k) }),
            (None, Some(b)) => out.push(Placed { slot: Slot::WallHalf, group: walls(b), frame: turn(k) * mirror_x() }),
            (Some(a), Some(b)) if a != b => out.push(Placed { slot: Slot::PartyWallHalf, group: Group::Party, frame: turn(k) }),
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
        out.push(Placed { slot, group: walls(keys[k].unwrap()), frame: turn(k) });
    }

    for k in 0..4 {
        let Some(key) = keys[k] else { continue };
        let (slot, on_v) = roofs::quarter(board, corners[k], corners[(k + 1) % 4], corners[(k + 3) % 4], corners[(k + 2) % 4], key);
        let frame = if on_v { turn(k) * mirror_diagonal() } else { turn(k) };
        out.push(Placed { slot, group: roof(key), frame });
    }
    out
}
