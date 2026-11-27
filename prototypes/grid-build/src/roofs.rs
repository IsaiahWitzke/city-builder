use bevy::prelude::*;

use crate::grid::{Board, Key};
use crate::library::Slot;

fn same(board: &Board, p: IVec2, key: Key) -> bool {
    board.key(p) == Some(key)
}

/// True when a ridge runs from point `p` in direction `dir` (one grid step). Ridges join points of the
/// same building. At the end of a row the ridge continues to the outer wall (a gable). A point
/// with no neighbors gets a ridge along X. Where ridges turn (neighbors along both axes), they do not
/// continue past the point (a hip).
pub fn ridge(board: &Board, p: IVec2, dir: IVec2, key: Key) -> bool {
    if same(board, p + dir, key) {
        return true;
    }
    let along_x = same(board, p + IVec2::X, key) || same(board, p + IVec2::NEG_X, key);
    let along_z = same(board, p + IVec2::Y, key) || same(board, p + IVec2::NEG_Y, key);
    let dir_x = dir.x != 0;
    match (along_x, along_z) {
        (false, false) | (true, false) => dir_x,
        (false, true) => !dir_x,
        (true, true) => false,
    }
}

/// The roof piece for the quarter of a cell next to its filled corner `p`. `u` and `v` are the two
/// cell corners next to `p`, and `opposite` the corner across the cell. The slot is drawn with its
/// ridge on the line toward `u`; `true` means that the piece must be mirrored onto the line toward
/// `v`.
pub fn quarter(board: &Board, p: IVec2, u: IVec2, v: IVec2, opposite: IVec2, key: Key) -> (Slot, bool) {
    let on_u = ridge(board, p, u - p, key);
    let on_v = ridge(board, p, v - p, key);
    match (on_u, on_v) {
        (true, true) if same(board, opposite, key) => (Slot::RoofFlat, false),
        (true, true) => (Slot::RoofValley, false),
        (true, false) => (if same(board, u, key) { Slot::RoofSlope } else { Slot::RoofGable }, false),
        (false, true) => (if same(board, v, key) { Slot::RoofSlope } else { Slot::RoofGable }, true),
        (false, false) => (Slot::RoofHip, false),
    }
}
