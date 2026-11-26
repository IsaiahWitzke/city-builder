use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::{spawn_building, Ctx, Mode, ROAD};
use crate::buildings;
use crate::cart::{self, Load};
use crate::meeple::{self, Carry, Look, MeepleSpec, Shape};
use crate::people::{Cart, Route, Routes, Walker};
use crate::prefab::{BuildingKit, Wall};
use crate::roadnet::{self, Kind, Network, EAST, JUNCTION_EAST, JUNCTION_WEST, NORTH, SOUTH, TRACK_END, WEST};
use crate::SceneStatus;

const ROAD_EDGE: &str = "#9b9bb3";
const TRACK: &str = "#d9b98c";
const DESIRE: &str = "#b5c97e";

pub fn spawn(ctx: &mut Ctx, root: Entity) {
    let net = roadnet::town();
    spawn_town(ctx, root, &net);

    let loops: [(&[usize], bool); 6] = [
        (&[WEST, EAST], true),
        (&[JUNCTION_WEST, NORTH], true),
        (&[JUNCTION_EAST, TRACK_END], true),
        (&[NORTH, TRACK_END, JUNCTION_EAST, JUNCTION_WEST], false),
        (&[SOUTH, JUNCTION_WEST, JUNCTION_EAST], false),
        (&[WEST, SOUTH, JUNCTION_EAST, NORTH], false),
    ];
    let routes: Vec<Route> = loops.iter().map(|(stops, roads_only)| Route::from_polyline(net.loop_through(stops, *roads_only, 0.2))).collect();
    let lengths: Vec<f32> = routes.iter().map(Route::length).collect();
    ctx.commands.insert_resource(Routes(routes));

    let carts = [(0, Look::Merchant, Load::Grain), (0, Look::Merchant, Load::Logs), (1, Look::Sawyer, Load::Planks), (2, Look::Sawyer, Load::Logs)];
    for (k, (route, look, load)) in carts.into_iter().enumerate() {
        let walker = walker(ctx, root, look, Carry::Nothing, route, lengths[route] * k as f32 * 0.37);
        let parts = cart::spawn(&mut ctx.commands, &ctx.assets, &ctx.meeple, &ctx.wood, root, load, None, None);
        ctx.commands.entity(parts.root).insert(Cart { puller: walker, behind: 0.55 });
    }
    let people = [
        (3, Look::Baker, Carry::Bread),
        (3, Look::Plain, Carry::Nothing),
        (4, Look::Miller, Carry::Nothing),
        (4, Look::Carpenter, Carry::Chair),
        (5, Look::Traveller, Carry::Bundle),
        (5, Look::Sawyer, Carry::Bread),
        (3, Look::Carpenter, Carry::Nothing),
        (4, Look::Plain, Carry::Bread),
    ];
    for (k, (route, look, carry)) in people.into_iter().enumerate() {
        walker(ctx, root, look, carry, route, lengths[route] * (k as f32 * 0.29).fract());
    }
    ctx.commands.insert_resource(SceneStatus(
        "Grey: roads (darker edge). Beige: track. Light green: desire paths across the grass. Carts use roads and tracks only; people also take desire paths.".into(),
    ));
}

fn walker(ctx: &mut Ctx, root: Entity, look: Look, carrying: Carry, route: usize, distance: f32) -> Entity {
    let entity = meeple::spawn(
        &mut ctx.commands,
        &ctx.assets,
        &ctx.meeple,
        root,
        MeepleSpec { look, carries: &[Carry::Bread, Carry::Chair, Carry::Bundle], carrying, shapes: &Shape::ALL, transform: Transform::default() },
    );
    ctx.commands.entity(entity).insert(Walker { route, distance, speed: 0.8 });
    entity
}

fn blend(ctx: &mut Ctx, hex: &str) -> Handle<StandardMaterial> {
    ctx.materials.add(StandardMaterial {
        base_color: Srgba::hex(hex).unwrap().into(),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 1.0,
        reflectance: 0.1,
        ..default()
    })
}

/// Grass, the road graph in flat colors, and the four businesses and four houses along the roads.
pub fn spawn_town(ctx: &mut Ctx, root: Entity, net: &Network) {
    ctx.town_grass(root);
    let road = ctx.flat(ROAD);
    let edge = ctx.flat(ROAD_EDGE);
    let track = blend(ctx, TRACK);
    let desire = blend(ctx, DESIRE);
    let mut meshes = Vec::new();
    for e in &net.edges {
        match e.kind {
            Kind::Road => {
                meshes.push((net.ribbon(e, 0.07, false, -0.004), edge.clone()));
                meshes.push((net.ribbon(e, 0.0, false, 0.0), road.clone()));
            }
            Kind::Track => meshes.push((net.ribbon(e, 0.0, true, 0.0), track.clone())),
            Kind::Desire => meshes.push((net.ribbon(e, 0.0, true, 0.0), desire.clone())),
        }
    }
    for mesh in net.junctions(Kind::Road, 0.07, -0.004) {
        meshes.push((mesh, edge.clone()));
    }
    for mesh in net.junctions(Kind::Road, 0.0, 0.0) {
        meshes.push((mesh, road.clone()));
    }
    for (mesh, material) in meshes {
        let mesh = ctx.meshes.add(mesh);
        ctx.commands.spawn((Mesh3d(mesh), MeshMaterial3d(material), NotShadowCaster, ChildOf(root)));
    }

    let [mill, bakery, sawmill, workshop] = buildings::all(BuildingKit::Town);
    let placed = [
        (mill, Vec3::new(-12.0, 0.0, -0.5), 0.0),
        (bakery, Vec3::new(-0.5, 0.0, -0.9), 0.0),
        (sawmill, Vec3::new(11.0, 0.0, 4.0), 180.0),
        (workshop, Vec3::new(-10.0, 0.0, 5.0), 180.0),
        (buildings::house(Wall::Timber, false), Vec3::new(-4.3, 0.0, -3.5), -90.0),
        (buildings::house(Wall::Stone, true), Vec3::new(-6.4, 0.0, -7.2), -90.0),
        (buildings::house(Wall::Stone, false), Vec3::new(3.9, 0.0, 5.6), 90.0),
        (buildings::house(Wall::Timber, true), Vec3::new(5.0, 0.0, 8.6), 90.0),
    ];
    for (builder, at, yaw) in placed {
        spawn_building(ctx, root, builder, Transform::from_translation(at).with_rotation(Quat::from_rotation_y(f32::to_radians(yaw))), Mode::Operating);
    }
}
