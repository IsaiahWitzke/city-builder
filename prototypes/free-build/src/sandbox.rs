use std::collections::HashSet;

use bevy::prelude::*;

use crate::pieces::{self, Looks};
use crate::roads::{Network, HALF, TOLERANCE};
use crate::units::{Town, Unit};
use crate::geom;

pub const MAX_STOREYS: u8 = 3;

#[derive(Resource)]
pub struct Sandbox {
    pub roads: Network,
    pub town: Town,
    pub looks: Looks,
    pub wfc: bool,
    pub seed: u64,
    /// Units whose meshes must be built again.
    pub dirty: HashSet<usize>,
    pub roads_dirty: bool,
}

impl Sandbox {
    pub fn new(roads: Network, wfc: bool, seed: u64) -> Self {
        Sandbox { roads, town: Town::default(), looks: Looks::default(), wfc, seed, dirty: HashSet::new(), roads_dirty: true }
    }

    fn mark_with_neighbors(&mut self, i: usize) {
        self.dirty.insert(i);
        if self.town.get(i).is_some() {
            let neighbors: Vec<usize> = self.town.neighbors(i).collect();
            self.dirty.extend(neighbors);
        }
    }

    /// After a change at unit `center`: new sides, new looks near `center`, and dirty meshes.
    fn units_changed(&mut self, center: usize) {
        let changed = self.town.relink(&self.roads);
        let old = std::mem::take(&mut self.looks);
        self.looks = pieces::solve(&self.town, Some((&old, center)), self.seed);
        for i in changed {
            self.mark_with_neighbors(i);
        }
        self.mark_with_neighbors(center);
        let looks_changed: Vec<usize> = self.town.ids().filter(|&i| old.of.get(i) != self.looks.of.get(i)).collect();
        for i in looks_changed {
            self.mark_with_neighbors(i);
        }
        for &(a, b) in old.seams.symmetric_difference(&self.looks.seams) {
            self.dirty.insert(a);
            self.dirty.insert(b);
        }
    }

    pub fn place(&mut self, quad: [Vec2; 4]) -> usize {
        let i = self.town.add(Unit { quad, height: 1 });
        self.units_changed(i);
        i
    }

    pub fn change_height(&mut self, i: usize, delta: i32) {
        let height = (self.town.unit(i).height as i32 + delta).clamp(0, MAX_STOREYS as i32) as u8;
        if height == self.town.unit(i).height {
            return;
        }
        let neighbors: Vec<usize> = self.town.neighbors(i).collect();
        self.dirty.extend(neighbors.iter().copied());
        if height == 0 {
            self.town.remove(i);
            self.dirty.insert(i);
            let changed = self.town.relink(&self.roads);
            self.dirty.extend(changed);
            if let Some(&n) = neighbors.first() {
                self.units_changed(n);
            }
            return;
        }
        self.town.set_height(i, height);
        self.units_changed(i);
    }

    /// After a road edit: units that touch a road now, or no longer, get new walls.
    pub fn roads_changed(&mut self) {
        self.roads_dirty = true;
        let changed = self.town.relink(&self.roads);
        for i in changed {
            self.mark_with_neighbors(i);
        }
    }

    pub fn resolve_all(&mut self) {
        self.town.relink(&self.roads);
        self.looks = pieces::solve(&self.town, None, self.seed);
        self.dirty.extend(self.town.ids());
    }

    pub fn mark_all(&mut self) {
        self.dirty.extend(self.town.ids());
    }

    /// True when the road center line `curve` keeps clear of every house.
    pub fn road_clear(&self, curve: &[Vec2]) -> bool {
        self.town.ids().all(|i| geom::poly_polyline(&self.town.unit(i).quad, curve) >= HALF - TOLERANCE)
    }

    /// True when the edges at node `n` keep clear of every house.
    pub fn node_clear(&self, n: usize) -> bool {
        self.roads.edges_at(n).iter().all(|&e| self.road_clear(&self.roads.edge(e).curve))
    }
}
