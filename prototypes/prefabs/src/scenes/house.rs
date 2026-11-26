use bevy::prelude::*;

use super::prefabs::{town_road, ROAD_Z};
use super::{spawn_building, Ctx, Mode, YARD};
use crate::buildings;
use crate::prefab::{BuildingKit, Wall};

pub const HOUSE_X: [f32; 4] = [-5.25, -1.75, 1.75, 5.25];

pub fn spawn(ctx: &mut Ctx, root: Entity) {
    ctx.town_grass(root);
    town_road(ctx, root, ROAD_Z, None, BuildingKit::Town);
    for (k, x) in HOUSE_X.into_iter().enumerate() {
        ctx.plane(root, Vec2::new(3.2, 2.8), Vec3::new(x, 0.002, -0.9), YARD);
        let upper = if k % 2 == 0 { Wall::Timber } else { Wall::Stone };
        spawn_building(ctx, root, buildings::house(upper, k % 2 == 1), Transform::from_xyz(x, 0.0, -1.5), Mode::Stage);
    }
}
