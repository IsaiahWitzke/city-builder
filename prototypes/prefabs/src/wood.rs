use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use crate::prefab::BuildingKit;

pub const LOG_RADIUS: f32 = 0.07;
pub const LOG_LENGTH: f32 = 0.7;
pub const PLANK_THICKNESS: f32 = 0.025;

/// Logs and planks built in code. With Retro Fantasy buildings they use the `planks.png` texture;
/// with Fantasy Town buildings they use flat colors. A log or a plank lies along local Z on the ground.
#[derive(Resource, Clone)]
pub struct Wood {
    log: Handle<Mesh>,
    plank: Handle<Mesh>,
    bark: Handle<StandardMaterial>,
    sawn: Handle<StandardMaterial>,
    flat_bark: Handle<StandardMaterial>,
    flat_sawn: Handle<StandardMaterial>,
}

#[derive(Component, Clone, Copy)]
pub enum Piece {
    Log,
    Plank,
}

impl Wood {
    pub fn new(assets: &AssetServer, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let texture: Handle<Image> = assets.load("retro/Textures/planks.png");
        let material = |tint: &str, materials: &mut Assets<StandardMaterial>| {
            materials.add(StandardMaterial {
                base_color: Srgba::hex(tint).unwrap().into(),
                base_color_texture: Some(texture.clone()),
                perceptual_roughness: 0.9,
                reflectance: 0.2,
                ..default()
            })
        };
        let log = Mesh::from(Cylinder::new(LOG_RADIUS, LOG_LENGTH))
            .rotated_by(Quat::from_rotation_x(FRAC_PI_2))
            .translated_by(Vec3::Y * LOG_RADIUS);
        let plank = Mesh::from(Cuboid::new(0.1, PLANK_THICKNESS, 0.6)).translated_by(Vec3::Y * PLANK_THICKNESS * 0.5);
        let flat = |color: &str, materials: &mut Assets<StandardMaterial>| {
            materials.add(StandardMaterial {
                base_color: Srgba::hex(color).unwrap().into(),
                perceptual_roughness: 0.9,
                reflectance: 0.2,
                ..default()
            })
        };
        Wood {
            log: meshes.add(log),
            plank: meshes.add(plank),
            bark: material("#a07a55", materials),
            sawn: material("#f0d9b5", materials),
            flat_bark: flat("#9c6b45", materials),
            flat_sawn: flat("#e0a46e", materials),
        }
    }

    pub fn material(&self, piece: Piece, kit: BuildingKit) -> Handle<StandardMaterial> {
        match (piece, kit) {
            (Piece::Log, BuildingKit::Retro) => self.bark.clone(),
            (Piece::Plank, BuildingKit::Retro) => self.sawn.clone(),
            (Piece::Log, BuildingKit::Town) => self.flat_bark.clone(),
            (Piece::Plank, BuildingKit::Town) => self.flat_sawn.clone(),
        }
    }

    pub fn bundle(&self, piece: Piece, kit: BuildingKit) -> (Mesh3d, MeshMaterial3d<StandardMaterial>, Piece) {
        let mesh = match piece {
            Piece::Log => self.log.clone(),
            Piece::Plank => self.plank.clone(),
        };
        (Mesh3d(mesh), MeshMaterial3d(self.material(piece, kit)), piece)
    }
}

/// Transforms for a pile of logs: three, then two, then one, side by side along X.
pub fn log_pile(at: Vec3, yaw: f32) -> Vec<Transform> {
    let d = LOG_RADIUS * 2.0;
    let rows = [(-d, 0.0), (0.0, 0.0), (d, 0.0), (-d * 0.5, d * 0.87), (d * 0.5, d * 0.87), (0.0, d * 1.74)];
    let rotation = Quat::from_rotation_y(yaw.to_radians());
    rows.into_iter()
        .map(|(x, y)| Transform::from_translation(at + rotation * Vec3::new(x, y, 0.0)).with_rotation(rotation))
        .collect()
}

/// Transforms for a stack of planks: `layers` layers of three planks, each layer turned a little.
pub fn plank_stack(at: Vec3, yaw: f32, layers: u32) -> Vec<Transform> {
    (0..layers)
        .flat_map(|layer| {
            let rotation = Quat::from_rotation_y((yaw + layer as f32 * 4.0).to_radians());
            (0..3).map(move |k| {
                let offset = rotation * Vec3::new((k as f32 - 1.0) * 0.105, layer as f32 * PLANK_THICKNESS, 0.0);
                Transform::from_translation(at + offset).with_rotation(rotation)
            })
        })
        .collect()
}
