use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use crate::kit::Pack;
use crate::prefab::{Builder, BuildingKit, Mark, Opening, Side, Spin, Stage, Variant, Wall};

pub const SIZES: [(u32, u32); 4] = [(2, 2), (3, 2), (3, 2), (2, 2)];

/// Grain mill, bakery, sawmill, and furniture workshop.
pub fn all(kit: BuildingKit) -> [Builder; 4] {
    [grain_mill(kit), bakery(kit), sawmill(kit), furniture_workshop(kit)]
}

/// The V0 house: 2 x 2, two storeys, one door for each of its 2 households. `upper` is the wall of
/// the upper storey (timber or stone), for variety.
pub fn house(upper: Wall, flip: bool) -> Builder {
    let mut b = Builder::new(BuildingKit::Town, 2, 2);
    b.construction(2);
    let h = b.half();

    b.stages(Stage::Walls, Stage::Operating);
    b.storey(0, Wall::Stone, |_| Opening::Door);
    b.storey(1, upper, |_| Opening::Window);

    b.stages(Stage::Operating, Stage::Operating);
    b.roof(2);
    let side = if flip { -1.0 } else { 1.0 };
    b.prop(Pack::Furniture, "bench", Vec3::new(side * (h.x + 0.3), 0.0, 0.7), -90.0 * side);
    b.prop(Pack::Avramania, "mdvl_props_barrel_01", Vec3::new(-side * (h.x + 0.25), 0.0, 0.6), 0.0);
    b.log_pile(Vec3::new(-side * (h.x + 0.3), 0.0, -0.3), 0.0);
    b
}

fn new(kit: BuildingKit, index: usize) -> Builder {
    let (width, depth) = SIZES[index];
    Builder::new(kit, width, depth)
}

/// 2 x 2 tower: a stone storey, two timber storeys, and a gable roof with turning sails on the front gable.
fn grain_mill(kit: BuildingKit) -> Builder {
    let mut b = new(kit, 0);
    b.construction(3);
    let h = b.half();

    b.stages(Stage::Walls, Stage::Operating);
    b.storey(0, Wall::Stone, |i| if i == 0 { Opening::Door } else { Opening::Window });
    for storey in 1..3 {
        b.storey(storey, Wall::Timber, |_| Opening::Window);
    }

    b.stages(Stage::Operating, Stage::Operating);
    b.roof(3);

    let hub = match kit {
        BuildingKit::Retro => Vec3::new(0.0, 3.05, h.y + 0.3),
        BuildingKit::Town => Vec3::new(0.0, 3.4, h.y + 0.3),
    };
    let spin = Some(Spin { pivot: hub, axis: Dir3::Z, speed: 0.6 });
    let town_sails = Transform::from_translation(hub).with_rotation(Quat::from_rotation_y(FRAC_PI_2));
    b.spin(spin);
    match kit {
        BuildingKit::Retro => {
            b.variant(Some(Variant::Town));
            b.add(Pack::Town, "windmill", town_sails);
            b.variant(Some(Variant::Retro));
            retro_sails(&mut b, hub);
        }
        BuildingKit::Town => {
            b.add(Pack::Town, "windmill", town_sails);
        }
    }
    b.spin(None).variant(None);

    for (k, x) in [-0.85, -0.6, -0.72].into_iter().enumerate() {
        let y = if k == 2 { 0.17 } else { 0.0 };
        b.prop(Pack::Avramania, "mdvl_food_grain_sack_01", Vec3::new(x, y, h.y + 0.35), k as f32 * 40.0);
    }
    b.prop(Pack::Avramania, "mdvl_props_sack_01", Vec3::new(0.75, 0.0, h.y + 0.3), 20.0);
    b.prop(Pack::Avramania, "mdvl_props_sack_01", Vec3::new(0.95, 0.0, h.y + 0.25), 70.0);
    b
}

/// Four arms of poles with lattice sails, built from Retro Fantasy pieces.
fn retro_sails(b: &mut Builder, hub: Vec3) {
    b.add(
        Pack::Retro,
        "column-wood",
        Transform::from_translation(hub - Vec3::Z * 0.15)
            .with_rotation(Quat::from_rotation_x(FRAC_PI_2))
            .with_scale(Vec3::new(0.8, 0.35, 0.8)),
    );
    for k in 0..4 {
        let turn = Quat::from_rotation_z(k as f32 * FRAC_PI_2);
        let at = |local: Vec3| hub + Vec3::Z * 0.06 + turn * local;
        b.add(
            Pack::Retro,
            "structure-pole",
            Transform::from_translation(at(Vec3::ZERO)).with_rotation(turn).with_scale(Vec3::new(1.0, 1.55, 1.0)),
        );
        b.add(
            Pack::Retro,
            "fence",
            Transform::from_translation(at(Vec3::new(0.2, 0.3, 0.0)))
                .with_rotation(turn)
                .with_scale(Vec3::new(0.34, 2.5, 1.0)),
        );
    }
}

/// 3 x 2: a plaster storey with a door and windows, a timber storey, a chimney, and an oven outside.
fn bakery(kit: BuildingKit) -> Builder {
    let mut b = new(kit, 1);
    b.construction(2);
    let h = b.half();

    b.stages(Stage::Walls, Stage::Operating);
    b.storey(0, Wall::Plaster, |i| if i == 1 { Opening::Door } else { Opening::Window });
    b.storey(1, Wall::Timber, |i| if i == 1 { Opening::Plain } else { Opening::Window });

    b.stages(Stage::Operating, Stage::Operating);
    b.roof(2);

    let oven = Vec3::new(h.x + 0.4, 0.0, -0.25);
    match kit {
        BuildingKit::Retro => {
            b.variant(Some(Variant::Town));
            b.prop(Pack::Town, "chimney", Vec3::new(0.65, 2.35, -0.45), 0.0);
            b.mark(Mark::Smoke { offset: Vec3::new(0.32, 1.05, 0.0), size: 0.09 });
            b.variant(Some(Variant::Retro));
            b.add(
                Pack::Retro,
                "wall",
                Transform::from_translation(Vec3::new(1.0, 2.0, -0.45)).with_scale(Vec3::new(0.3, 1.35, 0.3)),
            );
            b.mark(Mark::Smoke { offset: Vec3::new(0.0, 1.4, 0.0), size: 0.09 });
            b.variant(None);
            for i in [0, 2] {
                b.add(Pack::Retro, "overhang", Transform::from_translation(b.cell(i, 1, 0) + Vec3::new(0.0, 0.72, 0.62)));
            }
            b.add(Pack::Retro, "wall-low", Transform::from_translation(oven).with_scale(Vec3::new(0.6, 0.9, 0.8)));
            b.prop(Pack::Retro, "bricks", oven + Vec3::new(-0.05, 0.45, 0.0), 10.0);
            b.prop(Pack::Retro, "detail-barrel", oven + Vec3::new(0.05, 0.0, 0.6), 0.0);
        }
        BuildingKit::Town => {
            b.prop(Pack::Town, "chimney", Vec3::new(0.65, 2.45, -0.45), 0.0);
            b.mark(Mark::Smoke { offset: Vec3::new(0.32, 1.05, 0.0), size: 0.09 });
            b.add(Pack::Town, "wall-block", Transform::from_translation(oven).with_scale(Vec3::new(0.6, 0.5, 0.8)));
            b.prop(Pack::Town, "chimney-top", oven + Vec3::new(-0.3, 0.5, 0.0), 0.0);
            b.mark(Mark::Smoke { offset: Vec3::new(0.34, 0.66, 0.0), size: 0.06 });
            b.prop(Pack::Avramania, "mdvl_props_barrel_01", oven + Vec3::new(0.05, 0.0, 0.6), 0.0);
        }
    }

    let (crate_pack, crate_name, crate_top) = match kit {
        BuildingKit::Retro => (Pack::Retro, "detail-crate", 0.3),
        BuildingKit::Town => (Pack::Survival, "box", 0.19),
    };
    for (k, x) in [-1.25, -0.85].into_iter().enumerate() {
        let crate_at = Vec3::new(x, 0.0, h.y + 0.3);
        b.prop(crate_pack, crate_name, crate_at, k as f32 * 15.0);
        b.prop(Pack::Avramania, "mdvl_food_loaf_01", crate_at + Vec3::new(-0.04, crate_top, 0.0), 30.0);
        b.prop(Pack::Avramania, "mdvl_food_loaf_01", crate_at + Vec3::new(0.05, crate_top, 0.04), 80.0);
    }
    b.prop(Pack::Avramania, "mdvl_props_sack_01", Vec3::new(1.1, 0.0, h.y + 0.3), 0.0);
    b
}

/// 3 x 2 open shed on posts with a plank back wall, a saw trestle, a log pile, and plank stacks.
fn sawmill(kit: BuildingKit) -> Builder {
    let mut b = new(kit, 2);
    b.construction(1);
    let h = b.half();

    b.stages(Stage::Walls, Stage::Operating);
    let (floor_pack, floor, post) = match kit {
        BuildingKit::Retro => (Pack::Retro, "wood-floor", "structure-pole"),
        BuildingKit::Town => (Pack::Town, "planks", "pillar-wood"),
    };
    for j in 0..2 {
        for i in 0..3 {
            b.add(floor_pack, floor, Transform::from_translation(b.cell(i, j, 0)));
        }
    }
    for i in 0..3 {
        b.side_wall(Wall::Planks, Opening::Plain, i, 0, 0, Side::Back);
    }
    for x in 0..=3 {
        for z in [-h.y, h.y] {
            let at = Vec3::new(x as f32 - h.x, 0.0, z);
            b.add(floor_pack, post, Transform::from_translation(at));
        }
    }

    b.stages(Stage::Operating, Stage::Operating);
    b.roof(1);

    match kit {
        BuildingKit::Retro => {
            b.add(
                Pack::Retro,
                "structure",
                Transform::from_translation(Vec3::new(0.0, 0.1, 0.15)).with_scale(Vec3::new(1.1, 0.3, 0.3)),
            );
            b.log(Vec3::new(0.0, 0.4, 0.15), 90.0).mark(Mark::Shrink);
        }
        BuildingKit::Town => {
            b.prop(Pack::Town, "stall-bench", Vec3::new(0.0, 0.06, 0.15), 90.0);
            b.log(Vec3::new(0.0, 0.29, 0.15), 90.0).mark(Mark::Shrink);
        }
    }
    b.prop(Pack::Survival, "workbench-grind", Vec3::new(1.0, 0.1, -0.3), 0.0);

    b.log_pile(Vec3::new(-h.x - 0.35, 0.0, 0.45), 90.0);
    b.log_pile(Vec3::new(-h.x - 0.35, 0.0, -0.3), 90.0);
    b.plank_stack(Vec3::new(h.x + 0.4, 0.0, 0.45), 0.0, 5);
    b.plank_stack(Vec3::new(h.x + 0.4, 0.0, -0.3), 6.0, 3);
    b
}

/// 2 x 2: a stone storey with a wide gate, a timber storey, and furniture for sale outside.
fn furniture_workshop(kit: BuildingKit) -> Builder {
    let mut b = new(kit, 3);
    b.construction(2);
    let h = b.half();

    b.stages(Stage::Walls, Stage::Operating);
    b.storey(0, Wall::Stone, |i| if i == 0 { Opening::Gate } else { Opening::Window });
    b.storey(1, Wall::Timber, |_| Opening::Window);

    b.stages(Stage::Operating, Stage::Operating);
    b.roof(2);

    b.prop(Pack::Survival, "workbench", Vec3::new(-0.45, 0.0, h.y + 0.45), 0.0);
    b.prop(Pack::Survival, "tool-hammer", Vec3::new(-0.3, 0.18, h.y + 0.45), 0.0);
    b.prop(Pack::Furniture, "table", Vec3::new(0.35, 0.0, h.y + 0.75), 0.0);
    b.prop(Pack::Furniture, "chair", Vec3::new(0.2, 0.0, h.y + 0.25), 180.0);
    b.prop(Pack::Furniture, "chair", Vec3::new(0.65, 0.0, h.y + 0.25), 160.0);
    b.prop(Pack::Furniture, "bench", Vec3::new(h.x + 0.35, 0.0, 0.6), -90.0);
    b.plank_stack(Vec3::new(-h.x - 0.35, 0.0, 0.3), 0.0, 3);
    match kit {
        BuildingKit::Retro => b.prop(Pack::Retro, "barrels", Vec3::new(-h.x - 0.3, 0.0, -0.5), 90.0),
        BuildingKit::Town => {
            b.prop(Pack::Avramania, "mdvl_props_barrel_01", Vec3::new(-h.x - 0.25, 0.0, -0.4), 0.0);
            b.prop(Pack::Avramania, "mdvl_props_barrel_01", Vec3::new(-h.x - 0.3, 0.0, -0.7), 40.0)
        }
    };
    b
}
