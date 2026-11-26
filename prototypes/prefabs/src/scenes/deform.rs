use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::{in_scene, spawn_building, Ctx, Mode, SceneKind, ROAD, YARD};
use crate::bake::PieceCache;
use crate::buildings;
use crate::effects::{Shrinking, SmokeSource};
use crate::kit::Pack;
use crate::prefab::{Builder, BuildingKit, Mark, Model, Spin, Stage, Wall};
use crate::roadnet::{Kind, Network};
use crate::{show, SceneStatus};

/// The road is an arc around this center, with this radius.
const CENTER: Vec2 = Vec2::new(0.0, 14.0);
const RADIUS: f32 = 12.0;

#[derive(Resource, Clone, Copy, PartialEq, Eq)]
pub struct Deformed(pub bool);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Version {
    Deformed,
    Rectangular,
}

/// Fantasy Town pieces of one building that wait for their glTF files to load.
struct Job {
    parent: Entity,
    pieces: Vec<(&'static str, Transform)>,
    quad: [Vec2; 4],
    size: Vec2,
}

#[derive(Resource, Default)]
struct Jobs {
    jobs: Vec<Job>,
    material: Handle<StandardMaterial>,
}

pub fn plugin(app: &mut App) {
    app.insert_resource(Deformed(true))
        .init_resource::<Jobs>()
        .add_systems(Update, (keys, build, show_version, status).run_if(in_scene(SceneKind::Deform)));
}

fn dir(angle: f32) -> Vec2 {
    Vec2::new(angle.sin(), -angle.cos())
}

/// Corners of a footprint outside the arc at `angle`: back-left, back-right, front-right, front-left
/// (the order of the footprint rectangle's corners in building space). `skew` moves the back corners
/// sideways; the back edge is longer than the front edge because it is farther from the arc center.
fn footprint(angle: f32, width: f32, depth: f32, skew: f32) -> [Vec2; 4] {
    let front = RADIUS + 0.95;
    let back = front + depth;
    let a = width * 0.5 / front;
    let tangent = Vec2::new(angle.cos(), angle.sin());
    [
        CENTER + dir(angle - a) * back + tangent * skew,
        CENTER + dir(angle + a) * back + tangent * skew,
        CENTER + dir(angle + a) * front,
        CENTER + dir(angle - a) * front,
    ]
}

fn bilinear(quad: &[Vec2; 4], size: Vec2, local: Vec3) -> Vec3 {
    let u = local.x / size.x + 0.5;
    let v = local.z / size.y + 0.5;
    let back = quad[0].lerp(quad[1], u);
    let front = quad[3].lerp(quad[2], u);
    let p = back.lerp(front, v);
    Vec3::new(p.x, local.y, p.y)
}

/// Yaw that turns building +X along the front edge.
fn front_yaw(quad: &[Vec2; 4]) -> f32 {
    let x = (quad[2] - quad[3]).normalize();
    (-x.y).atan2(x.x)
}

pub fn spawn(ctx: &mut Ctx, root: Entity) {
    ctx.commands.insert_resource(Deformed(!ctx.args.rectangular));
    ctx.town_grass(root);
    let mut net = Network::default();
    let angles: Vec<f32> = (0..=12).map(|k| -1.0 + k as f32 / 6.0).collect();
    let points: Vec<Vec2> = angles.iter().map(|&a| CENTER + dir(a) * RADIUS).collect();
    let a = net.node(points[0]);
    let b = net.node(*points.last().unwrap());
    net.edge(a, b, points[1..points.len() - 1].to_vec(), Kind::Road);
    let road = ctx.flat(ROAD);
    let mesh = ctx.meshes.add(net.ribbon(&net.edges[0], 0.0, false, 0.0));
    ctx.commands.spawn((Mesh3d(mesh), MeshMaterial3d(road), NotShadowCaster, ChildOf(root)));
    let yard = ctx.flat(YARD);
    let mesh = ctx.meshes.add(Annulus::new(RADIUS + 0.55, RADIUS + 4.5).mesh().resolution(96).build().rotated_by(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)));
    ctx.commands.spawn((Mesh3d(mesh), MeshMaterial3d(yard), Transform::from_xyz(CENTER.x, 0.002, CENTER.y), NotShadowCaster, ChildOf(root)));

    let colormap: Handle<Image> = ctx.assets.load("town/Textures/colormap.png");
    let material = ctx.materials.add(StandardMaterial {
        base_color_texture: Some(colormap),
        perceptual_roughness: 0.9,
        reflectance: 0.2,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let deformed = ctx.commands.spawn((Transform::default(), Version::Deformed, Visibility::default(), ChildOf(root))).id();
    let rectangular = ctx.commands.spawn((Transform::default(), Version::Rectangular, Visibility::default(), ChildOf(root))).id();

    let [mill, bakery, sawmill, workshop] = buildings::all(BuildingKit::Town);
    let placed: [(Builder, f32, f32); 5] = [
        (mill, -0.66, 0.4),
        (bakery, -0.29, -0.5),
        (sawmill, 0.12, 0.6),
        (workshop, 0.48, -0.3),
        (buildings::house(Wall::Timber, false), 0.78, 0.5),
    ];
    let mut jobs = Vec::new();
    for (builder, angle, skew) in placed {
        let size = Vec2::new(builder.width as f32, builder.depth as f32);
        let quad = footprint(angle, size.x, size.y, skew);
        let center = quad.iter().copied().sum::<Vec2>() / 4.0;
        let rect = Transform::from_xyz(center.x, 0.0, center.y).with_rotation(Quat::from_rotation_y(front_yaw(&quad)));
        let mut pieces = Vec::new();
        let yaw = Quat::from_rotation_y(front_yaw(&quad));
        let building = ctx.commands.spawn((Transform::default(), Visibility::default(), ChildOf(deformed))).id();
        for part in builder.parts.iter().filter(|p| (p.from..=p.until).contains(&Stage::Operating) && p.variant.is_none()) {
            let at = bilinear(&quad, size, part.transform.translation);
            match (part.model, part.spin) {
                (Model::Gltf(Pack::Town, name), None) => pieces.push((name, part.transform)),
                (Model::Gltf(pack, name), spin) => {
                    let transform = Transform::from_translation(at).with_rotation(yaw * part.transform.rotation).with_scale(part.transform.scale);
                    let mut entity = ctx.commands.spawn((pack.scene(&ctx.assets, name), transform, ChildOf(building)));
                    if let Some(spin) = spin {
                        entity.insert(Spin { pivot: at, axis: Dir3::new(yaw * *spin.axis).unwrap(), speed: spin.speed });
                    }
                }
                (Model::Wood(piece), _) => {
                    let transform = Transform::from_translation(at).with_rotation(yaw * part.transform.rotation).with_scale(part.transform.scale);
                    let mut entity = ctx.commands.spawn((ctx.wood.bundle(piece, BuildingKit::Town), transform, ChildOf(building)));
                    if matches!(part.mark, Some(Mark::Shrink)) {
                        entity.insert(Shrinking { period: 4.0, shortest: 0.3 });
                    }
                }
            }
            if let Some(Mark::Smoke { offset, size: puff }) = part.mark {
                let source = bilinear(&quad, size, part.transform.translation + offset);
                ctx.commands.spawn((Transform::from_translation(source), Visibility::default(), SmokeSource::new(0.45, puff), ChildOf(building)));
            }
        }
        jobs.push(Job { parent: building, pieces, quad, size });
        spawn_building(ctx, rectangular, builder, rect, Mode::Operating);
    }
    ctx.commands.insert_resource(Jobs { jobs, material });
    ctx.commands.insert_resource(SceneStatus(String::new()));
}

fn keys(keys: Res<ButtonInput<KeyCode>>, mut deformed: ResMut<Deformed>) {
    if keys.just_pressed(KeyCode::KeyR) {
        deformed.0 = !deformed.0;
    }
}

fn show_version(deformed: Res<Deformed>, mut versions: Query<(&Version, &mut Visibility)>) {
    for (version, mut visibility) in &mut versions {
        let wanted = show((*version == Version::Deformed) == deformed.0);
        if *visibility != wanted {
            *visibility = wanted;
        }
    }
}

fn status(deformed: Res<Deformed>, mut status: ResMut<SceneStatus>) {
    if deformed.is_changed() || status.0.is_empty() {
        status.0 = if deformed.0 {
            "Footprints: deformed. Each Fantasy Town piece is mapped from the rectangle onto a four-sided footprint (back edge longer, sideways skew). Props move but do not deform.".into()
        } else {
            "Footprints: rectangular, at the center of each deformed footprint, turned to face the road.".into()
        };
    }
}

/// Builds the deformed meshes once all pieces of the pending buildings have loaded.
fn build(mut commands: Commands, mut jobs: ResMut<Jobs>, assets: Res<AssetServer>, mut cache: ResMut<PieceCache>, mut meshes: ResMut<Assets<Mesh>>) {
    for job in &jobs.jobs {
        for (name, _) in &job.pieces {
            cache.request(&assets, name);
        }
    }
    if !jobs.jobs.iter().all(|job| job.pieces.iter().all(|(name, _)| cache.has(name))) {
        return;
    }
    let material = jobs.material.clone();
    for job in std::mem::take(&mut jobs.jobs) {
        let mesh = cache.bake(&job.pieces, |p| bilinear(&job.quad, job.size, p));
        commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(material.clone()), Transform::default(), ChildOf(job.parent)));
    }
}
