mod camera;
mod geom;
mod materials;
mod mesh;
mod outline;
mod scene;
mod settings;
#[cfg(test)]
mod tests;
mod ui;

use std::f32::consts::FRAC_PI_2;
use std::time::Duration;

use bevy::camera::{CameraProjection, Exposure, Hdr};
use bevy::core_pipeline::prepass::{DepthPrepass, NormalPrepass};
use bevy::light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster};
use bevy::prelude::*;
use bevy::render::view::Tonemapping;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{PrimaryWindow, RequestRedraw};
use bevy::winit::{UpdateMode, WinitSettings};
use bevy_egui::{EguiPlugin, EguiPrimaryContextPass};

use camera::Orbit;
use geom::house::View;
use materials::{MaterialsPlugin, PlainMaterial, plain};
use outline::{OutlinePlugin, OutlineUniform};
use scene::Built;
use settings::Settings;
use ui::{EguiPointer, Frames};

#[derive(Resource)]
pub struct Args {
    screenshot: Option<String>,
    pub hide_gui: bool,
    cam: Option<Vec3>,
    view: Option<View>,
    defaults: bool,
    size: (u32, u32),
    wait: f32,
}

impl Args {
    fn parse() -> Self {
        let mut args = Args { screenshot: None, hide_gui: false, cam: None, view: None, defaults: false, size: (1440, 900), wait: 6.0 };
        let mut it = std::env::args().skip(1);
        while let Some(flag) = it.next() {
            let mut value = || it.next().unwrap_or_else(|| panic!("{flag} needs a value"));
            match flag.as_str() {
                "--screenshot" => args.screenshot = Some(value()),
                "--hide-gui" => args.hide_gui = true,
                "--defaults" => args.defaults = true,
                "--wait" => args.wait = value().parse().unwrap(),
                "--view" => {
                    let name = value();
                    args.view = Some(View::parse(&name).unwrap_or_else(|| panic!("unknown view {name}")));
                }
                "--cam" => {
                    let v: Vec<f32> = value().split(',').map(|s| s.parse().unwrap()).collect();
                    args.cam = Some(Vec3::new(v[0], v[1], v[2]));
                }
                "--size" => {
                    let v: Vec<u32> = value().split('x').map(|s| s.parse().unwrap()).collect();
                    args.size = (v[0], v[1]);
                }
                other => panic!("unknown argument {other}"),
            }
        }
        args
    }
}

const BACKGROUND: Color = Color::srgb(0xb8 as f32 / 255.0, 0xc4 as f32 / 255.0, 0xcf as f32 / 255.0);

fn main() {
    let args = Args::parse();
    let mut settings = if args.defaults { Settings::default() } else { Settings::load().unwrap_or_default() };
    if let Some(view) = args.view {
        settings.view = view;
    }
    let winit = if args.screenshot.is_some() { WinitSettings::continuous() } else { WinitSettings::desktop_app() };
    let window = Window { title: "House (Bevy)".into(), resolution: args.size.into(), ..default() };
    App::new()
        .insert_resource(winit)
        .insert_resource(ClearColor(BACKGROUND))
        .insert_resource(GlobalAmbientLight { brightness: 0.0, ..default() })
        .insert_resource(DirectionalLightShadowMap { size: 2048 })
        .insert_resource(settings)
        .insert_resource(args)
        .init_resource::<Built>()
        .init_resource::<EguiPointer>()
        .init_resource::<Frames>()
        .add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: Some(window), ..default() }))
        .add_plugins((EguiPlugin::default(), MaterialsPlugin, OutlinePlugin))
        .add_systems(Startup, setup)
        .add_systems(EguiPrimaryContextPass, ui::panel)
        .add_systems(Update, (camera::orbit, apply_view, scene::rebuild, scene::update_materials, update_outline, draw_grid, redraw, screenshot_and_exit).chain())
        .add_systems(Last, |mut frames: ResMut<Frames>| frames.0 += 1)
        .run();
}

fn setup(mut commands: Commands, args: Res<Args>, settings: Res<Settings>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<PlainMaterial>>, mut gizmos: ResMut<GizmoConfigStore>) {
    let (position, target) = settings.view.camera();
    let orbit = Orbit::new(args.cam.unwrap_or(position), target);
    commands.spawn((
        Camera3d::default(),
        Hdr,
        Msaa::Off,
        Tonemapping::AcesFitted,
        // three.js multiplies by 1 / 0.6 before its ACES curve; Bevy's exposure is 1 / (1.2 * 2^ev100).
        Exposure { ev100: -1.0 },
        Projection::Perspective(PerspectiveProjection { fov: 35f32.to_radians(), near: 0.05, ..default() }),
        DepthPrepass,
        NormalPrepass,
        OutlineUniform::default(),
        orbit.transform(),
        orbit,
    ));
    commands.spawn((
        DirectionalLight { color: Color::srgb_u8(0xff, 0xf0, 0xdc), illuminance: 2.4, shadow_maps_enabled: true, ..default() },
        Transform::from_xyz(3.0, 5.0, 2.0).looking_at(Vec3::ZERO, Vec3::Y),
        CascadeShadowConfigBuilder { num_cascades: 1, maximum_distance: 30.0, ..default() }.build(),
    ));
    commands.spawn((Mesh3d(meshes.add(Plane3d::default().mesh().size(30.0, 30.0))), MeshMaterial3d(materials.add(plain(BACKGROUND, 1.0))), NotShadowCaster));
    gizmos.config_mut::<DefaultGizmoConfigGroup>().0.line.width = 1.0;
}

fn apply_view(settings: Res<Settings>, mut last: Local<Option<View>>, mut cameras: Query<(&mut Orbit, &mut Transform)>) {
    if *last == Some(settings.view) {
        return;
    }
    let first = last.is_none();
    *last = Some(settings.view);
    if first {
        return;
    }
    let (position, target) = settings.view.camera();
    for (mut orbit, mut transform) in &mut cameras {
        *orbit = Orbit::new(position, target);
        *transform = orbit.transform();
    }
}

fn update_outline(settings: Res<Settings>, time: Res<Time>, windows: Query<&Window, With<PrimaryWindow>>, mut cameras: Query<(&Transform, &Projection, &mut OutlineUniform)>) {
    let Ok(window) = windows.single() else { return };
    let aspect = window.physical_width() as f32 / window.physical_height().max(1) as f32;
    for (transform, projection, mut uniform) in &mut cameras {
        let Projection::Perspective(p) = projection else { continue };
        let clip_from_view = PerspectiveProjection { aspect_ratio: aspect, ..p.clone() }.get_clip_from_view();
        let world_from_clip = transform.to_matrix() * clip_from_view.inverse();
        *uniform = OutlineUniform::new(&settings, world_from_clip, p.near, window.scale_factor(), time.elapsed_secs());
    }
}

fn draw_grid(mut gizmos: Gizmos) {
    let isometry = Isometry3d::new(Vec3::new(0.0, 0.003, 0.0), Quat::from_rotation_x(FRAC_PI_2));
    gizmos.grid(isometry, UVec2::splat(60), Vec2::splat(0.5), Color::srgb_u8(0xa3, 0xaf, 0xbb));
}

/// The app draws only on input or change. After a rebuild it keeps drawing for a few seconds, until the new
/// shaders are compiled; with boil on, it draws at the boil rate.
fn redraw(settings: Res<Settings>, built: Res<Built>, args: Res<Args>, time: Res<Time<Real>>, mut until: Local<f32>, mut winit: ResMut<WinitSettings>, mut requests: MessageWriter<RequestRedraw>) {
    if args.screenshot.is_some() {
        return;
    }
    if built.rebuilt {
        *until = time.elapsed_secs() + 5.0;
    }
    if time.elapsed_secs() < *until {
        requests.write(RequestRedraw);
    }
    let wait = if settings.outline.boil { Duration::from_secs_f32(1.0 / settings.outline.boil_fps) } else { Duration::from_secs(5) };
    let mode = UpdateMode::reactive(wait);
    if winit.focused_mode != mode {
        winit.focused_mode = mode;
    }
}

fn screenshot_and_exit(mut commands: Commands, args: Res<Args>, time: Res<Time<Real>>, mut state: Local<u8>, mut exit: MessageWriter<AppExit>) {
    let Some(path) = &args.screenshot else { return };
    let t = time.elapsed_secs();
    if *state == 0 && t > args.wait {
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path.clone()));
        *state = 1;
    }
    if *state == 1 && t > args.wait + 1.5 {
        exit.write(AppExit::Success);
        *state = 2;
    }
}
