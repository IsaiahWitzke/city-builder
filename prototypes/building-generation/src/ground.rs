use bevy::asset::RenderAssetUsages;
use bevy::image::{Image, ImageSampler};
use bevy::math::{Rect, Vec2};
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::roads::{Kind, Network};
use crate::textures::GroundTextures;

pub const AREA: Rect = Rect { min: Vec2::new(-16.0, -12.0), max: Vec2::new(16.0, 13.0) };
const WEAR_TEXELS_PER_METER: f32 = 8.0;
const COLOR_TEXELS_PER_METER: f32 = 48.0;

/// A flat quad over `AREA`. `uv_per_meter` 1.0 tiles a texture every meter; 0.0 stretches one
/// image over the whole area.
pub fn plane(uv_per_meter: f32) -> Mesh {
    let size = AREA.size();
    let corners = [AREA.min, Vec2::new(AREA.max.x, AREA.min.y), AREA.max, Vec2::new(AREA.min.x, AREA.max.y)];
    let uv = |p: Vec2| {
        if uv_per_meter > 0.0 {
            [p.x * uv_per_meter, p.y * uv_per_meter]
        } else {
            [(p.x - AREA.min.x) / size.x, (p.y - AREA.min.y) / size.y]
        }
    };
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners.map(|p| [p.x, 0.0, p.y]).to_vec())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; 4])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, corners.map(uv).to_vec())
        .with_inserted_indices(Indices::U32(vec![0, 2, 1, 0, 3, 2]))
}

fn hash(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    (h ^ (h >> 16)) as f32 / u32::MAX as f32
}

fn value_noise(p: Vec2) -> f32 {
    let i = p.floor();
    let f = p - i;
    let s = f * f * (Vec2::splat(3.0) - 2.0 * f);
    let (x, y) = (i.x as i32, i.y as i32);
    let top = hash(x, y) + (hash(x + 1, y) - hash(x, y)) * s.x;
    let bottom = hash(x, y + 1) + (hash(x + 1, y + 1) - hash(x, y + 1)) * s.x;
    top + (bottom - top) * s.y
}

/// Wear in [0, 1] on a coarse grid: soft stamps along tracks and desire paths, broken up by noise.
struct WearMap {
    width: usize,
    height: usize,
    values: Vec<f32>,
}

impl WearMap {
    fn new(net: &Network) -> Self {
        let size = AREA.size() * WEAR_TEXELS_PER_METER;
        let (width, height) = (size.x as usize + 1, size.y as usize + 1);
        let mut values = vec![0.0f32; width * height];
        for edge in net.edges.iter().filter(|e| e.kind != Kind::Road) {
            let radius = edge.kind.width() * 0.5 * WEAR_TEXELS_PER_METER;
            let reach = (radius * 1.6).ceil() as i32;
            for p in net.curve(edge) {
                let c = (p - AREA.min) * WEAR_TEXELS_PER_METER;
                for dy in -reach..=reach {
                    for dx in -reach..=reach {
                        let (x, y) = (c.x as i32 + dx, c.y as i32 + dy);
                        if x < 0 || y < 0 || x >= width as i32 || y >= height as i32 {
                            continue;
                        }
                        let d = Vec2::new(x as f32, y as f32).distance(c) / radius;
                        let w = edge.kind.wear() * (-(d * d) * 1.4).exp();
                        let v = &mut values[y as usize * width + x as usize];
                        *v = v.max(w);
                    }
                }
            }
        }
        for y in 0..height {
            for x in 0..width {
                let world = Vec2::new(x as f32, y as f32) / WEAR_TEXELS_PER_METER;
                let noise = value_noise(world * 2.2) * 0.6 + value_noise(world * 6.0) * 0.4;
                let v = &mut values[y * width + x];
                *v = smoothstep(0.25, 0.75, *v + (noise - 0.5) * 0.45 * *v);
            }
        }
        WearMap { width, height, values }
    }

    fn at(&self, world: Vec2) -> f32 {
        let g = ((world - AREA.min) * WEAR_TEXELS_PER_METER)
            .clamp(Vec2::ZERO, Vec2::new((self.width - 2) as f32, (self.height - 2) as f32));
        let (x, y) = (g.x as usize, g.y as usize);
        let f = g - g.floor();
        let v = |x: usize, y: usize| self.values[y * self.width + x];
        let top = v(x, y) + (v(x + 1, y) - v(x, y)) * f.x;
        let bottom = v(x, y + 1) + (v(x + 1, y + 1) - v(x, y + 1)) * f.x;
        top + (bottom - top) * f.y
    }
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// One image over `AREA`: grass, with dirt painted in where tracks and desire paths wear the ground.
pub fn bake_painted(net: &Network, textures: &GroundTextures) -> Image {
    let wear = WearMap::new(net);
    let size = AREA.size() * COLOR_TEXELS_PER_METER;
    let (width, height) = (size.x as u32, size.y as u32);
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let world = AREA.min + Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / COLOR_TEXELS_PER_METER;
            let w = wear.at(world);
            let g = textures.grass.sample(world.x * textures.grass.scale, world.y * textures.grass.scale);
            let d = textures.dirt.sample(world.x * textures.dirt.scale, world.y * textures.dirt.scale);
            for c in 0..3 {
                rgba.push((g[c] + (d[c] - g[c]) * w) as u8);
            }
            rgba.push(255);
        }
    }
    let mut image = Image::new(
        Extent3d { width, height, depth_or_array_layers: 1 },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::linear();
    image
}
