//! Lighting experiments: presets, sun direction, ambient light, tone mapping, exposure, SSAO, and fog.

use bevy::pbr::{DistanceFog, FogFalloff, ScreenSpaceAmbientOcclusion};
use bevy::prelude::*;
use bevy::render::view::{ColorGrading, Tonemapping};

pub struct Preset {
    name: &'static str,
    sun: &'static str,
    sun_lux: f32,
    /// Degrees above the horizon.
    elevation: f32,
    /// Degrees around the vertical axis.
    azimuth: f32,
    ambient: &'static str,
    ambient_brightness: f32,
    sky: &'static str,
    saturation: f32,
    temperature: f32,
}

pub const PRESETS: [Preset; 6] = [
    Preset {
        name: "noon",
        sun: "#fff6ea",
        sun_lux: 9000.0,
        elevation: 60.0,
        azimuth: 40.0,
        ambient: "#d6e4ff",
        ambient_brightness: 600.0,
        sky: "#b8d6e6",
        saturation: 1.0,
        temperature: 0.0,
    },
    Preset {
        name: "morning",
        sun: "#ffe0bd",
        sun_lux: 7000.0,
        elevation: 25.0,
        azimuth: 110.0,
        ambient: "#d0dcff",
        ambient_brightness: 550.0,
        sky: "#cfe3ee",
        saturation: 1.05,
        temperature: 0.05,
    },
    Preset {
        name: "golden hour (Townscaper-like)",
        sun: "#ffbf96",
        sun_lux: 10000.0,
        elevation: 20.0,
        azimuth: 75.0,
        ambient: "#86aedb",
        ambient_brightness: 800.0,
        sky: "#3f6f78",
        saturation: 1.15,
        temperature: 0.1,
    },
    Preset {
        name: "overcast",
        sun: "#eef2f7",
        sun_lux: 2500.0,
        elevation: 70.0,
        azimuth: 20.0,
        ambient: "#e8eef6",
        ambient_brightness: 1600.0,
        sky: "#c8d2da",
        saturation: 0.9,
        temperature: -0.05,
    },
    Preset {
        name: "dusk",
        sun: "#ff9a6a",
        sun_lux: 7000.0,
        elevation: 8.0,
        azimuth: 95.0,
        ambient: "#6f84c2",
        ambient_brightness: 900.0,
        sky: "#5f6f9e",
        saturation: 1.1,
        temperature: 0.15,
    },
    Preset {
        name: "night",
        sun: "#9fb4ff",
        sun_lux: 900.0,
        elevation: 35.0,
        azimuth: 200.0,
        ambient: "#3a4a80",
        ambient_brightness: 250.0,
        sky: "#1c2440",
        saturation: 0.8,
        temperature: -0.1,
    },
];

const TONEMAPPERS: [(Tonemapping, &str); 5] = [
    (Tonemapping::TonyMcMapface, "TonyMcMapface"),
    (Tonemapping::AgX, "AgX"),
    (Tonemapping::AcesFitted, "ACES"),
    (Tonemapping::Reinhard, "Reinhard"),
    (Tonemapping::None, "none"),
];

#[derive(Resource)]
pub struct Lighting {
    pub preset: usize,
    pub azimuth: f32,
    pub elevation: f32,
    pub exposure: f32,
    pub ssao: bool,
    pub fog: bool,
    pub tonemapper: usize,
}

impl Lighting {
    pub fn new(preset: usize) -> Self {
        let p = &PRESETS[preset];
        Lighting { preset, azimuth: p.azimuth, elevation: p.elevation, exposure: 0.0, ssao: true, fog: true, tonemapper: 0 }
    }

    fn summary(&self) -> String {
        format!(
            "Lighting (L): {}   Sun (arrows): {:.0} deg around, {:.0} deg up   Exposure ([ ]): {:+.1}   SSAO (O): {}   Fog (F): {}   Tonemapping (M): {}",
            PRESETS[self.preset].name,
            self.azimuth,
            self.elevation,
            self.exposure,
            if self.ssao { "on" } else { "off" },
            if self.fog { "on" } else { "off" },
            TONEMAPPERS[self.tonemapper].1,
        )
    }
}

#[derive(Component)]
pub struct LightingHud;

#[derive(Component)]
pub struct Sun;

pub fn spawn(mut commands: Commands, lighting: Res<Lighting>) {
    commands.spawn((Sun, DirectionalLight { shadow_maps_enabled: true, ..default() }, Transform::default()));
    commands.spawn((
        LightingHud,
        Text::new(lighting.summary()),
        TextFont { font_size: 16.0.into(), ..default() },
        Node { position_type: PositionType::Absolute, bottom: Val::Px(10.0), left: Val::Px(12.0), ..default() },
    ));
}

pub fn input(keys: Res<ButtonInput<KeyCode>>, time: Res<Time>, mut lighting: ResMut<Lighting>) {
    let dt = time.delta_secs();
    if keys.just_pressed(KeyCode::KeyL) {
        *lighting = Lighting { tonemapper: lighting.tonemapper, ssao: lighting.ssao, fog: lighting.fog, ..Lighting::new((lighting.preset + 1) % PRESETS.len()) };
    }
    if keys.pressed(KeyCode::ArrowLeft) {
        lighting.azimuth = (lighting.azimuth - 60.0 * dt).rem_euclid(360.0);
    }
    if keys.pressed(KeyCode::ArrowRight) {
        lighting.azimuth = (lighting.azimuth + 60.0 * dt).rem_euclid(360.0);
    }
    if keys.pressed(KeyCode::ArrowUp) {
        lighting.elevation = (lighting.elevation + 30.0 * dt).min(89.0);
    }
    if keys.pressed(KeyCode::ArrowDown) {
        lighting.elevation = (lighting.elevation - 30.0 * dt).max(1.0);
    }
    if keys.just_pressed(KeyCode::BracketLeft) {
        lighting.exposure -= 0.25;
    }
    if keys.just_pressed(KeyCode::BracketRight) {
        lighting.exposure += 0.25;
    }
    if keys.just_pressed(KeyCode::KeyO) {
        lighting.ssao = !lighting.ssao;
    }
    if keys.just_pressed(KeyCode::KeyF) {
        lighting.fog = !lighting.fog;
    }
    if keys.just_pressed(KeyCode::KeyM) {
        lighting.tonemapper = (lighting.tonemapper + 1) % TONEMAPPERS.len();
    }
}

fn color(hex: &str) -> Color {
    Srgba::hex(hex).unwrap().into()
}

pub fn apply(
    mut commands: Commands,
    lighting: Res<Lighting>,
    mut sun: Query<(&mut DirectionalLight, &mut Transform), With<Sun>>,
    cameras: Query<Entity, With<Camera3d>>,
    mut hud: Query<&mut Text, With<LightingHud>>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut clear: ResMut<ClearColor>,
) {
    if !lighting.is_changed() {
        return;
    }
    let p = &PRESETS[lighting.preset];
    let (az, el) = (lighting.azimuth.to_radians(), lighting.elevation.to_radians());
    let to_sun = Vec3::new(el.cos() * az.sin(), el.sin(), el.cos() * az.cos());
    for (mut light, mut transform) in &mut sun {
        light.color = color(p.sun);
        light.illuminance = p.sun_lux;
        *transform = Transform::from_translation(to_sun * 30.0).looking_at(Vec3::ZERO, Vec3::Y);
    }
    ambient.color = color(p.ambient);
    ambient.brightness = p.ambient_brightness;
    clear.0 = color(p.sky);

    for camera in &cameras {
        let mut grading = ColorGrading::default();
        grading.global.exposure = lighting.exposure;
        grading.global.post_saturation = p.saturation;
        grading.global.temperature = p.temperature;
        let mut entity = commands.entity(camera);
        entity.insert((grading, TONEMAPPERS[lighting.tonemapper].0));
        if lighting.ssao {
            entity.insert(ScreenSpaceAmbientOcclusion::default());
        } else {
            entity.remove::<ScreenSpaceAmbientOcclusion>();
        }
        if lighting.fog {
            entity.insert(DistanceFog {
                color: color(p.sky).with_alpha(0.35),
                directional_light_color: color(p.sun).with_alpha(0.2),
                directional_light_exponent: 20.0,
                falloff: FogFalloff::Linear { start: 25.0, end: 90.0 },
            });
        } else {
            entity.remove::<DistanceFog>();
        }
    }
    for mut text in &mut hud {
        text.0 = lighting.summary();
    }
}
