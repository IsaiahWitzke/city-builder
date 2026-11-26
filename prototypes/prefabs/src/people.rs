use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;

use crate::kit::Pack;
use crate::prefab::{BuildingKit, Variant};
use crate::wood::{self, Piece, Wood};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Kenney,
    Toy,
}

#[derive(Component)]
pub struct StyleTag(pub Style);

/// On cart models: shown when `cart_variant` picks this variant.
#[derive(Component)]
pub struct VariantTag(pub Variant);

/// Fantasy Town buildings always use the Fantasy Town cart; Retro Fantasy buildings use the `T` choice.
pub fn cart_variant(kit: BuildingKit, variant: Variant) -> Variant {
    match kit {
        BuildingKit::Town => Variant::Town,
        BuildingKit::Retro => variant,
    }
}

/// A closed loop sampled from a Catmull-Rom spline through control points on the ground.
pub struct Route {
    points: Vec<Vec3>,
    lengths: Vec<f32>,
    total: f32,
}

impl Route {
    pub fn new(control: &[Vec2]) -> Self {
        let n = control.len();
        let mut points = Vec::new();
        for i in 0..n {
            let [p0, p1, p2, p3] = [control[(i + n - 1) % n], control[i], control[(i + 1) % n], control[(i + 2) % n]];
            for s in 0..16 {
                let t = s as f32 / 16.0;
                let (t2, t3) = (t * t, t * t * t);
                let p = 0.5
                    * (2.0 * p1
                        + (p2 - p0) * t
                        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                        + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t3);
                points.push(Vec3::new(p.x, 0.0, p.y));
            }
        }
        points.push(points[0]);
        let mut lengths = vec![0.0];
        for w in points.windows(2) {
            lengths.push(lengths.last().unwrap() + w[0].distance(w[1]));
        }
        let total = *lengths.last().unwrap();
        Route { points, lengths, total }
    }

    /// A closed loop through dense points (no spline).
    pub fn from_polyline(mut points: Vec<Vec3>) -> Self {
        points.push(points[0]);
        let mut lengths = vec![0.0];
        for w in points.windows(2) {
            lengths.push(lengths.last().unwrap() + w[0].distance(w[1]));
        }
        let total = *lengths.last().unwrap();
        Route { points, lengths, total }
    }

    pub fn length(&self) -> f32 {
        self.total
    }

    /// Position and direction of travel at `distance` along the loop.
    pub fn sample(&self, distance: f32) -> (Vec3, Vec3) {
        let d = distance.rem_euclid(self.total);
        let i = self.lengths.partition_point(|&l| l <= d).clamp(1, self.points.len() - 1);
        let (a, b) = (self.points[i - 1], self.points[i]);
        let t = (d - self.lengths[i - 1]) / (self.lengths[i] - self.lengths[i - 1]).max(1e-5);
        (a.lerp(b, t), (b - a).normalize_or(Vec3::Z))
    }
}

#[derive(Resource)]
pub struct Routes(pub Vec<Route>);

#[derive(Component)]
pub struct Walker {
    pub route: usize,
    pub distance: f32,
    pub speed: f32,
}

/// Follows its puller `behind` units back along the same route.
#[derive(Component)]
pub struct Cart {
    pub puller: Entity,
    pub behind: f32,
}

#[derive(Component)]
pub struct Bob {
    phase: f32,
}

#[derive(Clone, Copy)]
pub enum Job {
    Miller,
    Baker,
    Sawyer,
    Carpenter,
    Carter,
}

impl Job {
    fn kenney_model(self) -> &'static str {
        match self {
            Job::Miller => "character-male-a",
            Job::Baker => "character-female-b",
            Job::Sawyer => "character-worker",
            Job::Carpenter => "character-male-c",
            Job::Carter => "character-female-d",
        }
    }
}

#[derive(Clone, Copy)]
pub enum Load {
    Grain,
    Flour,
    Logs,
    Planks,
}

const WALK_ANIMATION: usize = 2;

#[derive(Resource)]
pub struct WalkAnimations(HashMap<&'static str, (Handle<AnimationGraph>, AnimationNodeIndex)>);

pub fn load_walk_animations(assets: &AssetServer, graphs: &mut Assets<AnimationGraph>) -> WalkAnimations {
    let jobs = [Job::Miller, Job::Baker, Job::Sawyer, Job::Carpenter, Job::Carter];
    let map = jobs
        .into_iter()
        .map(|job| {
            let model = job.kenney_model();
            let clip = assets.load(GltfAssetLabel::Animation(WALK_ANIMATION).from_asset(Pack::Characters.path(model)));
            let (graph, node) = AnimationGraph::from_clip(clip);
            (model, (graphs.add(graph), node))
        })
        .collect();
    WalkAnimations(map)
}

#[derive(Component)]
struct KenneyModel(&'static str);

fn start_walk(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    models: Query<&KenneyModel>,
    children: Query<&Children>,
    mut players: Query<&mut AnimationPlayer>,
    animations: Res<WalkAnimations>,
) {
    let Ok(model) = models.get(ready.entity) else { return };
    let (graph, node) = animations.0[model.0].clone();
    for entity in children.iter_descendants(ready.entity) {
        if let Ok(mut player) = players.get_mut(entity) {
            player.play(node).repeat().set_speed(1.4);
            commands.entity(entity).insert(AnimationGraphHandle(graph.clone()));
        }
    }
}

pub struct Spawner<'a, 'w, 's> {
    pub commands: &'a mut Commands<'w, 's>,
    pub assets: &'a AssetServer,
    pub meshes: &'a mut Assets<Mesh>,
    pub materials: &'a mut Assets<StandardMaterial>,
    pub wood: &'a Wood,
    pub style: Style,
    pub variant: Variant,
    pub kit: BuildingKit,
    pub parent: Entity,
}

fn visibility(shown: bool) -> Visibility {
    if shown { Visibility::Inherited } else { Visibility::Hidden }
}

impl Spawner<'_, '_, '_> {
    fn color(&mut self, hex: &str) -> Handle<StandardMaterial> {
        self.materials.add(StandardMaterial {
            base_color: Srgba::hex(hex).unwrap().into(),
            perceptual_roughness: 0.8,
            ..default()
        })
    }

    pub fn walker(&mut self, job: Job, route: usize, distance: f32, speed: f32) -> Entity {
        let root = self.commands.spawn((Walker { route, distance, speed }, Transform::default(), Visibility::default(), ChildOf(self.parent))).id();

        let model = job.kenney_model();
        let kenney = self
            .commands
            .spawn((
                Pack::Characters.scene(self.assets, model),
                KenneyModel(model),
                Transform::from_scale(Vec3::splat(Pack::Characters.scale())),
                StyleTag(Style::Kenney),
                visibility(self.style == Style::Kenney),
            ))
            .observe(start_walk)
            .id();

        let toy = self.toy_figure(job, distance);
        self.commands.entity(root).add_children(&[kenney, toy]);
        root
    }

    /// A rigid peg figure: a tapered body, a head, and one item that shows the job.
    fn toy_figure(&mut self, job: Job, phase: f32) -> Entity {
        let (body_color, item_color) = match job {
            Job::Miller => ("#8a7f6a", "#f2efe6"),
            Job::Baker => ("#a3643f", "#f7f4ee"),
            Job::Sawyer => ("#4f6b3a", "#6b4a2b"),
            Job::Carpenter => ("#3f5f8a", "#8a5a2b"),
            Job::Carter => ("#7a3b3b", "#5a4630"),
        };
        let body = self.color(body_color);
        let skin = self.color("#e8b48f");
        let item = self.color(item_color);

        let body_mesh = self.meshes.add(ConicalFrustum { radius_top: 0.055, radius_bottom: 0.095, height: 0.3 });
        let head_mesh = self.meshes.add(Sphere::new(0.075));
        let figure = self
            .commands
            .spawn((Transform::default(), Bob { phase }, StyleTag(Style::Toy), visibility(self.style == Style::Toy)))
            .id();
        let mut parts = vec![
            self.commands.spawn((Mesh3d(body_mesh), MeshMaterial3d(body), Transform::from_xyz(0.0, 0.15, 0.0))).id(),
            self.commands.spawn((Mesh3d(head_mesh), MeshMaterial3d(skin), Transform::from_xyz(0.0, 0.37, 0.0))).id(),
        ];
        let mut add = |spawner: &mut Self, mesh: Mesh, at: Vec3, rotation: Quat| {
            let mesh = spawner.meshes.add(mesh);
            parts.push(
                spawner
                    .commands
                    .spawn((Mesh3d(mesh), MeshMaterial3d(item.clone()), Transform::from_translation(at).with_rotation(rotation)))
                    .id(),
            );
        };
        match job {
            Job::Miller => {
                add(self, Cuboid::new(0.13, 0.2, 0.02).into(), Vec3::new(0.0, 0.13, 0.085), Quat::from_rotation_x(-0.12));
                add(self, Cylinder::new(0.08, 0.03).into(), Vec3::new(0.0, 0.44, 0.0), Quat::IDENTITY);
            }
            Job::Baker => {
                add(self, Cuboid::new(0.13, 0.2, 0.02).into(), Vec3::new(0.0, 0.13, 0.085), Quat::from_rotation_x(-0.12));
                add(self, Cylinder::new(0.065, 0.1).into(), Vec3::new(0.0, 0.47, 0.0), Quat::IDENTITY);
            }
            Job::Sawyer => {
                add(self, Cylinder::new(0.08, 0.04).into(), Vec3::new(0.0, 0.44, 0.0), Quat::IDENTITY);
                add(self, Cuboid::new(0.025, 0.24, 0.025).into(), Vec3::new(0.1, 0.2, 0.03), Quat::from_rotation_z(0.3));
            }
            Job::Carpenter => {
                add(self, Cone { radius: 0.085, height: 0.12 }.into(), Vec3::new(0.0, 0.47, 0.0), Quat::IDENTITY);
                add(self, Cuboid::new(0.02, 0.15, 0.02).into(), Vec3::new(-0.1, 0.15, 0.03), Quat::from_rotation_z(-0.3));
            }
            Job::Carter => {
                add(self, Cylinder::new(0.12, 0.015).into(), Vec3::new(0.0, 0.43, 0.0), Quat::IDENTITY);
                add(self, Cylinder::new(0.06, 0.05).into(), Vec3::new(0.0, 0.46, 0.0), Quat::IDENTITY);
            }
        }
        self.commands.entity(figure).add_children(&parts);
        figure
    }

    /// A handcart behind `puller`, in both variants, with `load` on its bed.
    pub fn cart(&mut self, puller: Entity, load: Load) {
        let root = self.commands.spawn((Cart { puller, behind: 0.55 }, Transform::default(), Visibility::default(), ChildOf(self.parent))).id();

        let town = self
            .commands
            .spawn((
                Pack::Town.scene(self.assets, "cart"),
                Transform::from_scale(Vec3::splat(0.5)).with_rotation(Quat::from_rotation_y(TOWN_CART_YAW)),
                VariantTag(Variant::Town),
                visibility(cart_variant(self.kit, self.variant) == Variant::Town),
            ))
            .id();
        let retro = self.retro_cart();
        let load = self.load(load);
        self.commands.entity(root).add_children(&[town, retro, load]);
    }

    fn retro(&mut self, name: &'static str, transform: Transform) -> Entity {
        self.commands.spawn((Pack::Retro.scene(self.assets, name), transform)).id()
    }

    fn retro_cart(&mut self) -> Entity {
        let root = self
            .commands
            .spawn((Transform::default(), VariantTag(Variant::Retro), visibility(cart_variant(self.kit, self.variant) == Variant::Retro)))
            .id();
        let planks = self.materials.add(StandardMaterial {
            base_color_texture: Some(self.assets.load("retro/Textures/planks.png")),
            perceptual_roughness: 0.9,
            ..default()
        });
        let wheel_mesh = self.meshes.add(Cylinder::new(0.13, 0.04));
        let mut parts = vec![
            self.retro("wood-floor", Transform::from_xyz(0.0, 0.14, 0.0).with_scale(Vec3::new(0.42, 0.6, 0.62))),
            self.retro(
                "fence-wood",
                Transform::from_xyz(-0.21, 0.2, 0.0).with_rotation(Quat::from_rotation_y(FRAC_PI_2)).with_scale(Vec3::new(0.62, 0.5, 1.0)),
            ),
            self.retro(
                "fence-wood",
                Transform::from_xyz(0.21, 0.2, 0.0).with_rotation(Quat::from_rotation_y(FRAC_PI_2)).with_scale(Vec3::new(0.62, 0.5, 1.0)),
            ),
        ];
        for x in [-0.25, 0.25] {
            parts.push(
                self.commands
                    .spawn((
                        Mesh3d(wheel_mesh.clone()),
                        MeshMaterial3d(planks.clone()),
                        Transform::from_xyz(x, 0.13, -0.02).with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                    ))
                    .id(),
            );
        }
        for x in [-0.14, 0.14] {
            parts.push(self.retro(
                "structure-pole",
                Transform::from_xyz(x, 0.2, 0.28)
                    .with_rotation(Quat::from_rotation_x(FRAC_PI_2 - 0.25))
                    .with_scale(Vec3::new(0.6, 0.45, 0.6)),
            ));
        }
        self.commands.entity(root).add_children(&parts);
        root
    }

    fn load(&mut self, load: Load) -> Entity {
        let root = self.commands.spawn((Transform::from_xyz(0.0, 0.2, -0.02), Visibility::default())).id();
        let sacks: Vec<(&'static str, Vec3, f32)> = match load {
            Load::Grain => vec![
                ("mdvl_food_grain_sack_01", Vec3::new(-0.08, 0.0, -0.12), 0.0),
                ("mdvl_food_grain_sack_01", Vec3::new(0.08, 0.0, 0.05), 60.0),
                ("mdvl_food_grain_sack_01", Vec3::new(-0.06, 0.0, 0.16), 120.0),
            ],
            Load::Flour => vec![
                ("mdvl_props_sack_01", Vec3::new(-0.07, 0.0, -0.1), 0.0),
                ("mdvl_props_sack_01", Vec3::new(0.08, 0.0, 0.1), 90.0),
            ],
            Load::Logs | Load::Planks => Vec::new(),
        };
        let mut children: Vec<Entity> = sacks
            .into_iter()
            .map(|(name, at, yaw)| {
                self.commands
                    .spawn((
                        Pack::Avramania.scene(self.assets, name),
                        Transform::from_translation(at)
                            .with_rotation(Quat::from_rotation_y(yaw.to_radians()))
                            .with_scale(Vec3::splat(Pack::Avramania.scale())),
                    ))
                    .id()
            })
            .collect();
        let pieces: Vec<(Piece, Transform)> = match load {
            Load::Logs => wood::log_pile(Vec3::ZERO, 0.0).into_iter().take(5).map(|t| (Piece::Log, t.with_scale(Vec3::new(0.8, 0.8, 0.75)))).collect(),
            Load::Planks => wood::plank_stack(Vec3::ZERO, 0.0, 3).into_iter().map(|t| (Piece::Plank, t.with_scale(Vec3::new(1.0, 1.0, 0.95)))).collect(),
            Load::Grain | Load::Flour => Vec::new(),
        };
        for (piece, transform) in pieces {
            children.push(self.commands.spawn((self.wood.bundle(piece, self.kit), transform)).id());
        }
        self.commands.entity(root).add_children(&children);
        root
    }
}

/// The Fantasy Town cart model's handles point along its local -Z; this turns them to +Z, toward the puller.
const TOWN_CART_YAW: f32 = std::f32::consts::PI;

fn facing(direction: Vec3) -> Quat {
    Quat::from_rotation_y(direction.x.atan2(direction.z))
}

pub fn move_walkers(time: Res<Time>, routes: Res<Routes>, mut walkers: Query<(&mut Walker, &mut Transform)>) {
    for (mut walker, mut transform) in &mut walkers {
        walker.distance += walker.speed * time.delta_secs();
        let (position, direction) = routes.0[walker.route].sample(walker.distance);
        transform.translation = position;
        transform.rotation = facing(direction);
    }
}

pub fn move_carts(
    routes: Res<Routes>,
    walkers: Query<&Walker>,
    mut carts: Query<(&Cart, &mut Transform)>,
) {
    for (cart, mut transform) in &mut carts {
        let Ok(walker) = walkers.get(cart.puller) else { continue };
        let route = &routes.0[walker.route];
        let (position, _) = route.sample(walker.distance - cart.behind);
        let (ahead, _) = route.sample(walker.distance - 0.1);
        transform.translation = position;
        transform.rotation = facing(ahead - position);
    }
}

pub fn bob(time: Res<Time>, mut figures: Query<(&Bob, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (bob, mut transform) in &mut figures {
        let step = (t * 9.0 + bob.phase * 3.0).sin();
        transform.translation.y = step.abs() * 0.025;
        transform.rotation = Quat::from_rotation_z(step * 0.08);
    }
}
