use bevy::prelude::*;

use super::{spawn_building, Ctx, Mode, YARD};
use crate::buildings;
use crate::cart::{self, Load};
use crate::effects::{Motion, Working};
use crate::meeple::{self, Carry, Gait, Look, MeepleSpec, Shape};
use crate::people::{Cart, Route, Routes, Walker};
use crate::prefab::BuildingKit;
use crate::SceneStatus;

const BAKERY: Vec3 = Vec3::new(-2.6, 0.0, -2.6);
const SAWMILL: Vec3 = Vec3::new(2.6, 0.0, -2.6);
const ALL_CARRIES: [Carry; 3] = [Carry::Bread, Carry::Chair, Carry::Bundle];

pub fn plugin(_app: &mut App) {}

pub fn spawn(ctx: &mut Ctx, root: Entity) {
    ctx.town_grass(root);
    ctx.plane(root, Vec2::new(12.0, 7.5), Vec3::new(0.0, 0.002, -0.2), YARD);
    let [_, bakery, sawmill, _] = buildings::all(BuildingKit::Town);
    spawn_building(ctx, root, bakery, Transform::from_translation(BAKERY), Mode::Operating);
    spawn_building(ctx, root, sawmill, Transform::from_translation(SAWMILL), Mode::Operating);

    let baker = meeple(ctx, root, Look::Baker, Carry::Nothing, Transform::from_translation(BAKERY + Vec3::new(1.9, 0.0, 0.3)));
    ctx.commands.entity(baker).insert(Working { motion: Motion::Knead, base: BAKERY + Vec3::new(1.9, 0.0, 0.3), forward: Vec3::NEG_Z });
    let sawyer = meeple(ctx, root, Look::Sawyer, Carry::Nothing, Transform::from_translation(SAWMILL + Vec3::new(0.0, 0.0, 0.62)));
    ctx.commands.entity(sawyer).insert(Working { motion: Motion::Saw, base: SAWMILL + Vec3::new(0.0, 0.0, 0.62), forward: Vec3::NEG_Z });

    for (k, look) in Look::ALL.into_iter().enumerate() {
        let at = Vec3::new(k as f32 - 3.0, 0.0, 1.8);
        meeple(ctx, root, look, Carry::Nothing, Transform::from_translation(at));
    }

    let cargo = [(Look::Miller, Carry::Bread), (Look::Carpenter, Carry::Chair), (Look::Traveller, Carry::Bundle)];
    for (k, (look, carry)) in cargo.into_iter().enumerate() {
        let walker = meeple(ctx, root, look, carry, Transform::from_xyz(k as f32 * 1.3 - 3.2, 0.0, 0.5));
        ctx.commands.entity(walker).insert(Gait { walking: true, phase: k as f32 });
    }
    let puller = meeple(ctx, root, Look::Merchant, Carry::Nothing, Transform::from_xyz(1.9, 0.0, 0.75));
    ctx.commands.entity(puller).insert(Gait { walking: true, phase: 0.5 });
    let parked = cart::spawn(&mut ctx.commands, &ctx.assets, &ctx.meeple, &ctx.wood, root, Load::Grain, None, None).root;
    ctx.commands.entity(parked).insert(Transform::from_xyz(1.9, 0.0, 0.2));
    let puller = meeple(ctx, root, Look::Sawyer, Carry::Nothing, Transform::from_xyz(3.3, 0.0, 0.75));
    ctx.commands.entity(puller).insert(Gait { walking: true, phase: 1.5 });
    let parked = cart::spawn(&mut ctx.commands, &ctx.assets, &ctx.meeple, &ctx.wood, root, Load::Logs, None, None).root;
    ctx.commands.entity(parked).insert(Transform::from_xyz(3.3, 0.0, 0.2));

    let lap = Route::new(&[
        Vec2::new(-5.2, 3.0),
        Vec2::new(5.2, 3.0),
        Vec2::new(5.4, -0.4),
        Vec2::new(0.0, -0.7),
        Vec2::new(-5.4, -0.4),
    ]);
    ctx.commands.insert_resource(Routes(vec![lap]));
    let walkers = [(Look::Baker, Carry::Bread, 0.0, None), (Look::Traveller, Carry::Bundle, 6.0, None), (Look::Miller, Carry::Nothing, 12.0, Some(Load::Flour)), (Look::Carpenter, Carry::Chair, 18.0, None)];
    for (look, carry, distance, load) in walkers {
        let walker = meeple(ctx, root, look, carry, Transform::default());
        ctx.commands.entity(walker).insert(Walker { route: 0, distance, speed: 0.6 });
        if let Some(load) = load {
            let cart = cart::spawn(&mut ctx.commands, &ctx.assets, &ctx.meeple, &ctx.wood, root, load, None, None).root;
            ctx.commands.entity(cart).insert(Cart { puller: walker, behind: 0.55 });
        }
    }

    let looks: Vec<&str> = Look::ALL.iter().map(|l| l.name()).collect();
    ctx.commands.insert_resource(SceneStatus(format!(
        "Front row: {}.   Second row: bread, chair, traveller's bundle, two cart pullers.   Behind: baker at the oven, sawyer at the trestle.",
        looks.join(", ")
    )));
}

fn meeple(ctx: &mut Ctx, root: Entity, look: Look, carrying: Carry, transform: Transform) -> Entity {
    meeple::spawn(
        &mut ctx.commands,
        &ctx.assets,
        &ctx.meeple,
        root,
        MeepleSpec { look, carries: &ALL_CARRIES, carrying, shapes: &Shape::ALL, transform },
    )
}
