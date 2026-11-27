use std::collections::{HashMap, HashSet, VecDeque};

use crate::grid::{Board, Key};
use crate::pieces::Slot;

fn same(board: &Board, p: usize, key: Key) -> bool {
    board.key(p) == Some(key)
}

/// `Simple`: every building uses the row rules (narrow roofs, flat tops inside blocks).
/// `Townscaper`: 2-wide strips get one big roof, and other wide shapes get a flat terrace.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RoofStyle {
    Simple,
    Townscaper,
}

/// The roof of one building (a connected group of points with the same key).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Model {
    /// No cell has all 4 corners in the building: 1 point wide everywhere. Ridges run along grid lines.
    Rows,
    /// The full cells form one chain through opposite cell edges, and every point is a corner of the
    /// chain: 2 points wide everywhere. One ridge runs down the middle of the chain.
    Strip,
    /// Any other shape: a flat roof with a parapet.
    Terrace,
}

/// The roof model of each point, and for strips the side of the ridge (0 or 1) that each point is on.
pub struct Plan {
    model: Vec<Model>,
    side: Vec<u8>,
}

impl Plan {
    pub fn new(board: &Board, style: RoofStyle) -> Plan {
        let n = board.grid.points.len();
        let mut plan = Plan { model: vec![Model::Rows; n], side: vec![0; n] };
        if style == RoofStyle::Simple {
            return plan;
        }
        let mut seen = vec![false; n];
        for start in 0..n {
            let Some(key) = board.key(start) else { continue };
            if seen[start] {
                continue;
            }
            let mut members = vec![start];
            seen[start] = true;
            let mut queue = VecDeque::from([start]);
            while let Some(p) = queue.pop_front() {
                for &q in board.grid.neighbors(p) {
                    if !seen[q] && same(board, q, key) {
                        seen[q] = true;
                        members.push(q);
                        queue.push_back(q);
                    }
                }
            }
            let (model, sides) = classify(board, &members);
            for &p in &members {
                plan.model[p] = model;
                plan.side[p] = sides.get(&p).copied().unwrap_or(0);
            }
        }
        plan
    }

    pub fn model(&self, p: usize) -> Model {
        self.model[p]
    }

    pub fn side(&self, p: usize) -> u8 {
        self.side[p]
    }
}

/// The other cell that shares the edge from `a` to `b`, if any.
fn across(board: &Board, cell: usize, a: usize, b: usize) -> Option<usize> {
    board.grid.cells_around(a).iter().copied().find(|&c| c != cell && board.grid.cells[c].contains(&b))
}

fn classify(board: &Board, members: &[usize]) -> (Model, HashMap<usize, u8>) {
    let grid = &board.grid;
    let set: HashSet<usize> = members.iter().copied().collect();
    let mut full: Vec<usize> = members.iter().flat_map(|&p| grid.cells_around(p).iter().copied()).filter(|&c| grid.cells[c].iter().all(|p| set.contains(p))).collect();
    full.sort();
    full.dedup();
    if full.is_empty() {
        return (Model::Rows, HashMap::new());
    }
    let is_full: HashSet<usize> = full.iter().copied().collect();

    let mut axis: HashMap<usize, usize> = HashMap::new();
    for &f in &full {
        let c = grid.cells[f];
        let shared: Vec<usize> = (0..4).filter(|&k| across(board, f, c[k], c[(k + 1) % 4]).is_some_and(|g| is_full.contains(&g))).collect();
        let a = match shared.as_slice() {
            [] => {
                let len = |k: usize| grid.points[c[k]].distance(grid.points[c[(k + 1) % 4]]);
                if len(0) + len(2) <= len(1) + len(3) { 0 } else { 1 }
            }
            [k] => k % 2,
            [k, l] if (k + 2) % 4 == *l => k % 2,
            _ => return (Model::Terrace, HashMap::new()),
        };
        axis.insert(f, a);
    }

    let mut sides: HashMap<usize, u8> = HashMap::new();
    let mut queue = VecDeque::from([full[0]]);
    let mut done: HashSet<usize> = HashSet::from([full[0]]);
    while let Some(f) = queue.pop_front() {
        let c = grid.cells[f];
        let a = axis[&f];
        let one = [c[(a + 1) % 4], c[(a + 2) % 4]];
        let zero = [c[(a + 3) % 4], c[a]];
        let known = one.iter().find_map(|p| sides.get(p).copied()).or_else(|| zero.iter().find_map(|p| sides.get(p).map(|s| 1 - s)));
        let label = known.unwrap_or(1);
        for (points, value) in [(one, label), (zero, 1 - label)] {
            for p in points {
                if *sides.entry(p).or_insert(value) != value {
                    return (Model::Terrace, HashMap::new());
                }
            }
        }
        for k in [a, (a + 2) % 4] {
            if let Some(g) = across(board, f, c[k], c[(k + 1) % 4]).filter(|g| is_full.contains(g))
                && done.insert(g) {
                    queue.push_back(g);
                }
        }
    }
    if done.len() != full.len() || members.iter().any(|p| !sides.contains_key(p)) {
        return (Model::Terrace, HashMap::new());
    }
    (Model::Strip, sides)
}

/// True when a ridge runs from point `p` along the grid line to its neighbor `toward` (row rules).
/// Ridges join points of the same building. At the end of a row (one neighbor), the ridge continues
/// along the straight continuation of the row to the outer wall, which gives a gable. A point with no
/// neighbors gets a ridge along its straightest line. Where a building turns or branches, ridges do
/// not continue past the point, which gives a hip at the outer corner.
pub fn ridge(board: &Board, p: usize, toward: usize, key: Key) -> bool {
    if same(board, toward, key) {
        return true;
    }
    let grid = &board.grid;
    let mut joined = grid.neighbors(p).iter().copied().filter(|&q| same(board, q, key));
    match (joined.next(), joined.next()) {
        (None, _) => grid.line(p).is_some_and(|(a, b)| toward == a || toward == b),
        (Some(q), None) => grid.opposite(p, q) == Some(toward),
        _ => false,
    }
}

/// The row-rule roof piece for the quarter of a cell next to its filled corner `p`, with its ridge
/// on the line toward `u` (`false`) or toward `v` (`true`).
pub fn quarter(board: &Board, p: usize, u: usize, v: usize, opposite: usize, key: Key) -> (Slot, bool) {
    let on_u = ridge(board, p, u, key);
    let on_v = ridge(board, p, v, key);
    match (on_u, on_v) {
        (true, true) if same(board, opposite, key) => (Slot::RoofFlat, false),
        (true, true) => (Slot::RoofValley, false),
        (true, false) => (if same(board, u, key) { Slot::RoofSlope } else { Slot::RoofGable }, false),
        (false, true) => (if same(board, v, key) { Slot::RoofSlope } else { Slot::RoofGable }, true),
        (false, false) => (Slot::RoofHip, false),
    }
}

/// Roof heights of a row-rule quarter, in steps of `roof_rise`, at the corner, the middle of the edge
/// toward `u`, the cell center, and the middle of the edge toward `v`.
pub fn row_levels(slot: Slot, on_v: bool) -> [f32; 4] {
    let l = match slot {
        Slot::RoofSlope | Slot::RoofGable => [1.0, 1.0, 0.0, 0.0],
        Slot::RoofHip => [1.0, 0.0, 0.0, 0.0],
        Slot::RoofValley => [1.0, 1.0, 0.0, 1.0],
        _ => [1.0; 4],
    };
    if on_v { [l[0], l[3], l[2], l[1]] } else { l }
}

/// The strip roof height, in steps of `roof_rise`, at the middle of the edge from strip point `p` to
/// its neighbor `q`: 2 on the ridge (a cross edge of the strip), 1 on a row of points, and at a row
/// end 1 where the row continues (under the gable) and 0 at an eave.
pub fn strip_level(board: &Board, plan: &Plan, p: usize, q: usize, key: Key) -> f32 {
    if same(board, q, key) {
        return if plan.side(p) != plan.side(q) { 2.0 } else { 1.0 };
    }
    let mut along = board.grid.neighbors(p).iter().copied().filter(|&r| same(board, r, key) && plan.side(r) == plan.side(p));
    match (along.next(), along.next()) {
        (Some(r), None) if board.grid.opposite(p, r) == Some(q) => 1.0,
        _ => 0.0,
    }
}

/// The strip roof height at a cell center: 2 where the ridge passes (a full cell, or the cell beyond
/// a strip end, under the gable), else 0.
pub fn strip_center(board: &Board, plan: &Plan, corners: [usize; 4], key: Key) -> f32 {
    let ridge = (0..4).any(|k| {
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        same(board, a, key) && same(board, b, key) && plan.side(a) != plan.side(b)
    });
    if ridge { 2.0 } else { 0.0 }
}
