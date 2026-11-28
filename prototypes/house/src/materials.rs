use bevy::math::DVec2;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

use crate::geom::wall::{EdgeKind, panel_edges};
use crate::settings::{Settings, linear};

pub type WoodMaterial = ExtendedMaterial<StandardMaterial, WoodExt>;
pub type PlasterMaterial = ExtendedMaterial<StandardMaterial, PlasterExt>;
pub type TileMaterial = ExtendedMaterial<StandardMaterial, TileExt>;
pub type PlainMaterial = ExtendedMaterial<StandardMaterial, PlainExt>;

pub struct MaterialsPlugin;

impl Plugin for MaterialsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MaterialPlugin::<WoodMaterial>::default(),
            MaterialPlugin::<PlasterMaterial>::default(),
            MaterialPlugin::<TileMaterial>::default(),
            MaterialPlugin::<PlainMaterial>::default(),
        ));
    }
}

#[derive(Clone, Copy, Debug, Default, ShaderType, Reflect)]
pub struct WoodShared {
    base: Vec3,
    scale: f32,
    light: Vec3,
    stretch: f32,
    dark: Vec3,
    light_amount: f32,
    dark_amount: f32,
    softness: f32,
    warp: f32,
    seed: f32,
    strength: f32,
    grain_on: f32,
    grain_strength: f32,
    grain_density: f32,
    grain_color: Vec3,
    grain_length: f32,
    grain_cell: Vec2,
    grain_width: f32,
    grain_taper: f32,
    grain_bend: f32,
    grain_angle: f32,
    grain_softness: f32,
    grain_seed: f32,
    plank_seam_color: Vec3,
    plank_width: f32,
    plank_seam: f32,
    plank_variation: f32,
    plank_edge_light: f32,
    plank_edge_dark: f32,
    plank_edge_size: f32,
    plank_curve: f32,
    plank_warp: f32,
}

impl WoodShared {
    pub fn new(s: &Settings) -> Self {
        let (w, g, r) = (&s.wood, &s.grain, &s.roof);
        WoodShared {
            base: linear(w.base),
            scale: w.scale,
            light: linear(w.light),
            stretch: w.stretch,
            dark: linear(w.dark),
            light_amount: w.light_amount,
            dark_amount: w.dark_amount,
            softness: w.softness,
            warp: w.warp,
            seed: w.seed,
            strength: w.strength,
            grain_on: if g.on { 1.0 } else { 0.0 },
            grain_strength: g.strength,
            grain_density: g.density,
            grain_color: linear(g.color),
            grain_length: g.length,
            grain_cell: Vec2::new(g.cell_length, g.cell_width),
            grain_width: g.width,
            grain_taper: g.taper,
            grain_bend: g.bend,
            grain_angle: g.angle,
            grain_softness: g.softness,
            grain_seed: g.seed,
            plank_seam_color: linear(r.seam_color),
            plank_width: r.plank_width,
            plank_seam: r.seam,
            plank_variation: r.variation,
            plank_edge_light: r.edge_light,
            plank_edge_dark: r.edge_dark,
            plank_edge_size: r.edge_size,
            plank_curve: r.curve,
            plank_warp: r.warp,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, ShaderType, Reflect)]
pub struct WoodOwn {
    pub offset: Vec3,
    pub plank_on: f32,
    pub beam_half: Vec2,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct WoodExt {
    #[uniform(100)]
    pub shared: WoodShared,
    #[uniform(101)]
    pub own: WoodOwn,
}

impl MaterialExtension for WoodExt {
    fn fragment_shader() -> ShaderRef {
        "shaders/wood.wesl".into()
    }
}

#[derive(Clone, Copy, Debug, Default, ShaderType, Reflect)]
pub struct PlasterShared {
    base: Vec3,
    strength: f32,
    light: Vec3,
    scale: f32,
    dark: Vec3,
    light_amount: f32,
    edge_color: Vec3,
    dark_amount: f32,
    softness: f32,
    warp: f32,
    streak: f32,
    streak_scale: f32,
    streak_stretch: f32,
    edge: f32,
    edge_size: f32,
    edge_bottom: f32,
    seed: f32,
}

impl PlasterShared {
    pub fn new(s: &Settings) -> Self {
        let p = &s.plaster;
        PlasterShared {
            base: linear(p.base),
            strength: p.strength,
            light: linear(p.light),
            scale: p.scale,
            dark: linear(p.dark),
            light_amount: p.light_amount,
            edge_color: linear(p.edge_color),
            dark_amount: p.dark_amount,
            softness: p.softness,
            warp: p.warp,
            streak: p.streak,
            streak_scale: p.streak_scale,
            streak_stretch: p.streak_stretch,
            edge: p.edge,
            edge_size: p.edge_size,
            edge_bottom: p.edge_bottom,
            seed: p.seed,
        }
    }
}

/// The panel edges as lines: the distance of p to edge i is `dot(p, edges[i].xy) + edges[i].z`; `w` is
/// the edge type (0 bottom, 1 top, 2 side, -1 unused).
#[derive(Clone, Copy, Debug, Default, ShaderType, Reflect)]
pub struct PlasterOwn {
    pub edges: [Vec4; 6],
    pub offset: Vec2,
}

impl PlasterOwn {
    pub fn new(poly: &[DVec2], seed: f64) -> Self {
        let mut edges = [Vec4::new(0.0, 0.0, 0.0, -1.0); 6];
        for (slot, e) in edges.iter_mut().zip(panel_edges(poly)) {
            let kind = match e.kind {
                EdgeKind::Bottom => 0.0,
                EdgeKind::Top => 1.0,
                EdgeKind::Side => 2.0,
            };
            *slot = Vec4::new(e.inward.x as f32, e.inward.y as f32, -e.a.dot(e.inward) as f32, kind);
        }
        PlasterOwn { edges, offset: Vec2::new((seed * 3.71) as f32, (seed * 1.93) as f32) }
    }
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct PlasterExt {
    #[uniform(100)]
    pub shared: PlasterShared,
    #[uniform(101)]
    pub own: PlasterOwn,
}

impl MaterialExtension for PlasterExt {
    fn fragment_shader() -> ShaderRef {
        "shaders/plaster.wesl".into()
    }
}

#[derive(Clone, Copy, Debug, Default, ShaderType, Reflect)]
pub struct TileShared {
    color: Vec3,
    radius: f32,
    gap_color: Vec3,
    edge_dark: f32,
    line_color: Vec3,
    bevel: f32,
    size: Vec2,
    bevel_strength: f32,
    tilt: f32,
    shadow_offset: f32,
    shadow_softness: f32,
    shadow_strength: f32,
    taper: f32,
    side_jitter: f32,
    seed: f32,
    noise: f32,
    noise_scale: f32,
    exposure: f32,
    gap: f32,
    color_var: f32,
    tilt_var: f32,
    row_wave: f32,
    curve: f32,
    hue_var: f32,
    lines: f32,
    line_width: f32,
    line_wobble: f32,
    line_scale: f32,
    width_var: f32,
    line_strength: f32,
    gradient: f32,
}

impl TileShared {
    pub fn new(s: &Settings, scale_factor: f32) -> Self {
        let t = &s.tile;
        TileShared {
            color: linear(t.color),
            radius: t.radius,
            gap_color: linear(t.gap_color),
            edge_dark: t.edge_dark,
            line_color: linear(s.outline.color),
            bevel: t.bevel,
            size: Vec2::new(t.width, t.height),
            bevel_strength: t.bevel_strength,
            tilt: t.tilt,
            shadow_offset: t.shadow_offset,
            shadow_softness: t.shadow_softness,
            shadow_strength: t.shadow_strength,
            taper: t.taper,
            side_jitter: t.side_jitter,
            seed: t.seed,
            noise: t.noise,
            noise_scale: t.noise_scale,
            exposure: t.exposure,
            gap: t.gap,
            color_var: t.color_var,
            tilt_var: t.tilt_var,
            row_wave: t.row_wave,
            curve: t.curve,
            hue_var: t.hue_var,
            lines: if t.lines && s.outline.on { 1.0 } else { 0.0 },
            line_width: s.outline.line_width * scale_factor * 0.5,
            line_wobble: s.outline.wobble,
            line_scale: s.outline.wobble_scale * 4.0,
            width_var: t.width_var,
            line_strength: t.line_strength,
            gradient: t.gradient,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, ShaderType, Reflect)]
pub struct TileOwn {
    pub grid: f32,
    pub row_mode: f32,
    pub row_index: f32,
    pub row_half: f32,
    pub row_height: f32,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct TileExt {
    #[uniform(100)]
    pub shared: TileShared,
    #[uniform(101)]
    pub own: TileOwn,
}

impl MaterialExtension for TileExt {
    fn fragment_shader() -> ShaderRef {
        "shaders/tile.wesl".into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        "shaders/tile_prepass.wesl".into()
    }
}

/// StandardMaterial with the hemisphere light, for the ground, the tile underlay, and beams without wood.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct PlainExt {
    #[uniform(100)]
    pub unused: Vec4,
}

impl MaterialExtension for PlainExt {
    fn fragment_shader() -> ShaderRef {
        "shaders/plain.wesl".into()
    }
}

pub fn plain(color: Color, roughness: f32) -> PlainMaterial {
    ExtendedMaterial { base: StandardMaterial { base_color: color, perceptual_roughness: roughness, ..default() }, extension: PlainExt::default() }
}
