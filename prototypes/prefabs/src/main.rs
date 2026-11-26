#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod bake;
mod block;
mod buildings;
mod camera;
mod cart;
mod effects;
mod kit;
mod lighting;
mod meeple;
mod people;
mod pieces;
mod prefab;
mod rng;
mod roadnet;
mod scenes;
mod textures;
mod wood;

use bevy::anti_alias::fxaa::Fxaa;
use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::light::DirectionalLightShadowMap;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

use camera::orbit_camera;
use kit::Pack;
use meeple::{CurrentShape, MeepleAssets, Shape, Zoom};
use people::{Style, StyleTag, VariantTag};
use prefab::{BuildingKit, Shown, Spin, Stage, Variant};
use scenes::{in_scene, CurrentScene, SceneKind};
use wood::{Piece, Wood};

#[derive(Resource)]
pub struct Args {
    screenshot: Option<String>,
    yaw: Option<f32>,
    pitch: Option<f32>,
    distance: Option<f32>,
    focus: Option<Vec3>,
    lighting: usize,
    catalog: Option<String>,
    stage: Stage,
    style: Style,
    variant: Variant,
    kit: BuildingKit,
    scene: SceneKind,
    shape: Shape,
    pub crowd: usize,
    /// Start time of the `day` scene, in hours.
    pub hour: Option<f32>,
    /// Start option of the `families` scene.
    pub option: usize,
    /// `deform` and `block` scenes: start with rectangular footprints.
    pub rectangular: bool,
    /// `block` scene: WFC seed.
    pub seed: u64,
    /// `block` scene: start with WFC pieces instead of the lookup table.
    pub wfc: bool,
    /// `block` scene: height changes (cell, delta) applied at the start.
    pub clicks: Vec<(usize, i32)>,
}

impl Args {
    fn parse() -> Self {
        let mut args = Args {
            screenshot: None,
            yaw: None,
            pitch: None,
            distance: None,
            focus: None,
            lighting: 0,
            catalog: None,
            stage: Stage::Operating,
            style: Style::Kenney,
            variant: Variant::Town,
            kit: BuildingKit::Retro,
            scene: SceneKind::Prefabs,
            shape: Shape::Peg,
            crowd: 300,
            hour: None,
            option: 0,
            rectangular: false,
            seed: 1,
            wfc: false,
            clicks: Vec::new(),
        };
        let mut it = std::env::args().skip(1);
        while let Some(flag) = it.next() {
            let mut value = || it.next().unwrap_or_else(|| panic!("{flag} needs a value"));
            match flag.as_str() {
                "--screenshot" => args.screenshot = Some(value()),
                "--yaw" => args.yaw = Some(value().parse().unwrap()),
                "--pitch" => args.pitch = Some(value().parse().unwrap()),
                "--distance" => args.distance = Some(value().parse().unwrap()),
                "--focus" => {
                    let v: Vec<f32> = value().split(',').map(|s| s.parse().unwrap()).collect();
                    args.focus = Some(Vec3::new(v[0], v[1], v[2]));
                }
                "--lighting" => args.lighting = value().parse::<usize>().unwrap() % lighting::PRESETS.len(),
                "--catalog" => args.catalog = Some(value()),
                "--stage" => {
                    let n: usize = value().parse().unwrap();
                    args.stage = *Stage::ALL.get(n.wrapping_sub(1)).expect("--stage must be 1 to 4");
                }
                "--characters" => {
                    args.style = match value().as_str() {
                        "kenney" => Style::Kenney,
                        "toy" => Style::Toy,
                        other => panic!("--characters must be kenney or toy, not {other}"),
                    }
                }
                "--kit" => {
                    args.kit = match value().as_str() {
                        "retro" => BuildingKit::Retro,
                        "town" => BuildingKit::Town,
                        other => panic!("--kit must be retro or town, not {other}"),
                    }
                }
                "--parts" => {
                    args.variant = match value().as_str() {
                        "town" => Variant::Town,
                        "retro" => Variant::Retro,
                        other => panic!("--parts must be town or retro, not {other}"),
                    }
                }
                "--scene" => {
                    let name = value();
                    args.scene = SceneKind::from_name(&name).unwrap_or_else(|| {
                        let names: Vec<_> = SceneKind::ALL.iter().map(|s| s.name()).collect();
                        panic!("--scene must be one of {}, not {name}", names.join(", "))
                    });
                }
                "--shape" => {
                    args.shape = match value().as_str() {
                        "peg" => Shape::Peg,
                        "meeple" => Shape::Meeple,
                        "pawn" => Shape::Pawn,
                        other => panic!("--shape must be peg, meeple, or pawn, not {other}"),
                    }
                }
                "--crowd" => args.crowd = value().parse().unwrap(),
                "--hour" => args.hour = Some(value().parse().unwrap()),
                "--option" => args.option = value().parse::<usize>().unwrap().saturating_sub(1),
                "--rectangular" => args.rectangular = true,
                "--seed" => args.seed = value().parse().unwrap(),
                "--pieces" => {
                    args.wfc = match value().as_str() {
                        "table" => false,
                        "wfc" => true,
                        other => panic!("--pieces must be table or wfc, not {other}"),
                    }
                }
                "--clicks" => {
                    args.clicks = value()
                        .split(',')
                        .map(|c| {
                            let (cell, delta) = c.split_once(':').expect("--clicks wants cell:delta,cell:delta");
                            (cell.parse().unwrap(), delta.parse().unwrap())
                        })
                        .collect()
                }
                other => panic!("unknown argument {other}"),
            }
        }
        args
    }
}

#[derive(Resource)]
pub struct View {
    pub stage: Stage,
    pub style: Style,
    pub variant: Variant,
    pub kit: BuildingKit,
}

/// One line of state that the current scene shows in the HUD.
#[derive(Resource, Default)]
pub struct SceneStatus(pub String);

#[derive(Component)]
struct Hud;

/// Ground, road, and yards that belong to one building kit.
#[derive(Component, Clone, Copy)]
pub struct KitTag(pub BuildingKit);

const CONTROLS: &str = "Tab / Shift+Tab: scene   Left drag / Q E: rotate   Right drag / WASD: pan   Scroll: zoom   Space: pause";

fn hud_text(scene: SceneKind, view: &View, shape: Shape, status: &str, paused: bool) -> String {
    let index = SceneKind::ALL.iter().position(|&s| s == scene).unwrap() + 1;
    let state = match scene {
        SceneKind::Prefabs => {
            let style = match view.style {
                Style::Kenney => "Kenney Mini Characters",
                Style::Toy => "rigid toy figures (code)",
            };
            let kit = match view.kit {
                BuildingKit::Retro => "Retro Fantasy (textures)",
                BuildingKit::Town => "Fantasy Town (flat colors)",
            };
            let variant = match people::cart_variant(view.kit, view.variant) {
                Variant::Town => "Fantasy Town Kit models",
                Variant::Retro => "built from Retro Fantasy pieces",
            };
            format!("Stage: {}   Kit: {kit}   Characters: {style}   Sails, chimney, cart: {variant}", view.stage.name())
        }
        SceneKind::House => format!("Stage: {}", view.stage.name()),
        _ => format!("Meeple shape: {}   {status}", shape.name()),
    };
    format!(
        "{CONTROLS}\nScene {index}/{}: {}   {}\n{state}{}",
        SceneKind::ALL.len(),
        scene.name(),
        scene.help(),
        if paused { "   PAUSED" } else { "" },
    )
}

pub fn show(visible: bool) -> Visibility {
    if visible { Visibility::Inherited } else { Visibility::Hidden }
}

fn main() {
    let args = Args::parse();
    let mut app = App::new();
    app.insert_resource(lighting::Lighting::new(args.lighting))
        .insert_resource(View { stage: args.stage, style: args.style, variant: args.variant, kit: args.kit })
        .insert_resource(CurrentScene(args.scene))
        .insert_resource(CurrentShape(args.shape))
        .insert_resource(Zoom::Near)
        .init_resource::<SceneStatus>()
        .insert_resource(args)
        .insert_resource(DirectionalLightShadowMap { size: 4096 })
        .insert_resource(people::Routes(Vec::new()))
        .init_resource::<bake::PieceCache>()
        .init_resource::<kit::RegrainedMeshes>()
        .add_observer(kit::regrain)
        .add_plugins((
            DefaultPlugins
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Prototype 2: prefabs, meeples, and scenes".into(),
                        resolution: (1440, 900).into(),
                        ..default()
                    }),
                    ..default()
                }),
            FrameTimeDiagnosticsPlugin::default(),
        ))
        .add_systems(Startup, (setup, lighting::spawn))
        .add_systems(Update, scenes::switch_scene.after(input))
        .add_systems(Update, (lighting::input, lighting::apply).chain())
        .add_systems(Update, (orbit_camera, input, spin, light_gltf_materials, screenshot_and_exit))
        .add_systems(
            Update,
            (show_parts, show_styles, show_variants, show_ground, scenes::show_stage_parts, update_hud).after(input),
        )
        .add_systems(Update, swap_wood.after(input).run_if(in_scene(SceneKind::Prefabs)))
        .add_systems(Update, (people::move_walkers, people::move_carts, people::bob).chain())
        .add_systems(Update, (meeple::zoom_level, meeple::visibility).chain())
        .add_systems(Update, meeple::bob.after(people::move_walkers))
        .add_systems(Update, bake::load);
    effects::plugin(&mut app);
    scenes::meeples::plugin(&mut app);
    scenes::day::plugin(&mut app);
    scenes::families::plugin(&mut app);
    scenes::crowd::plugin(&mut app);
    scenes::deform::plugin(&mut app);
    scenes::block::plugin(&mut app);
    app.run();
}

fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    commands.insert_resource(Wood::new(&assets, &mut meshes, &mut materials));
    commands.insert_resource(MeepleAssets::new(&mut meshes, &mut materials));
    commands.insert_resource(people::load_walk_animations(&assets, &mut graphs));
    let orbit = SceneKind::Prefabs.camera();
    commands.spawn((Camera3d::default(), Msaa::Off, Fxaa::default(), orbit.transform(), orbit));
    commands.spawn((
        Hud,
        Text::new(""),
        TextFont { font_size: 16.0.into(), ..default() },
        Node { position_type: PositionType::Absolute, top: Val::Px(10.0), left: Val::Px(12.0), ..default() },
    ));
}

fn input(
    keys: Res<ButtonInput<KeyCode>>,
    mut view: ResMut<View>,
    mut scene: ResMut<CurrentScene>,
    mut shape: ResMut<CurrentShape>,
    mut time: ResMut<Time<Virtual>>,
) {
    if keys.just_pressed(KeyCode::Tab) {
        let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
        scene.0 = if shift { scene.0.previous() } else { scene.0.next() };
    }
    let staged = matches!(scene.0, SceneKind::Prefabs | SceneKind::House);
    for (key, stage) in [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4].into_iter().zip(Stage::ALL) {
        if staged && keys.just_pressed(key) {
            view.stage = stage;
        }
    }
    if scene.0 == SceneKind::Prefabs {
        if keys.just_pressed(KeyCode::KeyC) {
            view.style = match view.style {
                Style::Kenney => Style::Toy,
                Style::Toy => Style::Kenney,
            };
        }
        if keys.just_pressed(KeyCode::KeyT) {
            view.variant = match view.variant {
                Variant::Town => Variant::Retro,
                Variant::Retro => Variant::Town,
            };
        }
        if keys.just_pressed(KeyCode::KeyK) {
            view.kit = match view.kit {
                BuildingKit::Retro => BuildingKit::Town,
                BuildingKit::Town => BuildingKit::Retro,
            };
        }
    }
    let shaped = matches!(scene.0, SceneKind::Meeples | SceneKind::Day | SceneKind::Roads | SceneKind::Crowd);
    if shaped && keys.just_pressed(KeyCode::KeyV) {
        shape.0 = shape.0.next();
    }
    if keys.just_pressed(KeyCode::Space) {
        if time.is_paused() {
            time.unpause();
        } else {
            time.pause();
        }
        view.set_changed();
    }
}

fn show_parts(view: Res<View>, mut parts: Query<(&Shown, &mut Visibility)>) {
    if view.is_changed() {
        for (shown, mut visibility) in &mut parts {
            *visibility = show(shown.visible(view.kit, view.stage, view.variant));
        }
    }
}

fn show_styles(view: Res<View>, mut tagged: Query<(&StyleTag, &mut Visibility)>) {
    if view.is_changed() {
        for (tag, mut visibility) in &mut tagged {
            *visibility = show(tag.0 == view.style);
        }
    }
}

fn show_variants(view: Res<View>, mut tagged: Query<(&VariantTag, &mut Visibility)>) {
    if view.is_changed() {
        for (tag, mut visibility) in &mut tagged {
            *visibility = show(tag.0 == people::cart_variant(view.kit, view.variant));
        }
    }
}

fn show_ground(view: Res<View>, mut tagged: Query<(&KitTag, &mut Visibility)>) {
    if view.is_changed() {
        for (tag, mut visibility) in &mut tagged {
            *visibility = show(tag.0 == view.kit);
        }
    }
}

/// Cart loads in the `prefabs` scene exist once, so their logs and planks change material with the kit.
fn swap_wood(view: Res<View>, wood: Res<Wood>, mut pieces: Query<(&Piece, &mut MeshMaterial3d<StandardMaterial>)>) {
    if view.is_changed() {
        for (piece, mut material) in &mut pieces {
            material.0 = wood.material(*piece, view.kit);
        }
    }
}

fn update_hud(
    view: Res<View>,
    scene: Res<CurrentScene>,
    shape: Res<CurrentShape>,
    status: Res<SceneStatus>,
    time: Res<Time<Virtual>>,
    mut hud: Query<&mut Text, With<Hud>>,
) {
    if view.is_changed() || scene.is_changed() || shape.is_changed() || status.is_changed() {
        for mut text in &mut hud {
            text.0 = hud_text(scene.0, &view, shape.0, &status.0, time.is_paused());
        }
    }
}

/// The Retro Fantasy Kit GLB files mark every material `KHR_materials_unlit`, so the sun, shadows, and
/// lighting presets do not affect them. This makes them lit, and non-metallic (the glTF default is
/// fully metallic when a material has no metallic factor).
fn light_gltf_materials(mut events: MessageReader<AssetEvent<StandardMaterial>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    for event in events.read() {
        let AssetEvent::Added { id } = event else { continue };
        if !materials.get(*id).is_some_and(|m| m.unlit) {
            continue;
        }
        if let Some(mut material) = materials.get_mut(*id) {
            material.unlit = false;
            material.metallic = 0.0;
            material.perceptual_roughness = 0.9;
            material.reflectance = 0.2;
        }
    }
}

fn spin(time: Res<Time>, mut parts: Query<(&Spin, &mut Transform)>) {
    for (spin, mut transform) in &mut parts {
        transform.rotate_around(spin.pivot, Quat::from_axis_angle(*spin.axis, spin.speed * time.delta_secs()));
    }
}

/// `--catalog retro:roof,roof-side;town:windmill` lays out models in rows, one row for each `;` group.
pub fn spawn_catalog(ctx: &mut scenes::Ctx, root: Entity, list: &str) {
    let mut legend = String::new();
    for (row, group) in list.split(';').enumerate() {
        let (pack, names) = group.split_once(':').unwrap();
        let pack = match pack {
            "retro" => Pack::Retro,
            "town" => Pack::Town,
            "survival" => Pack::Survival,
            "furniture" => Pack::Furniture,
            "characters" => Pack::Characters,
            "avramania" => Pack::Avramania,
            other => panic!("unknown pack {other}"),
        };
        legend.push_str(&format!("row {row}: "));
        for (col, name) in names.split(',').enumerate() {
            ctx.commands.spawn((
                pack.scene(&ctx.assets, name),
                Transform::from_xyz(col as f32 * 1.8 - 6.0, 0.0, row as f32 * 2.0 - 4.0).with_scale(Vec3::splat(pack.scale())),
                ChildOf(root),
            ));
            legend.push_str(&format!("{col}={name} "));
        }
        legend.push('\n');
    }
    ctx.commands.spawn((
        Text::new(legend),
        TextFont { font_size: 14.0.into(), ..default() },
        Node { position_type: PositionType::Absolute, bottom: Val::Px(40.0), left: Val::Px(12.0), ..default() },
        ChildOf(root),
    ));
}

fn screenshot_and_exit(mut commands: Commands, args: Res<Args>, mut frame: Local<u32>, mut exit: MessageWriter<AppExit>) {
    let Some(path) = &args.screenshot else { return };
    *frame += 1;
    if *frame == 150 {
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path.clone()));
    }
    if *frame == 220 {
        exit.write(AppExit::Success);
    }
}
