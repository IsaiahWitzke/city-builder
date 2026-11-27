use bevy::prelude::*;

/// A square grid of points 1 unit apart. Cell `(i, j)` has the corners
/// c0 = (i, j), c1 = (i + 1, j), c2 = (i + 1, j + 1), c3 = (i, j + 1): -x-z, +x-z, +x+z, -x+z.
pub struct Grid {
    pub size: IVec2,
    pub origin: Vec2,
}

impl Grid {
    pub fn new(size: IVec2, origin: Vec2) -> Self {
        Grid { size, origin }
    }

    pub fn contains(&self, p: IVec2) -> bool {
        p.x >= 0 && p.y >= 0 && p.x < self.size.x && p.y < self.size.y
    }

    /// Only points with a complete ring of 4 cells around them can be filled.
    pub fn fillable(&self, p: IVec2) -> bool {
        p.x >= 1 && p.y >= 1 && p.x < self.size.x - 1 && p.y < self.size.y - 1
    }

    pub fn position(&self, p: IVec2) -> Vec2 {
        self.origin + p.as_vec2()
    }

    pub fn cells(&self) -> impl Iterator<Item = IVec2> + '_ {
        (0..self.size.y - 1).flat_map(move |j| (0..self.size.x - 1).map(move |i| IVec2::new(i, j)))
    }

    pub fn corners(cell: IVec2) -> [IVec2; 4] {
        [cell, cell + IVec2::X, cell + IVec2::ONE, cell + IVec2::Y]
    }

    /// The cells that have `p` as a corner.
    pub fn cells_around(&self, p: IVec2) -> Vec<IVec2> {
        [p, p - IVec2::X, p - IVec2::ONE, p - IVec2::Y]
            .into_iter()
            .filter(|c| c.x >= 0 && c.y >= 0 && c.x < self.size.x - 1 && c.y < self.size.y - 1)
            .collect()
    }

    /// The 4 corner positions of a cell, in the order c0..c3.
    pub fn quad(&self, cell: IVec2) -> [Vec2; 4] {
        Grid::corners(cell).map(|p| self.position(p))
    }

    pub fn nearest_point(&self, at: Vec2) -> IVec2 {
        (at - self.origin).round().as_ivec2()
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
        let count = (grid.size.x * grid.size.y) as usize;
        Board { grid, keys: vec![None; count] }
    }

    fn index(&self, p: IVec2) -> usize {
        (p.y * self.grid.size.x + p.x) as usize
    }

    pub fn key(&self, p: IVec2) -> Option<Key> {
        if self.grid.contains(p) { self.keys[self.index(p)] } else { None }
    }

    /// Sets a fillable point. Returns false when nothing changed.
    pub fn set(&mut self, p: IVec2, key: Option<Key>) -> bool {
        if !self.grid.fillable(p) || self.key(p) == key {
            return false;
        }
        let i = self.index(p);
        self.keys[i] = key;
        true
    }

    pub fn clear(&mut self) {
        self.keys.iter_mut().for_each(|k| *k = None);
    }

    pub fn filled(&self) -> usize {
        self.keys.iter().filter(|k| k.is_some()).count()
    }
}
