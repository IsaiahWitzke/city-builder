use bevy::prelude::*;

use crate::kit::Pack;
use crate::meeple::{Lod, MeepleAssets};
use crate::prefab::BuildingKit;
use crate::wood::{self, Piece, Wood};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Load {
    Grain,
    Flour,
    Logs,
    Planks,
}

/// The Fantasy Town cart model's handles point along its local -Z; this turns them to +Z, toward the puller.
const CART_YAW: f32 = std::f32::consts::PI;

pub struct CartParts {
    pub root: Entity,
    /// Everything on the bed. Hide it for an empty cart.
    pub load: Entity,
}

/// A Fantasy Town handcart under `parent`, facing +Z, with `load` on its bed. `cloth` covers the load
/// with a family color.
pub fn spawn(
    commands: &mut Commands,
    assets: &AssetServer,
    m: &MeepleAssets,
    wood: &Wood,
    parent: Entity,
    load: Load,
    cloth: Option<Handle<StandardMaterial>>,
    cloth_mesh: Option<Handle<Mesh>>,
) -> CartParts {
    let root = commands.spawn((Transform::default(), Visibility::default(), ChildOf(parent))).id();
    commands.spawn((
        Mesh3d(m.dot.clone()),
        MeshMaterial3d(m.cart_dot.clone()),
        Transform::from_xyz(0.0, 0.12, 0.0).with_scale(Vec3::new(1.2, 0.8, 1.6)),
        Lod::Far,
        Visibility::Hidden,
        ChildOf(root),
    ));
    let body = commands.spawn((Transform::default(), Visibility::default(), Lod::NotFar, ChildOf(root))).id();
    commands.spawn((
        Pack::Town.scene(assets, "cart"),
        Transform::from_scale(Vec3::splat(0.5)).with_rotation(Quat::from_rotation_y(CART_YAW)),
        ChildOf(body),
    ));
    let bed = commands.spawn((Transform::from_xyz(0.0, 0.2, -0.02), Visibility::default(), ChildOf(body))).id();
    let sacks: &[(&str, Vec3, f32)] = match load {
        Load::Grain => &[
            ("mdvl_food_grain_sack_01", Vec3::new(-0.08, 0.0, -0.12), 0.0),
            ("mdvl_food_grain_sack_01", Vec3::new(0.08, 0.0, 0.05), 60.0),
            ("mdvl_food_grain_sack_01", Vec3::new(-0.06, 0.0, 0.16), 120.0),
        ],
        Load::Flour => &[("mdvl_props_sack_01", Vec3::new(-0.07, 0.0, -0.1), 0.0), ("mdvl_props_sack_01", Vec3::new(0.08, 0.0, 0.1), 90.0)],
        _ => &[],
    };
    for &(name, at, yaw) in sacks {
        commands.spawn((
            Pack::Avramania.scene(assets, name),
            Transform::from_translation(at)
                .with_rotation(Quat::from_rotation_y(f32::to_radians(yaw)))
                .with_scale(Vec3::splat(Pack::Avramania.scale())),
            ChildOf(bed),
        ));
    }
    let pieces: Vec<(Piece, Transform)> = match load {
        Load::Logs => wood::log_pile(Vec3::ZERO, 0.0).into_iter().take(5).map(|t| (Piece::Log, t.with_scale(Vec3::new(0.8, 0.8, 0.75)))).collect(),
        Load::Planks => wood::plank_stack(Vec3::ZERO, 0.0, 3).into_iter().map(|t| (Piece::Plank, t.with_scale(Vec3::new(1.0, 1.0, 0.95)))).collect(),
        _ => Vec::new(),
    };
    for (piece, transform) in pieces {
        commands.spawn((wood.bundle(piece, BuildingKit::Town), transform, ChildOf(bed)));
    }
    if let (Some(material), Some(mesh)) = (cloth, cloth_mesh) {
        commands.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::from_xyz(0.0, 0.15, 0.0), ChildOf(bed)));
    }
    CartParts { root, load: bed }
}
