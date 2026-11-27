#![allow(clippy::too_many_arguments)]

mod bake;
mod camera;
mod geom;
mod kit;
mod lighting;
mod pieces;
mod placement;
mod render;
mod rng;
mod roads;
mod sandbox;
#[cfg(test)]
mod tests;
mod tools;
mod units;

use bevy::anti_alias::fxaa::Fxaa;
use bevy::light::DirectionalLightShadowMap;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

use camera::{orbit_camera, CameraLock, OrbitCamera};
use rng::Lcg;
use sandbox::Sandbox;
use tools::{Tool, Tools};

#[derive(Resource)]
struct Args {
    screenshot: Option<String>,
    yaw: f32,
    pitch: f32,
    distance: f32,
    focus: Vec3,
    lighting: usize,
    seed: u64,
    wfc: bool,
    empty: bool,
    demo: bool,
}

impl Args {
    fn parse() -> Self {
        let mut args = Args {
            screenshot: None,
            yaw: 20.0,
            pitch: 50.0,
            distance: 30.0,
            focus: Vec3::new(0.0, 0.5, 0.0),
            lighting: 0,
            seed: 1,
            wfc: true,
            empty: false,
            demo: false,
        };
        let mut it = std::env::args().skip(1);
        while let Some(flag) = it.next() {
            let mut value = || it.next().unwrap_or_else(|| panic!("{flag} needs a value"));
            match flag.as_str() {
                "--screenshot" => args.screenshot = Some(value()),
                "--yaw" => args.yaw = value().parse().unwrap(),
                "--pitch" => args.pitch = value().parse().unwrap(),
                "--distance" => args.distance = value().parse().unwrap(),
                "--focus" => {
                    let v: Vec<f32> = value().split(',').map(|s| s.parse().unwrap()).collect();
                    args.focus = Vec3::new(v[0], v[1], v[2]);
                }
                "--lighting" => args.lighting = value().parse::<usize>().unwrap() % lighting::PRESETS.len(),
                "--seed" => args.seed = value().parse().unwrap(),
                "--pieces" => {
                    args.wfc = match value().as_str() {
                        "table" => false,
                        "wfc" => true,
                        other => panic!("--pieces must be table or wfc, not {other}"),
                    }
                }
                "--empty" => args.empty = true,
                "--demo" => args.demo = true,
                other => panic!("unknown argument {other}"),
            }
        }
        args
    }
}

#[derive(Component)]
struct Hud;

const CONTROLS: &str = "1 2 3 4: tool   Left drag / Q E: rotate   Right drag / WASD: pan   Scroll: zoom   C: lookup table or WFC   N: new WFC seed";

fn main() {
    let args = Args::parse();
    let roads = if args.empty { roads::Network::default() } else { roads::start() };
    let mut sandbox = Sandbox::new(roads, args.wfc, args.seed);
    if args.demo {
        demo(&mut sandbox);
    }
    App::new()
        .insert_resource(lighting::Lighting::new(args.lighting))
        .insert_resource(DirectionalLightShadowMap { size: 4096 })
        .insert_resource(sandbox)
        .insert_resource(args)
        .init_resource::<Tools>()
        .init_resource::<CameraLock>()
        .init_resource::<bake::PieceCache>()
        .init_resource::<render::Roots>()
        .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()).set(WindowPlugin {
            primary_window: Some(Window { title: "Prototype 3: free building".into(), resolution: (1440, 900).into(), ..default() }),
            ..default()
        }))
        .add_systems(Startup, (setup, lighting::spawn, render::setup))
        .add_systems(Update, (lighting::input, lighting::apply).chain())
        .add_systems(Update, (orbit_camera, tools::input, render::units, render::roads, render::previews, hud, screenshot_and_exit).chain())
        .add_systems(Update, bake::load)
        .run();
}

fn setup(mut commands: Commands, args: Res<Args>) {
    let orbit = OrbitCamera { focus: args.focus, yaw: args.yaw.to_radians(), pitch: args.pitch.to_radians(), distance: args.distance };
    commands.spawn((Camera3d::default(), Msaa::Off, Fxaa::default(), orbit.transform(), orbit));
    commands.spawn((
        Hud,
        Text::new(""),
        TextFont { font_size: 16.0.into(), ..default() },
        Node { position_type: PositionType::Absolute, top: Val::Px(10.0), left: Val::Px(12.0), ..default() },
    ));
}

fn hud(tools: Res<Tools>, sandbox: Res<Sandbox>, mut text: Query<&mut Text, With<Hud>>) {
    if !tools.is_changed() {
        return;
    }
    let menu: Vec<String> = Tool::ALL
        .iter()
        .enumerate()
        .map(|(k, &t)| if t == tools.tool { format!("[{} {}]", k + 1, t.name()) } else { format!("{} {}", k + 1, t.name()) })
        .collect();
    let pieces = if sandbox.wfc { format!("WFC, seed {}", sandbox.seed) } else { "lookup table".into() };
    let counts = format!("{} house units, {} road segments", sandbox.town.ids().count(), sandbox.roads.edges().count());
    for mut text in &mut text {
        text.0 = format!("{CONTROLS}\n{}   Pieces: {pieces}   {counts}\n{}\n{}", menu.join("   "), tools.tool.help(), tools.status);
    }
}

/// A crossing road, and rows of houses with gaps along all roads.
fn demo(sandbox: &mut Sandbox) {
    sandbox.roads.add_road(&[Vec2::new(-3.0, -16.0), Vec2::new(-1.0, -6.0), Vec2::new(2.0, 8.0), Vec2::new(0.0, 18.0)]);
    let mut rng = Lcg(sandbox.seed);
    let curves: Vec<Vec<Vec2>> = sandbox.roads.edges().map(|(_, e)| e.curve.clone()).collect();
    for curve in curves {
        for sign in [1.0, -1.0] {
            let mut along = 0.0;
            for k in 1..curve.len() {
                along += curve[k].distance(curve[k - 1]);
                if along < 1.0 {
                    continue;
                }
                along = 0.0;
                if rng.next() < 0.12 {
                    continue;
                }
                let tangent = (curve[k] - curve[k - 1]).normalize_or(Vec2::X);
                let p = curve[k] + Vec2::new(-tangent.y, tangent.x) * sign * (roads::HALF + 0.5);
                let preview = placement::preview(p, 0.0, &sandbox.town, &sandbox.roads);
                if preview.problem.is_none() && preview.road {
                    sandbox.town.add(units::Unit { quad: preview.quad, height: 1 + rng.below(3) as u8 });
                }
            }
        }
    }
    sandbox.resolve_all();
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
