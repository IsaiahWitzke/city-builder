use std::path::PathBuf;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::geom::beam::{BeamShape, NormalMode};
use crate::geom::house::{BuildParams, View};

pub type Rgb = [u8; 3];

const fn hex(v: u32) -> Rgb {
    [(v >> 16) as u8, (v >> 8) as u8, v as u8]
}

pub fn linear(c: Rgb) -> Vec3 {
    let l = Color::srgb_u8(c[0], c[1], c[2]).to_linear();
    Vec3::new(l.red, l.green, l.blue)
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BeamSettings {
    pub width: f32,
    pub height: f32,
    pub length: f32,
    pub bevel: f32,
    pub segments: u32,
    pub length_segments: u32,
    pub normals: NormalMode,
    pub power: f32,
    pub color: Rgb,
    pub roughness: f32,
    pub compare: bool,
}

impl Default for BeamSettings {
    fn default() -> Self {
        BeamSettings {
            width: 0.25,
            height: 0.25,
            length: 2.0,
            bevel: 0.03,
            segments: 1,
            length_segments: 1,
            normals: NormalMode::Weighted,
            power: 4.0,
            color: hex(0x6b6470),
            roughness: 0.8,
            compare: false,
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OutlineSettings {
    pub on: bool,
    pub line_width: f32,
    pub wobble: f32,
    pub wobble_scale: f32,
    pub color: Rgb,
    pub boil: bool,
    pub boil_fps: f32,
    pub crease: f32,
    pub depth_edge: f32,
    pub world_noise: bool,
    pub fade_start: f32,
    pub fade_end: f32,
}

impl Default for OutlineSettings {
    fn default() -> Self {
        OutlineSettings {
            on: true,
            line_width: 3.0,
            wobble: 0.5,
            wobble_scale: 6.0,
            color: hex(0x1e1a22),
            boil: false,
            boil_fps: 6.0,
            crease: 0.35,
            depth_edge: 0.04,
            world_noise: true,
            fade_start: 8.0,
            fade_end: 14.0,
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WoodSettings {
    pub on: bool,
    pub base: Rgb,
    pub light: Rgb,
    pub dark: Rgb,
    pub scale: f32,
    pub stretch: f32,
    pub light_amount: f32,
    pub dark_amount: f32,
    pub softness: f32,
    pub warp: f32,
    pub seed: f32,
    pub strength: f32,
}

impl Default for WoodSettings {
    fn default() -> Self {
        WoodSettings {
            on: true,
            base: hex(0x6b6259),
            light: hex(0x9c8669),
            dark: hex(0x5a5249),
            scale: 25.5,
            stretch: 7.0,
            light_amount: 0.12,
            dark_amount: 0.59,
            softness: 0.1,
            warp: 0.7,
            seed: 1.0,
            strength: 0.21,
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GrainSettings {
    pub on: bool,
    pub color: Rgb,
    pub strength: f32,
    pub cell_length: f32,
    pub cell_width: f32,
    pub density: f32,
    pub length: f32,
    pub width: f32,
    pub taper: f32,
    pub bend: f32,
    pub angle: f32,
    pub softness: f32,
    pub seed: f32,
}

impl Default for GrainSettings {
    fn default() -> Self {
        GrainSettings {
            on: true,
            color: hex(0x45362f),
            strength: 0.6,
            cell_length: 0.4,
            cell_width: 0.05,
            density: 0.5,
            length: 0.25,
            width: 0.004,
            taper: 1.2,
            bend: 0.5,
            angle: 0.04,
            softness: 0.0015,
            seed: 1.0,
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RoofSettings {
    pub pitch: f32,
    pub plank_width: f32,
    pub seam: f32,
    pub seam_color: Rgb,
    pub variation: f32,
    pub edge_light: f32,
    pub edge_dark: f32,
    pub edge_size: f32,
    pub curve: f32,
    pub warp: f32,
}

impl Default for RoofSettings {
    fn default() -> Self {
        RoofSettings {
            pitch: 38.0,
            plank_width: 0.42,
            seam: 0.008,
            seam_color: hex(0x2b2622),
            variation: 0.06,
            edge_light: 0.5,
            edge_dark: 0.5,
            edge_size: 0.012,
            curve: 0.15,
            warp: 0.08,
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlasterSettings {
    pub base: Rgb,
    pub light: Rgb,
    pub dark: Rgb,
    pub strength: f32,
    pub scale: f32,
    pub light_amount: f32,
    pub dark_amount: f32,
    pub softness: f32,
    pub warp: f32,
    pub streak: f32,
    pub streak_scale: f32,
    pub streak_stretch: f32,
    pub edge_color: Rgb,
    pub edge: f32,
    pub edge_size: f32,
    pub edge_bottom: f32,
    pub seed: f32,
}

impl Default for PlasterSettings {
    fn default() -> Self {
        PlasterSettings {
            base: hex(0xd6c8a0),
            light: hex(0xe2d6b2),
            dark: hex(0xbfae88),
            strength: 0.4,
            scale: 3.0,
            light_amount: 0.35,
            dark_amount: 0.35,
            softness: 0.08,
            warp: 0.8,
            streak: 0.06,
            streak_scale: 12.0,
            streak_stretch: 8.0,
            edge_color: hex(0xa39271),
            edge: 0.6,
            edge_size: 0.08,
            edge_bottom: 1.6,
            seed: 1.0,
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TileSettings {
    pub width: f32,
    pub height: f32,
    pub radius: f32,
    pub color: Rgb,
    pub gap_color: Rgb,
    pub edge_dark: f32,
    pub taper: f32,
    pub side_jitter: f32,
    pub curve: f32,
    pub seed: f32,
    pub noise: f32,
    pub noise_scale: f32,
    pub gradient: f32,
    pub bevel: f32,
    pub bevel_strength: f32,
    pub tilt: f32,
    pub shadow_offset: f32,
    pub shadow_softness: f32,
    pub shadow_strength: f32,
    pub exposure: f32,
    pub gap: f32,
    pub color_var: f32,
    pub hue_var: f32,
    pub tilt_var: f32,
    pub row_wave: f32,
    pub lines: bool,
    pub width_var: f32,
    pub thick: f32,
    pub line_strength: f32,
}

impl Default for TileSettings {
    fn default() -> Self {
        TileSettings {
            width: 0.5,
            height: 0.48,
            radius: 0.02,
            color: hex(0x6e7479),
            gap_color: hex(0x33373b),
            edge_dark: 0.1,
            taper: 0.03,
            side_jitter: 0.05,
            curve: 0.2,
            seed: 4.0,
            noise: 0.25,
            noise_scale: 2.0,
            gradient: 0.18,
            bevel: 0.03,
            bevel_strength: 0.8,
            tilt: -0.06,
            shadow_offset: 0.02,
            shadow_softness: 0.03,
            shadow_strength: 0.2,
            exposure: 0.24,
            gap: 0.006,
            color_var: 0.1,
            hue_var: 0.02,
            tilt_var: 0.05,
            row_wave: 0.02,
            lines: true,
            width_var: 0.8,
            thick: 0.04,
            line_strength: 0.4,
        }
    }
}

#[derive(Resource, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub view: View,
    pub beam: BeamSettings,
    pub outline: OutlineSettings,
    pub wood: WoodSettings,
    pub grain: GrainSettings,
    pub roof: RoofSettings,
    pub plaster: PlasterSettings,
    pub tile: TileSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            view: View::House,
            beam: default(),
            outline: default(),
            wood: default(),
            grain: default(),
            roof: default(),
            plaster: default(),
            tile: default(),
        }
    }
}

/// The settings that change the meshes or the material types. A change rebuilds the scene.
#[derive(Clone, PartialEq)]
pub struct GeometryKey {
    view: View,
    beam: BeamSettings,
    wood_on: bool,
    pitch: f32,
    tile: [f32; 3],
}

impl Settings {
    pub fn path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/settings.ron")
    }

    pub fn load() -> Option<Settings> {
        let text = std::fs::read_to_string(Self::path()).ok()?;
        match ron::from_str(&text) {
            Ok(s) => Some(s),
            Err(e) => {
                warn!("could not read {}: {e}", Self::path().display());
                None
            }
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let text = ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::default()).map_err(|e| e.to_string())?;
        std::fs::write(Self::path(), text).map_err(|e| e.to_string())
    }

    pub fn geometry_key(&self) -> GeometryKey {
        GeometryKey { view: self.view, beam: self.beam.clone(), wood_on: self.wood.on, pitch: self.roof.pitch, tile: [self.tile.height, self.tile.exposure, self.tile.thick] }
    }

    pub fn build_params(&self) -> BuildParams {
        BuildParams {
            pitch: (self.roof.pitch as f64).to_radians(),
            normals: self.beam.normals,
            tile_height: self.tile.height as f64,
            tile_exposure: self.tile.exposure as f64,
            tile_thick: self.tile.thick as f64,
        }
    }

    pub fn beam_shape(&self) -> BeamShape {
        let b = &self.beam;
        BeamShape { width: b.width as f64, height: b.height as f64, length: b.length as f64, bevel: b.bevel as f64, segments: b.segments, length_segments: b.length_segments }
    }
}
