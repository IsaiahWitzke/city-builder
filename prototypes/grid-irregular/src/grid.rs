use std::collections::HashMap;

use bevy::prelude::*;

use crate::rng::Lcg;

/// Two grid lines from a point are opposite (one line through the point) when the angle between them
/// is at least this.
const STRAIGHT: f32 = 130.0;

/// A grid of points and 4-sided cells. Each cell lists its corners c0..c3 counterclockwise in x/z (the
/// order of the standard cell: -x-z, +x-z, +x+z, -x+z).
pub struct Grid {
    pub points: Vec<Vec2>,
    pub cells: Vec<[usize; 4]>,
    boundary: Vec<bool>,
    /// Neighbors along grid lines, sorted by angle.
    neighbors: Vec<Vec<usize>>,
    cells_of: Vec<Vec<usize>>,
    /// The two neighbors that make the straightest line through each point.
    line: Vec<Option<(usize, usize)>>,
    /// For a square grid: points per side.
    square: Option<IVec2>,
}

fn signed_area(poly: &[Vec2]) -> f32 {
    (0..poly.len()).map(|k| poly[k].perp_dot(poly[(k + 1) % poly.len()])).sum::<f32>() * 0.5
}

fn edge(a: usize, b: usize) -> (usize, usize) {
    (a.min(b), a.max(b))
}

fn rotate(v: Vec2, angle: f32) -> Vec2 {
    Vec2::from_angle(angle).rotate(v)
}

impl Grid {
    /// A square grid of points 1 unit apart. Point (i, j) has the id j * size.x + i.
    pub fn square(size: IVec2, origin: Vec2) -> Grid {
        let points = (0..size.y).flat_map(|j| (0..size.x).map(move |i| origin + Vec2::new(i as f32, j as f32))).collect();
        let id = |i: i32, j: i32| (j * size.x + i) as usize;
        let cells = (0..size.y - 1).flat_map(|j| (0..size.x - 1).map(move |i| [id(i, j), id(i + 1, j), id(i + 1, j + 1), id(i, j + 1)])).collect();
        let mut grid = Grid::from_cells(points, cells);
        grid.square = Some(size);
        grid
    }

    /// The Townscaper grid: a hexagon of triangles (`radius` triangles from the center to a side, each
    /// `side` long). Random pairs of neighbor triangles join into quads. Then every shape is divided
    /// from its center to the middle of each side, so all cells have 4 sides. Last, `relax` steps move
    /// the inner points so that each cell comes closer to a square.
    pub fn townscaper(radius: i32, side: f32, seed: u64, relax: usize) -> Grid {
        let mut rng = Lcg(seed.wrapping_mul(2654435761).wrapping_add(17));
        let inside = |q: i32, r: i32| q.abs() <= radius && r.abs() <= radius && (q + r).abs() <= radius;
        let mut points: Vec<Vec2> = Vec::new();
        let mut ids: HashMap<(i32, i32), usize> = HashMap::new();
        for r in -radius..=radius {
            for q in -radius..=radius {
                if inside(q, r) {
                    ids.insert((q, r), points.len());
                    points.push(Vec2::new(q as f32 + r as f32 * 0.5, r as f32 * 3f32.sqrt() * 0.5) * side);
                }
            }
        }
        let mut triangles: Vec<Vec<usize>> = Vec::new();
        for r in -radius..=radius {
            for q in -radius..=radius {
                for tri in [[(q, r), (q + 1, r), (q, r + 1)], [(q + 1, r), (q + 1, r + 1), (q, r + 1)]] {
                    if tri.iter().all(|&(a, b)| inside(a, b)) {
                        triangles.push(tri.iter().map(|c| ids[c]).collect());
                    }
                }
            }
        }

        let mut by_edge: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
        for (t, tri) in triangles.iter().enumerate() {
            for k in 0..3 {
                by_edge.entry(edge(tri[k], tri[(k + 1) % 3])).or_default().push(t);
            }
        }
        let mut shared: Vec<((usize, usize), usize, usize)> =
            by_edge.iter().filter(|(_, ts)| ts.len() == 2).map(|(&e, ts)| (e, ts[0], ts[1])).collect();
        shared.sort();
        for i in (1..shared.len()).rev() {
            shared.swap(i, rng.below(i + 1));
        }
        let mut used = vec![false; triangles.len()];
        let mut polygons: Vec<Vec<usize>> = Vec::new();
        for ((a, b), t, u) in shared {
            if used[t] || used[u] {
                continue;
            }
            used[t] = true;
            used[u] = true;
            let other = *triangles[u].iter().find(|&&p| p != a && p != b).unwrap();
            let tri = &triangles[t];
            let k = (0..3).find(|&k| edge(tri[k], tri[(k + 1) % 3]) == (a, b)).unwrap();
            polygons.push(vec![tri[k], other, tri[(k + 1) % 3], tri[(k + 2) % 3]]);
        }
        polygons.extend(triangles.iter().enumerate().filter(|(t, _)| !used[*t]).map(|(_, tri)| tri.clone()));

        let mut middles: HashMap<(usize, usize), usize> = HashMap::new();
        let mut cells: Vec<[usize; 4]> = Vec::new();
        for mut poly in polygons {
            let shape: Vec<Vec2> = poly.iter().map(|&p| points[p]).collect();
            if signed_area(&shape) < 0.0 {
                poly.reverse();
            }
            let n = poly.len();
            let center = points.len();
            points.push(poly.iter().map(|&p| points[p]).sum::<Vec2>() / n as f32);
            let mut middle = |a: usize, b: usize, points: &mut Vec<Vec2>| {
                *middles.entry(edge(a, b)).or_insert_with(|| {
                    points.push((points[a] + points[b]) * 0.5);
                    points.len() - 1
                })
            };
            let mids: Vec<usize> = (0..n).map(|k| middle(poly[k], poly[(k + 1) % n], &mut points)).collect();
            for k in 0..n {
                cells.push([poly[k], mids[k], center, mids[(k + n - 1) % n]]);
            }
        }

        let mut grid = Grid::from_cells(points, cells);
        grid.relax(relax);
        grid.update_lines();
        grid
    }

    /// Moves each inner point toward the corners of the closest squares of its cells.
    fn relax(&mut self, steps: usize) {
        for _ in 0..steps {
            let mut push = vec![Vec2::ZERO; self.points.len()];
            let mut count = vec![0.0f32; self.points.len()];
            for cell in &self.cells {
                let corners = cell.map(|p| self.points[p]);
                let center = corners.iter().copied().sum::<Vec2>() / 4.0;
                let size = corners.iter().map(|&c| (c - center).length()).sum::<f32>() / 4.0;
                let mut toward = Vec2::ZERO;
                for (k, &c) in corners.iter().enumerate() {
                    toward += rotate(c - center, -std::f32::consts::FRAC_PI_2 * k as f32);
                }
                let first = toward.normalize_or(Vec2::X) * size;
                for (k, &p) in cell.iter().enumerate() {
                    let target = center + rotate(first, std::f32::consts::FRAC_PI_2 * k as f32);
                    push[p] += target - corners[k];
                    count[p] += 1.0;
                }
            }
            for p in 0..self.points.len() {
                if !self.boundary[p] && count[p] > 0.0 {
                    self.points[p] += push[p] / count[p] * 0.5;
                }
            }
        }
    }

    fn from_cells(points: Vec<Vec2>, mut cells: Vec<[usize; 4]>) -> Grid {
        for cell in &mut cells {
            if signed_area(&cell.map(|p| points[p])) < 0.0 {
                cell.reverse();
            }
        }
        let n = points.len();
        let mut edges: HashMap<(usize, usize), usize> = HashMap::new();
        let mut cells_of = vec![Vec::new(); n];
        for (c, cell) in cells.iter().enumerate() {
            for k in 0..4 {
                *edges.entry(edge(cell[k], cell[(k + 1) % 4])).or_default() += 1;
                cells_of[cell[k]].push(c);
            }
        }
        let mut boundary = vec![false; n];
        let mut neighbors = vec![Vec::new(); n];
        for (&(a, b), &count) in &edges {
            if count == 1 {
                boundary[a] = true;
                boundary[b] = true;
            }
            neighbors[a].push(b);
            neighbors[b].push(a);
        }
        let mut grid = Grid { points, cells, boundary, neighbors, cells_of, line: vec![None; n], square: None };
        grid.update_lines();
        grid
    }

    fn angle_between(&self, p: usize, a: usize, b: usize) -> f32 {
        (self.points[a] - self.points[p]).angle_to(self.points[b] - self.points[p]).abs().to_degrees()
    }

    fn update_lines(&mut self) {
        for p in 0..self.points.len() {
            let at = self.points[p];
            self.neighbors[p].sort_by(|&a, &b| (self.points[a] - at).to_angle().total_cmp(&(self.points[b] - at).to_angle()));
            let ns = &self.neighbors[p];
            let mut best: Option<(f32, (usize, usize))> = None;
            for (i, &a) in ns.iter().enumerate() {
                for &b in &ns[i + 1..] {
                    let angle = self.angle_between(p, a, b);
                    if angle >= STRAIGHT && best.is_none_or(|(x, _)| angle > x) {
                        best = Some((angle, (a, b)));
                    }
                }
            }
            self.line[p] = best.map(|(_, pair)| pair);
        }
    }

    pub fn fillable(&self, p: usize) -> bool {
        !self.boundary[p]
    }

    pub fn neighbors(&self, p: usize) -> &[usize] {
        &self.neighbors[p]
    }

    pub fn cells_around(&self, p: usize) -> &[usize] {
        &self.cells_of[p]
    }

    /// The neighbor of `p` that continues the grid line from `q` through `p`, if the line is straight
    /// enough.
    pub fn opposite(&self, p: usize, q: usize) -> Option<usize> {
        self.neighbors[p]
            .iter()
            .copied()
            .filter(|&r| r != q)
            .map(|r| (self.angle_between(p, q, r), r))
            .filter(|&(angle, _)| angle >= STRAIGHT)
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, r)| r)
    }

    /// The straightest line through `p`: two neighbors.
    pub fn line(&self, p: usize) -> Option<(usize, usize)> {
        self.line[p]
    }

    pub fn quad(&self, cell: usize) -> [Vec2; 4] {
        self.cells[cell].map(|p| self.points[p])
    }

    pub fn nearest_point(&self, at: Vec2) -> usize {
        (0..self.points.len()).min_by(|&a, &b| self.points[a].distance(at).total_cmp(&self.points[b].distance(at))).unwrap()
    }

    /// Each grid line once.
    pub fn edges(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.neighbors.iter().enumerate().flat_map(|(a, ns)| ns.iter().filter(move |&&b| a < b).map(move |&b| (a, b)))
    }

    /// The id of point (i, j) of a square grid.
    pub fn square_point(&self, at: IVec2) -> usize {
        let size = self.square.expect("not a square grid");
        (at.y * size.x + at.x) as usize
    }

    pub fn square_size(&self) -> Option<IVec2> {
        self.square
    }
}

/// The merge key: points with the same key join into one building.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Key {
    pub family: u8,
    pub kind: u8,
}

pub const KINDS: [&str; 5] = ["house", "grain mill", "bakery", "sawmill", "furniture workshop"];
pub const FAMILIES: [&str; 3] = ["blue", "gold", "purple"];

/// The grid and the key of each filled point.
pub struct Board {
    pub grid: Grid,
    keys: Vec<Option<Key>>,
}

impl Board {
    pub fn new(grid: Grid) -> Self {
        let count = grid.points.len();
        Board { grid, keys: vec![None; count] }
    }

    pub fn key(&self, p: usize) -> Option<Key> {
        self.keys.get(p).copied().flatten()
    }

    /// Sets a fillable point. Returns false when nothing changed.
    pub fn set(&mut self, p: usize, key: Option<Key>) -> bool {
        if !self.grid.fillable(p) || self.key(p) == key {
            return false;
        }
        self.keys[p] = key;
        true
    }

    pub fn clear(&mut self) {
        self.keys.iter_mut().for_each(|k| *k = None);
    }

    pub fn filled(&self) -> usize {
        self.keys.iter().filter(|k| k.is_some()).count()
    }
}
