use bevy::light::NotShadowCaster;
use bevy::math::Affine2;
use bevy::prelude::*;

use super::{spawn_building, Ctx, Mode, GRASS, GROUND, YARD};
use crate::buildings;
use crate::kit::Pack;
use crate::people::{Job, Load, Route, Routes, Spawner};
use crate::prefab::BuildingKit;
use crate::{show, textures, KitTag};

pub const ROAD_Z: f32 = 1.0;
pub const ROAD_WIDTH: f32 = 1.1;
pub const BUILDING_Z: f32 = -2.0;
/// Building centers along X, in the order of `buildings::all`.
pub const BUILDING_X: [f32; 4] = [-8.0, -3.5, 1.5, 6.5];

pub fn spawn(ctx: &mut Ctx, root: Entity) {
    spawn_ground(ctx, root);
    let view_kit = ctx.view.kit;
    for kit in BuildingKit::ALL {
        for (builder, x) in buildings::all(kit).into_iter().zip(BUILDING_X) {
            spawn_building(ctx, root, builder, Transform::from_xyz(x, 0.0, BUILDING_Z), Mode::KitAndStage(kit));
        }
    }
    ctx.commands.insert_resource(Routes(routes()));
    let wood = ctx.wood.clone();
    let (style, variant) = (ctx.view.style, ctx.view.variant);
    let mut spawner = Spawner {
        commands: &mut ctx.commands,
        assets: &ctx.assets,
        meshes: &mut ctx.meshes,
        materials: &mut ctx.materials,
        wood: &wood,
        style,
        variant,
        kit: view_kit,
        parent: root,
    };
    spawn_people(&mut spawner);
}

fn ground_material(ctx: &mut Ctx, path: &str, repeats: Vec2) -> Handle<StandardMaterial> {
    let image = ctx.images.add(textures::tiling_image(path));
    ctx.materials.add(StandardMaterial {
        base_color_texture: Some(image),
        uv_transform: Affine2::from_scale(repeats),
        perceptual_roughness: 1.0,
        reflectance: 0.1,
        ..default()
    })
}

/// Grass everywhere, a road along X in front of the buildings, and a yard in front of each building.
/// Retro Fantasy: pixel-art textures. Fantasy Town: flat colors and the kit's road tiles.
fn spawn_ground(ctx: &mut Ctx, root: Entity) {
    let ground_mesh = ctx.meshes.add(Plane3d::default().mesh().size(GROUND, GROUND));
    let road_mesh = ctx.meshes.add(Plane3d::default().mesh().size(GROUND, ROAD_WIDTH));
    let view_kit = ctx.view.kit;
    for kit in BuildingKit::ALL {
        let tag = || (KitTag(kit), show(kit == view_kit), NotShadowCaster, ChildOf(root));
        let grass = match kit {
            BuildingKit::Retro => ground_material(ctx, "textures/retro/ground_grass.png", Vec2::splat(GROUND)),
            BuildingKit::Town => ctx.flat(GRASS),
        };
        ctx.commands.spawn((Mesh3d(ground_mesh.clone()), MeshMaterial3d(grass), tag()));

        match kit {
            BuildingKit::Retro => {
                let road = ground_material(ctx, "textures/retro/stone_pattern.png", Vec2::new(GROUND, ROAD_WIDTH));
                ctx.commands.spawn((Mesh3d(road_mesh.clone()), MeshMaterial3d(road), Transform::from_xyz(0.0, 0.004, ROAD_Z), tag()));
            }
            BuildingKit::Town => town_road(ctx, root, ROAD_Z, Some(kit), view_kit),
        }

        for ((width, depth), x) in buildings::SIZES.into_iter().zip(BUILDING_X) {
            let size = Vec2::new(width as f32 + 2.4, ROAD_Z - BUILDING_Z + depth as f32 * 0.5);
            let yard = match kit {
                BuildingKit::Retro => ground_material(ctx, "textures/retro/ground_dirt.png", size),
                BuildingKit::Town => ctx.flat(YARD),
            };
            let center_z = BUILDING_Z - depth as f32 * 0.5 + size.y * 0.5;
            let mesh = ctx.meshes.add(Plane3d::default().mesh().size(size.x, size.y));
            ctx.commands.spawn((Mesh3d(mesh), MeshMaterial3d(yard), Transform::from_xyz(x, 0.002, center_z), tag()));
        }
    }
}

/// A straight road of Fantasy Town road tiles along X at `z`. With `kit`, the tiles belong to that kit's ground.
pub fn town_road(ctx: &mut Ctx, root: Entity, z: f32, kit: Option<BuildingKit>, view_kit: BuildingKit) {
    for k in 0..GROUND as i32 {
        let at = Vec3::new(k as f32 + 0.5 - GROUND * 0.5, 0.0, z);
        let mut tile = ctx.commands.spawn((
            Pack::Town.scene(&ctx.assets, "road"),
            Transform::from_translation(at).with_scale(Vec3::new(1.0, 1.0, ROAD_WIDTH)),
            ChildOf(root),
        ));
        if let Some(kit) = kit {
            tile.insert((KitTag(kit), show(kit == view_kit)));
        }
    }
}

/// Closed loops through the yards. Carts from the external merchant start at the west end of the road.
fn routes() -> Vec<Route> {
    let (west, out, back) = (-19.5, ROAD_Z - 0.25, ROAD_Z + 0.25);
    let yard = BUILDING_Z + 1.55;
    let loop_to = |from: f32, to: f32| {
        Route::new(&[
            Vec2::new(from, out),
            Vec2::new(to - 1.0, out),
            Vec2::new(to - 0.35, yard),
            Vec2::new(to + 0.35, yard),
            Vec2::new(to + 1.0, back),
            Vec2::new(from, back),
        ])
    };
    let [mill, bakery, sawmill, workshop] = BUILDING_X;
    vec![
        loop_to(west, mill),
        Route::new(&[
            Vec2::new(mill + 0.3, yard),
            Vec2::new(mill + 1.4, out),
            Vec2::new(bakery - 1.0, out),
            Vec2::new(bakery - 0.3, yard),
            Vec2::new(bakery + 0.3, yard + 0.1),
            Vec2::new(bakery - 0.6, back),
            Vec2::new(mill + 1.0, back),
        ]),
        loop_to(west, sawmill),
        Route::new(&[
            Vec2::new(sawmill + 0.4, yard),
            Vec2::new(sawmill + 1.6, out),
            Vec2::new(workshop - 1.0, out),
            Vec2::new(workshop - 0.3, yard),
            Vec2::new(workshop + 0.3, yard + 0.1),
            Vec2::new(workshop - 0.6, back),
            Vec2::new(sawmill + 1.2, back),
        ]),
        Route::new(&[
            Vec2::new(bakery, yard + 0.2),
            Vec2::new(bakery + 1.5, back + 0.2),
            Vec2::new(workshop + 2.5, back + 0.2),
            Vec2::new(workshop + 2.5, out - 0.2),
            Vec2::new(bakery + 1.0, out - 0.1),
        ]),
    ]
}

fn spawn_people(spawner: &mut Spawner) {
    let carts = [(Job::Carter, 0, Load::Grain, 3.0), (Job::Miller, 1, Load::Flour, 0.0), (Job::Sawyer, 2, Load::Logs, 20.0), (Job::Carpenter, 3, Load::Planks, 2.0)];
    for (job, route, load, distance) in carts {
        let puller = spawner.walker(job, route, distance, 0.55);
        spawner.cart(puller, load);
    }
    spawner.walker(Job::Baker, 4, 0.0, 0.45);
    spawner.walker(Job::Carter, 4, 9.0, 0.5);
    spawner.walker(Job::Miller, 0, 12.0, 0.6);
}
