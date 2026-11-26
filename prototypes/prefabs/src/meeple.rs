use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use crate::camera::OrbitCamera;
use crate::kit::Pack;
use crate::people::Walker;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Shape {
    #[default]
    Peg,
    Meeple,
    Pawn,
}

impl Shape {
    pub const ALL: [Shape; 3] = [Shape::Peg, Shape::Meeple, Shape::Pawn];

    pub fn name(self) -> &'static str {
        match self {
            Shape::Peg => "peg",
            Shape::Meeple => "board-game meeple",
            Shape::Pawn => "pawn",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Shape::Peg => Shape::Meeple,
            Shape::Meeple => Shape::Pawn,
            Shape::Pawn => Shape::Peg,
        }
    }

    fn anchors(self) -> Anchors {
        match self {
            Shape::Peg => Anchors {
                head_top: 0.445,
                chest: Vec3::new(0.0, 0.18, 0.075),
                back: Vec3::new(0.0, 0.22, -0.08),
                hand: Vec3::new(0.1, 0.15, 0.04),
            },
            Shape::Meeple => Anchors {
                head_top: 0.44,
                chest: Vec3::new(0.0, 0.2, 0.05),
                back: Vec3::new(0.0, 0.22, -0.06),
                hand: Vec3::new(0.15, 0.24, 0.04),
            },
            Shape::Pawn => Anchors {
                head_top: 0.44,
                chest: Vec3::new(0.0, 0.18, 0.065),
                back: Vec3::new(0.0, 0.2, -0.075),
                hand: Vec3::new(0.09, 0.15, 0.04),
            },
        }
    }
}

struct Anchors {
    head_top: f32,
    chest: Vec3,
    back: Vec3,
    hand: Vec3,
}

/// What a meeple wears: its job item, or the look of a traveller or an external merchant.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    Miller,
    Baker,
    Sawyer,
    Carpenter,
    Traveller,
    Merchant,
    Plain,
}

impl Look {
    pub const ALL: [Look; 7] = [Look::Miller, Look::Baker, Look::Sawyer, Look::Carpenter, Look::Traveller, Look::Merchant, Look::Plain];

    pub fn name(self) -> &'static str {
        match self {
            Look::Miller => "miller",
            Look::Baker => "baker",
            Look::Sawyer => "sawyer",
            Look::Carpenter => "furniture maker",
            Look::Traveller => "traveller",
            Look::Merchant => "external merchant",
            Look::Plain => "no job",
        }
    }

    fn index(self) -> usize {
        Look::ALL.iter().position(|&l| l == self).unwrap()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Carry {
    Nothing,
    Bread,
    Chair,
    Bundle,
}

/// The current cargo of a meeple. Cargo models of other kinds are hidden.
#[derive(Component)]
pub struct Carrying(pub Carry);

/// Walk bob: on while `walking` (or while the meeple has a `Walker`).
#[derive(Component)]
pub struct Gait {
    pub walking: bool,
    pub phase: f32,
}

#[derive(Component)]
pub struct Bobber {
    root: Entity,
}

/// Zoom level rules for parts of meeples and carts.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Lod {
    /// Job items and cargo: near only.
    Near,
    /// Bodies and carts: near and medium.
    NotFar,
    /// A dot: far only.
    Far,
}

#[derive(Component)]
pub struct ShapeTag(pub Shape);

#[derive(Component)]
pub struct CargoTag {
    root: Entity,
    carry: Carry,
}

#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Zoom {
    Near,
    Medium,
    Far,
}

impl Zoom {
    pub fn name(self) -> &'static str {
        match self {
            Zoom::Near => "near",
            Zoom::Medium => "medium (no items, no cargo)",
            Zoom::Far => "far (dots)",
        }
    }
}

pub const MEDIUM_DISTANCE: f32 = 24.0;
pub const FAR_DISTANCE: f32 = 42.0;

#[derive(Resource)]
pub struct MeepleAssets {
    skin: Handle<StandardMaterial>,
    bodies: Vec<Handle<StandardMaterial>>,
    white: Handle<StandardMaterial>,
    brown: Handle<StandardMaterial>,
    dark: Handle<StandardMaterial>,
    green: Handle<StandardMaterial>,
    purple: Handle<StandardMaterial>,
    cloth: Handle<StandardMaterial>,
    metal: Handle<StandardMaterial>,
    pub dot: Handle<Mesh>,
    pub dot_materials: Vec<Handle<StandardMaterial>>,
    pub cart_dot: Handle<StandardMaterial>,
    meshes: MeepleMeshes,
}

struct MeepleMeshes {
    peg_body: Handle<Mesh>,
    sphere_head: Handle<Mesh>,
    disc_head: Handle<Mesh>,
    torso: Handle<Mesh>,
    arms: Handle<Mesh>,
    leg: Handle<Mesh>,
    pawn_base: Handle<Mesh>,
    pawn_body: Handle<Mesh>,
    pawn_collar: Handle<Mesh>,
    flat_cap: Handle<Mesh>,
    toque: Handle<Mesh>,
    cap: Handle<Mesh>,
    hood: Handle<Mesh>,
    brim: Handle<Mesh>,
    crown: Handle<Mesh>,
    beret: Handle<Mesh>,
    apron: Handle<Mesh>,
    blade: Handle<Mesh>,
    handle: Handle<Mesh>,
    hammer_handle: Handle<Mesh>,
    hammer_head: Handle<Mesh>,
    stick: Handle<Mesh>,
    bundle: Handle<Mesh>,
    basket: Handle<Mesh>,
}

impl MeepleAssets {
    pub fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let mut flat = |hex: &str| {
            materials.add(StandardMaterial { base_color: Srgba::hex(hex).unwrap().into(), perceptual_roughness: 0.8, ..default() })
        };
        let body_colors = ["#8a7f6a", "#a3643f", "#4f6b3a", "#3f5f8a", "#6d6a8a", "#6b3f7a", "#9a8f7c"];
        let bodies: Vec<_> = body_colors.iter().map(|c| flat(c)).collect();
        let dot_colors = ["#f4efe2", "#e9a25f", "#7fbf5a", "#5f8fd6", "#b8b4d8", "#b26fd0", "#d8cfbf"];
        let dot_materials: Vec<_> = dot_colors
            .iter()
            .map(|c| materials.add(StandardMaterial { base_color: Srgba::hex(c).unwrap().into(), unlit: true, ..default() }))
            .collect();
        let cart_dot = materials.add(StandardMaterial { base_color: Srgba::hex("#5a3d26").unwrap().into(), unlit: true, ..default() });
        let mut flat = |hex: &str| {
            materials.add(StandardMaterial { base_color: Srgba::hex(hex).unwrap().into(), perceptual_roughness: 0.8, ..default() })
        };
        let skin = flat("#e8b48f");
        let white = flat("#f6f2e8");
        let brown = flat("#6b4a2b");
        let dark = flat("#3a3a40");
        let green = flat("#4f7a3a");
        let purple = flat("#7a3f8a");
        let cloth = flat("#c9b28a");
        let metal = flat("#b8bcc4");
        let mut add = |mesh: Mesh| meshes.add(mesh);
        let m = MeepleMeshes {
            peg_body: add(round_peg(0.095, 0.055, 0.3)),
            sphere_head: add(Sphere::new(0.075).into()),
            disc_head: add(Mesh::from(Cylinder::new(0.07, 0.09)).rotated_by(Quat::from_rotation_x(FRAC_PI_2))),
            torso: add(Cuboid::new(0.14, 0.16, 0.09).into()),
            arms: add(Cuboid::new(0.3, 0.065, 0.09).into()),
            leg: add(Cuboid::new(0.07, 0.15, 0.09).into()),
            pawn_base: add(Cylinder::new(0.095, 0.04).into()),
            pawn_body: add(ConicalFrustum { radius_top: 0.04, radius_bottom: 0.075, height: 0.25 }.into()),
            pawn_collar: add(Cylinder::new(0.062, 0.025).into()),
            flat_cap: add(Cylinder::new(0.08, 0.03).into()),
            toque: add(Cylinder::new(0.06, 0.1).into()),
            cap: add(Cylinder::new(0.078, 0.035).into()),
            hood: add(Cone { radius: 0.085, height: 0.12 }.into()),
            brim: add(Cylinder::new(0.12, 0.012).into()),
            crown: add(Cylinder::new(0.06, 0.05).into()),
            beret: add(Cylinder::new(0.085, 0.04).into()),
            apron: add(Cuboid::new(0.12, 0.18, 0.015).into()),
            blade: add(Cuboid::new(0.015, 0.035, 0.22).into()),
            handle: add(Cuboid::new(0.025, 0.05, 0.035).into()),
            hammer_handle: add(Cuboid::new(0.018, 0.14, 0.018).into()),
            hammer_head: add(Cuboid::new(0.06, 0.025, 0.025).into()),
            stick: add(Cylinder::new(0.012, 0.5).into()),
            bundle: add(Sphere::new(0.07).into()),
            basket: add(Cylinder::new(0.07, 0.06).into()),
        };
        MeepleAssets {
            skin,
            bodies,
            white,
            brown,
            dark,
            green,
            purple,
            cloth,
            metal,
            dot: meshes.add(Sphere::new(0.12)),
            dot_materials,
            cart_dot,
            meshes: m,
        }
    }
}

/// A body of revolution from y = 0 to `height`: a half-sphere of radius `bottom` that narrows to
/// `top` at the flat top.
fn round_peg(bottom: f32, top: f32, height: f32) -> Mesh {
    let mut profile: Vec<Vec2> = (0..=8)
        .map(|k| {
            let a = -FRAC_PI_2 + k as f32 / 8.0 * FRAC_PI_2;
            Vec2::new(bottom * a.cos(), bottom + bottom * a.sin())
        })
        .collect();
    profile.push(Vec2::new(top, height));
    profile.push(Vec2::new(0.0, height));
    lathe(&profile, 24)
}

/// Turns `profile` (radius, height) around the Y axis.
fn lathe(profile: &[Vec2], segments: u32) -> Mesh {
    let rings = profile.len();
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    for (k, p) in profile.iter().enumerate() {
        let prev = profile[k.saturating_sub(1)];
        let next = profile[(k + 1).min(rings - 1)];
        let tangent = (next - prev).normalize_or(Vec2::Y);
        let n = Vec2::new(tangent.y, -tangent.x);
        for s in 0..=segments {
            let a = s as f32 / segments as f32 * std::f32::consts::TAU;
            positions.push([p.x * a.cos(), p.y, p.x * a.sin()]);
            normals.push([n.x * a.cos(), n.y, n.x * a.sin()]);
        }
    }
    let row = segments + 1;
    let mut indices = Vec::new();
    for k in 0..rings as u32 - 1 {
        for s in 0..segments {
            let (a, b) = (k * row + s, (k + 1) * row + s);
            indices.extend([a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, bevy::asset::RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_indices(bevy::mesh::Indices::U32(indices))
}

pub struct MeepleSpec<'a> {
    pub look: Look,
    /// Cargo models to create. `Carrying` selects the visible one.
    pub carries: &'a [Carry],
    pub carrying: Carry,
    /// Shapes to create. Only the current shape is visible.
    pub shapes: &'a [Shape],
    pub transform: Transform,
}

/// Spawns a meeple under `parent` and returns its root. The root faces +Z.
pub fn spawn(commands: &mut Commands, assets: &AssetServer, m: &MeepleAssets, parent: Entity, spec: MeepleSpec) -> Entity {
    let root = commands
        .spawn((spec.transform, Visibility::default(), Carrying(spec.carrying), Gait { walking: false, phase: spec.transform.translation.x * 3.1 }, ChildOf(parent)))
        .id();
    commands.spawn((
        Mesh3d(m.dot.clone()),
        MeshMaterial3d(m.dot_materials[spec.look.index()].clone()),
        Transform::from_xyz(0.0, 0.12, 0.0),
        Lod::Far,
        Visibility::Hidden,
        ChildOf(root),
    ));
    for &shape in spec.shapes {
        let figure = commands.spawn((Transform::default(), Visibility::default(), ShapeTag(shape), Lod::NotFar, Bobber { root }, ChildOf(root))).id();
        body(commands, m, figure, shape, spec.look);
        items(commands, m, figure, shape, spec.look);
        for &carry in spec.carries {
            cargo(commands, assets, m, figure, root, shape, carry);
        }
    }
    root
}

fn part(commands: &mut Commands, parent: Entity, mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>, transform: Transform) -> Entity {
    commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), transform, ChildOf(parent))).id()
}

fn body(commands: &mut Commands, m: &MeepleAssets, figure: Entity, shape: Shape, look: Look) {
    let body = &m.bodies[look.index()];
    let mm = &m.meshes;
    match shape {
        Shape::Peg => {
            part(commands, figure, &mm.peg_body, body, Transform::default());
            part(commands, figure, &mm.sphere_head, &m.skin, Transform::from_xyz(0.0, 0.37, 0.0));
        }
        Shape::Meeple => {
            for side in [-1.0, 1.0] {
                part(commands, figure, &mm.leg, body, Transform::from_xyz(side * 0.045, 0.075, 0.0).with_rotation(Quat::from_rotation_z(side * 0.18)));
            }
            part(commands, figure, &mm.torso, body, Transform::from_xyz(0.0, 0.21, 0.0));
            part(commands, figure, &mm.arms, body, Transform::from_xyz(0.0, 0.255, 0.0));
            part(commands, figure, &mm.disc_head, &m.skin, Transform::from_xyz(0.0, 0.37, 0.0));
        }
        Shape::Pawn => {
            part(commands, figure, &mm.pawn_base, body, Transform::from_xyz(0.0, 0.02, 0.0));
            part(commands, figure, &mm.pawn_body, body, Transform::from_xyz(0.0, 0.165, 0.0));
            part(commands, figure, &mm.pawn_collar, body, Transform::from_xyz(0.0, 0.29, 0.0));
            part(commands, figure, &mm.sphere_head, &m.skin, Transform::from_xyz(0.0, 0.37, 0.0));
        }
    }
}

fn item(commands: &mut Commands, figure: Entity, mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>, transform: Transform) {
    let entity = part(commands, figure, mesh, material, transform);
    commands.entity(entity).insert(Lod::Near);
}

fn items(commands: &mut Commands, m: &MeepleAssets, figure: Entity, shape: Shape, look: Look) {
    let a = shape.anchors();
    let mm = &m.meshes;
    let top = |dy: f32| Transform::from_xyz(0.0, a.head_top + dy, 0.0);
    let apron = Transform::from_translation(a.chest).with_rotation(Quat::from_rotation_x(-0.12));
    match look {
        Look::Miller => {
            item(commands, figure, &mm.flat_cap, &m.white, top(-0.005));
            item(commands, figure, &mm.apron, &m.white, apron);
        }
        Look::Baker => {
            item(commands, figure, &mm.toque, &m.white, top(0.03));
            item(commands, figure, &mm.apron, &m.white, apron);
        }
        Look::Sawyer => {
            item(commands, figure, &mm.cap, &m.brown, top(-0.005));
            item(commands, figure, &mm.handle, &m.brown, Transform::from_translation(a.hand));
            item(commands, figure, &mm.blade, &m.metal, Transform::from_translation(a.hand + Vec3::new(0.0, -0.005, 0.13)));
        }
        Look::Carpenter => {
            item(commands, figure, &mm.hood, &m.green, top(0.03));
            item(commands, figure, &mm.hammer_handle, &m.brown, Transform::from_translation(a.hand).with_rotation(Quat::from_rotation_z(-0.3)));
            item(
                commands,
                figure,
                &mm.hammer_head,
                &m.dark,
                Transform::from_translation(a.hand + Vec3::new(0.02, 0.065, 0.0)).with_rotation(Quat::from_rotation_z(-0.3)),
            );
        }
        Look::Traveller => {
            item(commands, figure, &mm.brim, &m.brown, top(-0.01));
            item(commands, figure, &mm.crown, &m.brown, top(0.02));
            item(commands, figure, &mm.stick, &m.brown, Transform::from_xyz(a.hand.x + 0.02, 0.25, a.hand.z + 0.02));
        }
        Look::Merchant => {
            item(commands, figure, &mm.beret, &m.purple, top(0.005).with_rotation(Quat::from_rotation_z(0.25)));
            item(commands, figure, &mm.apron, &m.purple, apron);
        }
        Look::Plain => {}
    }
}

fn cargo(commands: &mut Commands, assets: &AssetServer, m: &MeepleAssets, figure: Entity, root: Entity, shape: Shape, carry: Carry) {
    let a = shape.anchors();
    let mm = &m.meshes;
    let holder = commands.spawn((Transform::default(), Visibility::Hidden, CargoTag { root, carry }, Lod::Near, ChildOf(figure))).id();
    match carry {
        Carry::Nothing => {}
        Carry::Bread => {
            let at = a.chest + Vec3::new(0.0, -0.04, 0.06);
            part(commands, holder, &mm.basket, &m.brown, Transform::from_translation(at));
            commands.spawn((
                Pack::Avramania.scene(assets, "mdvl_food_loaf_01"),
                Transform::from_translation(at + Vec3::Y * 0.03).with_scale(Vec3::splat(Pack::Avramania.scale() * 0.6)),
                ChildOf(holder),
            ));
        }
        Carry::Chair => {
            commands.spawn((
                Pack::Furniture.scene(assets, "chair"),
                Transform::from_translation(a.back + Vec3::new(0.06, -0.12, -0.02))
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::PI))
                    .with_scale(Vec3::splat(Pack::Furniture.scale() * 0.6)),
                ChildOf(holder),
            ));
        }
        Carry::Bundle => {
            part(commands, holder, &mm.bundle, &m.cloth, Transform::from_translation(a.back + Vec3::Y * 0.02));
        }
    }
}

/// The current meeple shape, the zoom level, and the camera distance thresholds.
pub fn zoom_level(cameras: Query<&OrbitCamera>, mut zoom: ResMut<Zoom>) {
    let Some(camera) = cameras.iter().next() else { return };
    let level = if camera.distance >= FAR_DISTANCE {
        Zoom::Far
    } else if camera.distance >= MEDIUM_DISTANCE {
        Zoom::Medium
    } else {
        Zoom::Near
    };
    if *zoom != level {
        *zoom = level;
    }
}

#[derive(Resource, Clone, Copy, PartialEq, Eq)]
pub struct CurrentShape(pub Shape);

pub fn visibility(
    shape: Res<CurrentShape>,
    zoom: Res<Zoom>,
    carrying: Query<&Carrying>,
    mut parts: Query<(Option<&Lod>, Option<&ShapeTag>, Option<&CargoTag>, &mut Visibility), Or<(With<Lod>, With<ShapeTag>, With<CargoTag>)>>,
) {
    for (lod, shape_tag, cargo, mut visibility) in &mut parts {
        let mut visible = match lod {
            Some(Lod::Near) => *zoom == Zoom::Near,
            Some(Lod::NotFar) => *zoom != Zoom::Far,
            Some(Lod::Far) => *zoom == Zoom::Far,
            None => true,
        };
        if let Some(tag) = shape_tag {
            visible &= tag.0 == shape.0;
        }
        if let Some(cargo) = cargo {
            visible &= carrying.get(cargo.root).is_ok_and(|c| c.0 == cargo.carry && c.0 != Carry::Nothing);
        }
        let wanted = if visible { Visibility::Inherited } else { Visibility::Hidden };
        if *visibility != wanted {
            *visibility = wanted;
        }
    }
}

pub fn bob(time: Res<Time>, roots: Query<(&Gait, Option<&Walker>)>, mut bobbers: Query<(&Bobber, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (bobber, mut transform) in &mut bobbers {
        let Ok((gait, walker)) = roots.get(bobber.root) else { continue };
        if gait.walking || walker.is_some() {
            let step = (t * 9.0 + gait.phase).sin();
            transform.translation.y = step.abs() * 0.025;
            transform.rotation = Quat::from_rotation_z(step * 0.08);
        } else if transform.translation.y != 0.0 {
            *transform = Transform::default();
        }
    }
}
