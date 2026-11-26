use std::collections::HashMap;

use bevy::math::Affine2;
use bevy::prelude::*;

use crate::obj;
use crate::textures::Texture;

/// Cozy (Grab3D) replacements for Kenney fantasy-kit materials: texture file, and repeats for each
/// Kenney texture unit (about one building cell).
const COZY: [(&str, &str, f32); 5] = [
    ("stones", "brick_grey", 0.6),
    ("stonesPainted", "brick_white", 0.6),
    ("bricks", "stone_slabs", 0.5),
    ("planks", "wood_planks", 0.7),
    ("roof", "roof_tiles", 0.9),
];

/// Plaster colors, so that neighbors in a row look like different buildings.
const WALL_TINTS: [&str; 6] = ["#f6f1e7", "#f3cdc3", "#cfe0ee", "#f3e4c2", "#d4e7cf", "#e2d6ea"];
const ROOF_TINTS: [&str; 4] = ["#ffffff", "#e9c4a6", "#ffd3c4", "#d6b29a"];

struct Source {
    kenney: Handle<Image>,
    cozy: Option<(Handle<Image>, f32)>,
    cutout: bool,
}

#[derive(Resource)]
pub struct BuildingMaterials {
    pub cozy: bool,
    sources: HashMap<String, Source>,
    cache: HashMap<(String, usize), Handle<StandardMaterial>>,
    palette: Handle<StandardMaterial>,
}

impl BuildingMaterials {
    pub fn new(cozy: bool, palette: Handle<StandardMaterial>, images: &mut Assets<Image>) -> Self {
        let sources = obj::material_textures(obj::FANTASY)
            .into_iter()
            .map(|(name, file)| {
                let kenney = images.add(Texture::load_path(&format!("kenney-fantasy/textures/{file}"), true, 1.0).tiling_image());
                let cozy = COZY.iter().find(|(n, _, _)| *n == name).map(|(_, file, scale)| {
                    let texture = Texture::load_path(&format!("textures/cozy/{file}.png"), false, *scale);
                    (images.add(texture.tiling_image()), *scale)
                });
                let cutout = matches!(name.as_str(), "fence" | "tree" | "planks" | "barrel");
                (name, Source { kenney, cozy, cutout })
            })
            .collect();
        BuildingMaterials { cozy, sources, cache: HashMap::new(), palette }
    }

    /// The material for one material name of one building. `building` selects the tint.
    pub fn get(&mut self, name: &str, building: usize, materials: &mut Assets<StandardMaterial>) -> Handle<StandardMaterial> {
        if name == "colormap" {
            return self.palette.clone();
        }
        let tints: &[&str] = match name {
            "stonesPainted" => &WALL_TINTS,
            "roof" => &ROOF_TINTS,
            _ => &["#ffffff"],
        };
        let tint = (building * 7 + 3) % tints.len();
        let key = (name.to_string(), tint);
        if let Some(handle) = self.cache.get(&key) {
            return handle.clone();
        }
        let source = self.sources.get(name).unwrap_or_else(|| panic!("no material for {name}"));
        let mut material = StandardMaterial {
            base_color: Srgba::hex(tints[tint]).unwrap().into(),
            perceptual_roughness: 0.95,
            reflectance: 0.15,
            alpha_mode: if source.cutout { AlphaMode::Mask(0.5) } else { AlphaMode::Opaque },
            double_sided: source.cutout,
            cull_mode: if source.cutout { None } else { Some(bevy::render::render_resource::Face::Back) },
            ..default()
        };
        apply_texture(&mut material, source, self.cozy);
        let handle = materials.add(material);
        self.cache.insert(key, handle.clone());
        handle
    }

    pub fn toggle(&mut self, materials: &mut Assets<StandardMaterial>) {
        self.cozy = !self.cozy;
        for ((name, _), handle) in &self.cache {
            if let (Some(source), Some(mut material)) = (self.sources.get(name), materials.get_mut(handle)) {
                apply_texture(&mut material, source, self.cozy);
            }
        }
    }
}

fn apply_texture(material: &mut StandardMaterial, source: &Source, cozy: bool) {
    match (&source.cozy, cozy) {
        (Some((image, scale)), true) => {
            material.base_color_texture = Some(image.clone());
            material.uv_transform = Affine2::from_scale(Vec2::splat(*scale));
        }
        _ => {
            material.base_color_texture = Some(source.kenney.clone());
            material.uv_transform = Affine2::IDENTITY;
        }
    }
}
