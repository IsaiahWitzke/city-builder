use std::cmp::Ordering;

use bevy::prelude::*;

pub const FRONT: usize = 0;
pub const BACK: usize = 1;
pub const LEFT: usize = 2;
pub const RIGHT: usize = 3;
pub const SIDES: [usize; 4] = [FRONT, BACK, LEFT, RIGHT];

/// Direction of a side in the cell's frame (x, z). The front points to the road.
pub fn dir(side: usize) -> Vec2 {
    [Vec2::Y, Vec2::NEG_Y, Vec2::NEG_X, Vec2::X][side]
}

/// What is on the other side of an edge of a cell.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edge {
    Road,
    Court,
    Cell(usize),
}

pub struct Cell {
    /// Back-left, back-right, front-right, front-left, in world x/z. The cell's +Z points to the road.
    pub quad: [Vec2; 4],
    pub corner: bool,
    /// Front, back, left (-X), right (+X).
    pub edges: [Edge; 4],
}

/// A ring of cells along the four sides of a block. Cell `i` touches cells `i - 1` and `i + 1`.
pub struct Block {
    pub cells: Vec<Cell>,
    /// The road edge of the block, closed.
    pub outline: Vec<Vec2>,
    /// The courtyard edge, closed.
    pub court: Vec<Vec2>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Roof {
    None,
    /// Ridge along the cell's X: parallel to the road.
    AlongX,
    /// Ridge along the cell's Z: the gable faces the road.
    AlongZ,
    /// Corner cell: the ridge turns from the lateral arm to the back arm.
    Turn,
}

/// What the end of a ridge does at an edge.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum End {
    Gable,
    /// The roof continues into the neighbor, or stops at its taller wall.
    Open,
    /// Same height as the neighbor, but a separate roof.
    Seam,
}

/// Outward normal of a direction along the outline. The corners go clockwise in x/z.
pub fn outward(d: Vec2) -> Vec2 {
    Vec2::new(d.y, -d.x).normalize()
}

struct Side {
    p0: Vec2,
    c: Vec2,
    p1: Vec2,
    lengths: Vec<f32>,
}

const SAMPLES: usize = 256;

impl Side {
    fn new(p0: Vec2, p1: Vec2, bulge: f32) -> Self {
        let c = (p0 + p1) * 0.5 + outward(p1 - p0) * bulge;
        let mut side = Side { p0, c, p1, lengths: vec![0.0] };
        for k in 1..=SAMPLES {
            let a = side.at((k - 1) as f32 / SAMPLES as f32);
            let b = side.at(k as f32 / SAMPLES as f32);
            let total = side.lengths[k - 1] + a.distance(b);
            side.lengths.push(total);
        }
        side
    }

    fn at(&self, t: f32) -> Vec2 {
        let u = 1.0 - t;
        self.p0 * u * u + self.c * 2.0 * u * t + self.p1 * t * t
    }

    fn tangent(&self, t: f32) -> Vec2 {
        ((self.c - self.p0) * (1.0 - t) + (self.p1 - self.c) * t).normalize()
    }

    fn length(&self) -> f32 {
        self.lengths[SAMPLES]
    }

    fn t_at(&self, s: f32) -> f32 {
        let k = self.lengths.partition_point(|&l| l < s).clamp(1, SAMPLES);
        let (a, b) = (self.lengths[k - 1], self.lengths[k]);
        ((k - 1) as f32 + ((s - a) / (b - a)).clamp(0.0, 1.0)) / SAMPLES as f32
    }
}

/// Front edge `a`–`b`, back edge `c`–`d`; `a`–`c` and `b`–`d` are the lateral edges. `front` is the
/// outward direction. Sorts the corners into the cell frame.
fn cell(a: Vec2, b: Vec2, c: Vec2, d: Vec2, front: Vec2, lateral_ac: Edge, lateral_bd: Edge, back: Edge, corner: bool) -> Cell {
    let right = Vec2::new(front.y, -front.x);
    if (b - a).dot(right) > 0.0 {
        Cell { quad: [c, d, b, a], corner, edges: [Edge::Road, back, lateral_ac, lateral_bd] }
    } else {
        Cell { quad: [d, c, a, b], corner, edges: [Edge::Road, back, lateral_bd, lateral_ac] }
    }
}

impl Block {
    /// `corners` go clockwise in x/z. Side `k` goes from corner `k` to corner `k + 1`, bulges out by
    /// `bulges[k]`, and has `counts[k]` cells between the corner cells. Houses are 1 unit deep.
    pub fn new(corners: [Vec2; 4], bulges: [f32; 4], counts: [usize; 4]) -> Self {
        let sides: Vec<Side> = (0..4).map(|k| Side::new(corners[k], corners[(k + 1) % 4], bulges[k])).collect();
        let inner_corner: Vec<Vec2> = (0..4)
            .map(|k| {
                let a = outward(sides[(k + 3) % 4].tangent(1.0));
                let b = outward(sides[k].tangent(0.0));
                corners[k] - (a + b) / (1.0 + a.dot(b))
            })
            .collect();

        let mut outer = Vec::new();
        let mut inner = Vec::new();
        for (k, side) in sides.iter().enumerate() {
            let n = counts[k];
            let start = (inner_corner[k] - corners[k]).dot(side.tangent(0.0)).max(0.3);
            let end = side.length() - (inner_corner[(k + 1) % 4] - corners[(k + 1) % 4]).dot(-side.tangent(1.0)).max(0.3);
            let ts: Vec<f32> = (0..=n).map(|j| side.t_at(start + (end - start) * j as f32 / n as f32)).collect();
            let o: Vec<Vec2> = ts.iter().map(|&t| side.at(t)).collect();
            let raw: Vec<Vec2> = ts.iter().zip(&o).map(|(&t, &p)| p - outward(side.tangent(t))).collect();
            let fix0 = inner_corner[k] - raw[0];
            let fix1 = inner_corner[(k + 1) % 4] - raw[n];
            inner.push(raw.iter().enumerate().map(|(j, &p)| p + fix0.lerp(fix1, j as f32 / n as f32)).collect::<Vec<_>>());
            outer.push(o);
        }

        let mut first = [0; 4];
        let mut total = 0;
        for k in 0..4 {
            first[k] = total;
            total += 1 + counts[k];
        }
        let mut cells = Vec::new();
        for k in 0..4 {
            let prev = (k + 3) % 4;
            let corner_index = first[k];
            let before = (corner_index + total - 1) % total;
            let (a, b) = (corners[k], outer[k][0]);
            cells.push(cell(a, b, outer[prev][counts[prev]], inner_corner[k], outward(b - a), Edge::Road, Edge::Cell(corner_index + 1), Edge::Cell(before), true));
            let n = counts[k];
            for j in 0..n {
                let index = corner_index + 1 + j;
                let left = Edge::Cell(index - 1);
                let right = if j + 1 == n { Edge::Cell(first[(k + 1) % 4]) } else { Edge::Cell(index + 1) };
                let (a, b) = (outer[k][j], outer[k][j + 1]);
                cells.push(cell(a, b, inner[k][j], inner[k][j + 1], outward(b - a), left, right, Edge::Court, false));
            }
        }

        let mut outline = Vec::new();
        for side in &sides {
            outline.extend((0..24).map(|k| side.at(k as f32 / 24.0)));
        }
        let court = (0..4).flat_map(|k| inner[k][..counts[k]].to_vec()).collect();
        Block { cells, outline, court }
    }

    pub fn next(&self, i: usize) -> usize {
        (i + 1) % self.cells.len()
    }

    pub fn prev(&self, i: usize) -> usize {
        (i + self.cells.len() - 1) % self.cells.len()
    }

    pub fn distance(&self, a: usize, b: usize) -> usize {
        let n = self.cells.len();
        ((a + n - b) % n).min((b + n - a) % n)
    }

    fn height_at(&self, heights: &[u8], i: usize, side: usize) -> Option<u8> {
        match self.cells[i].edges[side] {
            Edge::Cell(n) => Some(heights[n]),
            _ => None,
        }
    }

    /// The lateral side (LEFT or RIGHT) of a corner cell that touches the next arm.
    pub fn arm_side(&self, i: usize) -> usize {
        if matches!(self.cells[i].edges[LEFT], Edge::Cell(_)) { LEFT } else { RIGHT }
    }

    pub fn roof(&self, heights: &[u8], i: usize) -> Roof {
        let h = heights[i];
        if h == 0 {
            return Roof::None;
        }
        if self.cells[i].corner {
            let arm = self.height_at(heights, i, self.arm_side(i)) == Some(h);
            let back = self.height_at(heights, i, BACK) == Some(h);
            return match (arm, back) {
                (true, true) => Roof::Turn,
                (false, true) => Roof::AlongZ,
                _ => Roof::AlongX,
            };
        }
        let lower = |side| self.height_at(heights, i, side).is_none_or(|n| n < h);
        if lower(LEFT) && lower(RIGHT) { Roof::AlongZ } else { Roof::AlongX }
    }

    pub fn end(&self, heights: &[u8], i: usize, side: usize, seam: bool) -> End {
        match self.height_at(heights, i, side) {
            None => End::Gable,
            Some(n) => match n.cmp(&heights[i]) {
                Ordering::Less => End::Gable,
                Ordering::Equal if seam => End::Seam,
                _ => End::Open,
            },
        }
    }
}
