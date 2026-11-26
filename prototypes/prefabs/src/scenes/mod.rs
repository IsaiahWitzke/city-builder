pub mod block;
pub mod crowd;
pub mod day;
pub mod deform;
pub mod families;
pub mod house;
pub mod meeples;
pub mod prefabs;
pub mod roads;

use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use crate::camera::OrbitCamera;
use crate::kit;
use crate::lighting::Lighting;
use crate::meeple::MeepleAssets;
use crate::effects::{Shrinking, SmokeSource};
use crate::prefab::{Builder, BuildingKit, Mark, Model, Shown, Stage};
use crate::wood::Wood;
use crate::{show, Args, View};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SceneKind {
    Prefabs,
    Meeples,
    House,
    Day,
    Families,
    Roads,
    Crowd,
    Deform,
    Block,
}

impl SceneKind {
    pub const ALL: [SceneKind; 9] = [
        SceneKind::Prefabs,
        SceneKind::Meeples,
        SceneKind::House,
        SceneKind::Day,
        SceneKind::Families,
        SceneKind::Roads,
        SceneKind::Crowd,
        SceneKind::Deform,
        SceneKind::Block,
    ];

    pub fn name(self) -> &'static str {
        match self {
            SceneKind::Prefabs => "prefabs",
            SceneKind::Meeples => "meeples",
            SceneKind::House => "house",
            SceneKind::Day => "day",
            SceneKind::Families => "families",
            SceneKind::Roads => "roads",
            SceneKind::Crowd => "crowd",
            SceneKind::Deform => "deform",
            SceneKind::Block => "block",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.name() == name)
    }

    fn index(self) -> usize {
        Self::ALL.iter().position(|&s| s == self).unwrap()
    }

    pub fn next(self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    pub fn previous(self) -> Self {
        Self::ALL[(self.index() + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    /// What the scene shows, and its own keys.
    pub fn help(self) -> &'static str {
        match self {
            SceneKind::Prefabs => "The four V0 businesses in two kits.   1-4: stage   K: kit   C: characters   T: sails, chimney, cart (Retro Fantasy)",
            SceneKind::Meeples => "Meeples, version 2: jobs, cargo, carts, visible work, building animations.   V: meeple shape",
            SceneKind::House => "The V0 house: 2 households, 2 doors.   1-4: stage",
            SceneKind::Day => "One day: commute, bakery, work, deliveries, newcomer, leaver.   , .: game speed   V: meeple shape",
            SceneKind::Families => "Family colors on buildings and carts.   V: how the family shows",
            SceneKind::Roads => "Flat-color roads, tracks, and desire paths. Meeples and carts follow the road graph.   V: meeple shape",
            SceneKind::Crowd => "Many meeples and carts. Zoom out for the medium and far levels.   V: meeple shape",
            SceneKind::Deform => "Fantasy Town buildings on skewed footprints along a curved road.   R: deformed or rectangular",
            SceneKind::Block => "A block of 1 x 1 houses.   Click: +1 storey   Right click: -1 storey   C: lookup table or WFC   N: new WFC seed   R: deformed or rectangular",
        }
    }

    pub fn camera(self) -> OrbitCamera {
        let (focus, yaw, pitch, distance) = match self {
            SceneKind::Prefabs => (Vec3::new(-0.8, 0.8, -1.0), 15.0, 32.0, 19.0),
            SceneKind::Meeples => (Vec3::new(0.0, 0.4, 0.5), 10.0, 28.0, 9.0),
            SceneKind::House => (Vec3::new(0.0, 0.8, 0.0), 15.0, 28.0, 13.0),
            SceneKind::Day => (Vec3::new(-1.0, 0.4, 0.8), 10.0, 55.0, 23.0),
            SceneKind::Families => (Vec3::new(-0.5, 0.6, 0.0), 12.0, 48.0, 20.0),
            SceneKind::Roads => (Vec3::new(0.0, 0.5, 0.0), 20.0, 50.0, 26.0),
            SceneKind::Crowd => (Vec3::new(0.0, 0.5, 0.0), 20.0, 45.0, 22.0),
            SceneKind::Deform => (Vec3::new(0.0, 0.6, -0.5), 0.0, 52.0, 23.0),
            SceneKind::Block => (Vec3::new(0.0, 0.8, 0.3), 20.0, 48.0, 21.0),
        };
        OrbitCamera { focus, yaw: f32::to_radians(yaw), pitch: f32::to_radians(pitch), distance }
    }
}

#[derive(Resource)]
pub struct CurrentScene(pub SceneKind);

/// Every entity of a scene is a descendant of this entity.
#[derive(Component)]
pub struct SceneRoot;

#[derive(SystemParam)]
pub struct Ctx<'w, 's> {
    pub commands: Commands<'w, 's>,
    pub assets: Res<'w, AssetServer>,
    pub meshes: ResMut<'w, Assets<Mesh>>,
    pub materials: ResMut<'w, Assets<StandardMaterial>>,
    pub images: ResMut<'w, Assets<Image>>,
    pub wood: Res<'w, Wood>,
    pub meeple: Res<'w, MeepleAssets>,
    pub view: Res<'w, View>,
    pub args: Res<'w, Args>,
    pub shape: Res<'w, crate::meeple::CurrentShape>,
}

impl Ctx<'_, '_> {
    pub fn flat(&mut self, hex: &str) -> Handle<StandardMaterial> {
        self.materials.add(StandardMaterial {
            base_color: Srgba::hex(hex).unwrap().into(),
            perceptual_roughness: 1.0,
            reflectance: 0.1,
            ..default()
        })
    }

    /// A flat ground plane of `size`, centered at `at`.
    pub fn plane(&mut self, root: Entity, size: Vec2, at: Vec3, color: &str) -> Entity {
        let mesh = self.meshes.add(Plane3d::default().mesh().size(size.x, size.y));
        let material = self.flat(color);
        self.commands.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::from_translation(at), NotShadowCaster, ChildOf(root))).id()
    }

    /// Flat-color grass under the whole scene.
    pub fn town_grass(&mut self, root: Entity) {
        self.plane(root, Vec2::splat(GROUND), Vec3::ZERO, GRASS);
    }
}

pub const GROUND: f32 = 40.0;
pub const GRASS: &str = "#7cb86a";
pub const YARD: &str = "#d9b98c";
pub const ROAD: &str = "#c3c3d6";

pub fn switch_scene(
    mut ctx: Ctx,
    current: Res<CurrentScene>,
    roots: Query<Entity, With<SceneRoot>>,
    mut cameras: Query<&mut OrbitCamera>,
    mut lighting: ResMut<Lighting>,
    mut last: Local<Option<SceneKind>>,
) {
    if !current.is_changed() {
        return;
    }
    for root in &roots {
        ctx.commands.entity(root).despawn();
    }
    let root = ctx.commands.spawn((SceneRoot, Transform::default(), Visibility::default())).id();
    if let Some(list) = ctx.args.catalog.clone() {
        ctx.town_grass(root);
        crate::spawn_catalog(&mut ctx, root, &list);
    } else {
        match current.0 {
            SceneKind::Prefabs => prefabs::spawn(&mut ctx, root),
            SceneKind::Meeples => meeples::spawn(&mut ctx, root),
            SceneKind::House => house::spawn(&mut ctx, root),
            SceneKind::Day => day::spawn(&mut ctx, root),
            SceneKind::Families => families::spawn(&mut ctx, root),
            SceneKind::Roads => roads::spawn(&mut ctx, root),
            SceneKind::Crowd => crowd::spawn(&mut ctx, root),
            SceneKind::Deform => deform::spawn(&mut ctx, root),
            SceneKind::Block => block::spawn(&mut ctx, root),
        }
    }

    if *last == Some(current.0) {
        return;
    }
    let mut camera = current.0.camera();
    if last.is_none() {
        let args = &ctx.args;
        camera.focus = args.focus.unwrap_or(camera.focus);
        camera.yaw = args.yaw.map(f32::to_radians).unwrap_or(camera.yaw);
        camera.pitch = args.pitch.map(f32::to_radians).unwrap_or(camera.pitch);
        camera.distance = args.distance.unwrap_or(camera.distance);
    } else {
        *lighting = Lighting::new(ctx.args.lighting);
    }
    *last = Some(current.0);
    for mut orbit in &mut cameras {
        *orbit = camera;
    }
}

pub fn in_scene(kind: SceneKind) -> impl Fn(Res<CurrentScene>) -> bool + Clone {
    move |current: Res<CurrentScene>| current.0 == kind
}

/// How the parts of a spawned building become visible.
#[derive(Clone, Copy)]
pub enum Mode {
    /// One of both kits: visible for the current kit, stage, and variant (`Shown`).
    KitAndStage(BuildingKit),
    /// Visible for the current stage (`StagePart`).
    Stage,
    /// Only the parts of the operating building, always visible.
    Operating,
}

/// Visible from `from` to `until` of the current stage.
#[derive(Component)]
pub struct StagePart {
    pub from: Stage,
    pub until: Stage,
}

/// Spawns `builder`'s parts under a new building root at `transform`, and returns the root.
pub fn spawn_building(ctx: &mut Ctx, parent: Entity, builder: Builder, transform: Transform, mode: Mode) -> Entity {
    let root = ctx.commands.spawn((transform, Visibility::default(), ChildOf(parent))).id();
    let kit = builder.kit;
    let (view_kit, view_stage, view_variant) = (ctx.view.kit, ctx.view.stage, ctx.view.variant);
    for part in builder.parts {
        let operating = (part.from..=part.until).contains(&Stage::Operating);
        if matches!(mode, Mode::Operating) && (!operating || part.variant.is_some_and(|v| v != view_variant)) {
            continue;
        }
        let mut entity = ctx.commands.spawn((part.transform, ChildOf(root)));
        match mode {
            Mode::KitAndStage(kit) => {
                let shown = Shown { kit, from: part.from, until: part.until, variant: part.variant };
                entity.insert((show(shown.visible(view_kit, view_stage, view_variant)), shown));
            }
            Mode::Stage => {
                entity.insert((show((part.from..=part.until).contains(&view_stage)), StagePart { from: part.from, until: part.until }));
            }
            Mode::Operating => {
                entity.insert(Visibility::default());
            }
        }
        match part.model {
            Model::Gltf(pack, name) => {
                entity.insert(pack.scene(&ctx.assets, name));
                if kit::is_narrow_wood(pack, name) {
                    entity.insert(kit::Regrain);
                }
            }
            Model::Wood(piece) => {
                entity.insert(ctx.wood.bundle(piece, kit));
            }
        }
        if let Some(spin) = part.spin {
            entity.insert(spin);
        }
        match part.mark {
            Some(Mark::Shrink) => {
                entity.insert(Shrinking { period: 4.0, shortest: 0.3 });
            }
            Some(Mark::Smoke { offset, size }) => {
                let visibility = match mode {
                    Mode::KitAndStage(kit) => show(Shown { kit, from: part.from, until: part.until, variant: part.variant }.visible(view_kit, view_stage, view_variant)),
                    Mode::Stage => show((part.from..=part.until).contains(&view_stage)),
                    Mode::Operating => Visibility::default(),
                };
                let mut source = ctx.commands.spawn((
                    Transform::from_translation(part.transform.translation + offset),
                    visibility,
                    SmokeSource::new(0.45, size),
                    ChildOf(root),
                ));
                match mode {
                    Mode::KitAndStage(kit) => {
                        source.insert(Shown { kit, from: part.from, until: part.until, variant: part.variant });
                    }
                    Mode::Stage => {
                        source.insert(StagePart { from: part.from, until: part.until });
                    }
                    Mode::Operating => {}
                }
            }
            None => {}
        }
    }
    root
}

pub fn show_stage_parts(view: Res<View>, mut parts: Query<(&StagePart, &mut Visibility)>) {
    if view.is_changed() {
        for (part, mut visibility) in &mut parts {
            *visibility = show((part.from..=part.until).contains(&view.stage));
        }
    }
}
