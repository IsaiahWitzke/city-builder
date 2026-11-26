use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;

use super::roads::spawn_town;
use super::{in_scene, CurrentScene, Ctx, SceneKind};
use crate::cart::{self, Load};
use crate::meeple::{self, Carry, CurrentShape, Look, MeepleSpec, Zoom, FAR_DISTANCE, MEDIUM_DISTANCE};
use crate::people::{Cart, Route, Routes, Walker};
use crate::rng::Lcg;
use crate::roadnet;
use crate::SceneStatus;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (respawn_on_shape, status).run_if(in_scene(SceneKind::Crowd)));
}

pub fn spawn(ctx: &mut Ctx, root: Entity) {
    let net = roadnet::town();
    spawn_town(ctx, root, &net);
    let mut rng = Lcg(7);
    let count = ctx.args.crowd;
    let carts = count / 10;
    let mut routes = Vec::new();
    for k in 0..count + carts {
        let cart = k >= count;
        let mut stops = Vec::new();
        while stops.len() < 3 {
            let node = rng.below(net.nodes.len());
            if stops.last() != Some(&node) && stops.first() != Some(&node) {
                stops.push(node);
            }
        }
        let lane = 0.12 + rng.next() * 0.2;
        routes.push(Route::from_polyline(net.loop_through(&stops, cart, lane)));
    }
    let lengths: Vec<f32> = routes.iter().map(Route::length).collect();
    ctx.commands.insert_resource(Routes(routes));

    let current = ctx.shape.0;
    let looks = [Look::Miller, Look::Baker, Look::Sawyer, Look::Carpenter, Look::Plain, Look::Plain, Look::Traveller];
    let carries = [Carry::Bread, Carry::Chair, Carry::Bundle];
    let loads = [Load::Grain, Load::Flour, Load::Logs, Load::Planks];
    for (k, length) in lengths.iter().enumerate() {
        let is_cart = k >= count;
        let look = if is_cart { Look::Merchant } else { looks[rng.below(looks.len())] };
        let carrying = if is_cart {
            Carry::Nothing
        } else {
            match rng.below(6) {
                0 => Carry::Bread,
                1 => Carry::Chair,
                2 if look == Look::Traveller => Carry::Bundle,
                _ => Carry::Nothing,
            }
        };
        let entity = meeple::spawn(
            &mut ctx.commands,
            &ctx.assets,
            &ctx.meeple,
            root,
            MeepleSpec { look, carries: &carries, carrying, shapes: &[current], transform: Transform::default() },
        );
        let distance = rng.next() * length;
        ctx.commands.entity(entity).insert(Walker { route: k, distance, speed: 0.6 + rng.next() * 0.4 });
        if is_cart {
            let parts = cart::spawn(&mut ctx.commands, &ctx.assets, &ctx.meeple, &ctx.wood, root, loads[rng.below(loads.len())], None, None);
            ctx.commands.entity(parts.root).insert(Cart { puller: entity, behind: 0.55 });
        }
    }
    ctx.commands.insert_resource(SceneStatus(String::new()));
}

fn respawn_on_shape(shape: Res<CurrentShape>, mut scene: ResMut<CurrentScene>) {
    if shape.is_changed() && !shape.is_added() {
        scene.set_changed();
    }
}

fn status(
    diagnostics: Res<DiagnosticsStore>,
    zoom: Res<Zoom>,
    args: Res<crate::Args>,
    time: Res<Time>,
    mut status: ResMut<SceneStatus>,
    mut next: Local<f32>,
) {
    if time.elapsed_secs() < *next && !zoom.is_changed() {
        return;
    }
    *next = time.elapsed_secs() + 0.5;
    let fps = diagnostics.get(&FrameTimeDiagnosticsPlugin::FPS).and_then(|d| d.smoothed()).unwrap_or(0.0);
    status.0 = format!(
        "{} meeples, {} carts   FPS: {fps:.0}   Zoom level: {} (medium from {MEDIUM_DISTANCE:.0}, far from {FAR_DISTANCE:.0} units; --crowd N)",
        args.crowd,
        args.crowd / 10,
        zoom.name()
    );
}
