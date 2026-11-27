#![allow(clippy::too_many_arguments)]

mod bake;
mod camera;
mod cases;
mod grid;
mod library;
mod lighting;
mod render;
mod roofs;
mod scenes;
#[cfg(test)]
mod tests;

use bevy::anti_alias::fxaa::Fxaa;
use bevy::light::{DirectionalLightShadowMap, NotShadowCaster};
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

use camera::orbit_camera;
use library::Pieces;
pub use scenes::{SceneKind, Scenes};

#[derive(Resource)]
struct Args {
    screenshot: Option<String>,
    yaw: Option<f32>,
    pitch: Option<f32>,
    distance: Option<f32>,
    focus: Option<Vec3>,
    lighting: usize,
    scene: SceneKind,
    demo: bool,
}

impl Args {
    fn parse() -> Self {
        let mut args = Args { screenshot: None, yaw: None, pitch: None, distance: None, focus: None, lighting: 0, scene: SceneKind::Catalog, demo: false };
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
                "--scene" => {
                    args.scene = match value().as_str() {
                        "catalog" => SceneKind::Catalog,
                        "sandbox" => SceneKind::Sandbox,
                        other => panic!("--scene must be catalog or sandbox, not {other}"),
                    }
                }
                "--demo" => args.demo = true,
                other => panic!("unknown argument {other}"),
            }
        }
        args
    }
}

#[derive(Component)]
struct Hud;

const CONTROLS: &str = "Tab: catalog or sandbox   Left drag / Q E: rotate   Right drag / WASD: pan   Scroll: zoom";

fn main() {
    let args = Args::parse();
    App::new()
        .insert_resource(lighting::Lighting::new(args.lighting))
        .insert_resource(DirectionalLightShadowMap { size: 4096 })
        .insert_resource(Scenes::new(args.scene, args.demo))
        .insert_resource(args)
        .init_resource::<Pieces>()
        .init_resource::<bake::PieceCache>()
        .init_resource::<render::Cells>()
        .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()).set(WindowPlugin {
            primary_window: Some(Window { title: "Prototype 4: grid build".into(), resolution: (1440, 900).into(), ..default() }),
            ..default()
        }))
        .add_systems(Startup, (setup, lighting::spawn))
        .add_systems(Update, (lighting::input, lighting::apply).chain())
        .add_systems(
            Update,
            (library::reload, orbit_camera, scenes::switch, scenes::edit, render::build, scenes::extras, scenes::place_labels, scenes::lines, hud, screenshot_and_exit).chain(),
        )
        .add_systems(Update, bake::load)
        .run();
}

fn setup(mut commands: Commands, args: Res<Args>, assets: Res<AssetServer>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    commands.insert_resource(render::Materials::new(&assets));
    let mut orbit = args.scene.camera();
    orbit.focus = args.focus.unwrap_or(orbit.focus);
    orbit.yaw = args.yaw.map(f32::to_radians).unwrap_or(orbit.yaw);
    orbit.pitch = args.pitch.map(f32::to_radians).unwrap_or(orbit.pitch);
    orbit.distance = args.distance.unwrap_or(orbit.distance);
    commands.spawn((Camera3d::default(), Msaa::Off, Fxaa::default(), orbit.transform(), orbit));
    let grass = materials.add(StandardMaterial { base_color: Srgba::hex("#7cb86a").unwrap().into(), perceptual_roughness: 1.0, reflectance: 0.1, ..default() });
    commands.spawn((Mesh3d(meshes.add(Plane3d::default().mesh().size(80.0, 80.0))), MeshMaterial3d(grass), NotShadowCaster));
    commands.spawn((
        Hud,
        Text::new(""),
        TextFont { font_size: 16.0.into(), ..default() },
        Node { position_type: PositionType::Absolute, top: Val::Px(10.0), left: Val::Px(12.0), ..default() },
    ));
}

fn hud(scenes: Res<Scenes>, pieces: Res<Pieces>, mut text: Query<&mut Text, With<Hud>>) {
    if !scenes.is_changed() && !pieces.is_changed() {
        return;
    }
    let scene = match scenes.active {
        SceneKind::Catalog => "Catalog: each slot alone (red dots: filled corners of the standard cell), then patterns. Edit assets/library.ron; it reloads.".to_string(),
        SceneKind::Sandbox => format!(
            "Sandbox: click a point to fill it, right click to empty it.   1-5: type   G: family   X: clear   Current: {}   {} points filled",
            scenes::key_name(scenes.key),
            scenes.sandbox.filled(),
        ),
    };
    for mut text in &mut text {
        text.0 = format!("{CONTROLS}\n{scene}\n{}", pieces.status);
    }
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
