use std::path::PathBuf;

use bevy::asset::RenderAssetUsages;
use bevy::image::{
    CompressedImageFormats, Image, ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor,
    ImageType,
};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TextureSet {
    Retro,
    Toy,
    Cozy,
}

impl TextureSet {
    pub const ALL: [TextureSet; 3] = [TextureSet::Retro, TextureSet::Toy, TextureSet::Cozy];

    pub fn next(self) -> Self {
        match self {
            TextureSet::Retro => TextureSet::Toy,
            TextureSet::Toy => TextureSet::Cozy,
            TextureSet::Cozy => TextureSet::Retro,
        }
    }

    fn dir(self) -> &'static str {
        match self {
            TextureSet::Retro => "retro",
            TextureSet::Toy => "toy",
            TextureSet::Cozy => "cozy",
        }
    }

    /// Pixel art keeps hard pixels; the other sets are smooth.
    fn nearest(self) -> bool {
        self == TextureSet::Retro
    }

    /// Texture repeats for each world unit (one building cell). The cozy textures cover 1-2 m for each
    /// repeat, and a cell is a few meters, so they repeat less often.
    fn scale(self, name: &str) -> f32 {
        match (self, name) {
            (TextureSet::Cozy, "ground_grass") => 0.5,
            (TextureSet::Cozy, _) => 0.7,
            _ => 1.0,
        }
    }
}

/// RGBA8 sRGB pixels kept on the CPU, for tiling on the GPU and for baking the painted ground.
pub struct Texture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    /// Texture repeats for each world unit.
    pub scale: f32,
    nearest: bool,
}

impl Texture {
    pub fn load(set: TextureSet, name: &str) -> Self {
        Self::load_path(&format!("textures/{}/{name}.png", set.dir()), set.nearest(), set.scale(name))
    }

    /// `path` is relative to `assets/`.
    pub fn load_path(path: &str, nearest: bool, scale: f32) -> Self {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets").join(path);
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
        let image = Image::from_buffer(
            &bytes,
            ImageType::Extension("png"),
            CompressedImageFormats::NONE,
            true,
            ImageSampler::Default,
            RenderAssetUsages::default(),
        )
        .unwrap()
        .convert(TextureFormat::Rgba8UnormSrgb)
        .unwrap();
        Texture { width: image.width(), height: image.height(), rgba: image.data.unwrap(), scale, nearest }
    }

    /// sRGB color (0-255) at texture coordinates that repeat every 1.0.
    pub fn sample(&self, u: f32, v: f32) -> [f32; 3] {
        let x = (u.rem_euclid(1.0) * self.width as f32) as u32 % self.width;
        let y = (v.rem_euclid(1.0) * self.height as f32) as u32 % self.height;
        let i = ((y * self.width + x) * 4) as usize;
        [self.rgba[i] as f32, self.rgba[i + 1] as f32, self.rgba[i + 2] as f32]
    }

    /// A repeating GPU image with a full mipmap chain, so distant surfaces do not shimmer.
    pub fn tiling_image(&self) -> Image {
        let mut data = self.rgba.clone();
        let (mut w, mut h) = (self.width, self.height);
        let mut level = self.rgba.clone();
        let mut levels = 1;
        while w > 1 && h > 1 && w % 2 == 0 && h % 2 == 0 {
            level = downsample(&level, w, h);
            w /= 2;
            h /= 2;
            data.extend_from_slice(&level);
            levels += 1;
        }
        let mut image = Image::new(
            Extent3d { width: self.width, height: self.height, depth_or_array_layers: 1 },
            TextureDimension::D2,
            self.rgba.clone(),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        image.data = Some(data);
        image.texture_descriptor.mip_level_count = levels;
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat,
            address_mode_v: ImageAddressMode::Repeat,
            mag_filter: if self.nearest { ImageFilterMode::Nearest } else { ImageFilterMode::Linear },
            min_filter: ImageFilterMode::Linear,
            mipmap_filter: ImageFilterMode::Linear,
            anisotropy_clamp: if self.nearest { 1 } else { 8 },
            ..ImageSamplerDescriptor::linear()
        });
        image
    }
}

/// Halves an RGBA8 image with a 2x2 box filter. Averaging sRGB values is not exact, but close enough here.
fn downsample(src: &[u8], w: u32, h: u32) -> Vec<u8> {
    let (nw, nh) = (w / 2, h / 2);
    let mut out = Vec::with_capacity((nw * nh * 4) as usize);
    for y in 0..nh {
        for x in 0..nw {
            for c in 0..4 {
                let p = |dx: u32, dy: u32| src[(((y * 2 + dy) * w + x * 2 + dx) * 4 + c) as usize] as u32;
                out.push(((p(0, 0) + p(1, 0) + p(0, 1) + p(1, 1) + 2) / 4) as u8);
            }
        }
    }
    out
}

pub struct GroundTextures {
    pub grass: Texture,
    pub dirt: Texture,
    pub stone: Texture,
}

impl GroundTextures {
    pub fn load(set: TextureSet) -> Self {
        GroundTextures {
            grass: Texture::load(set, "ground_grass"),
            dirt: Texture::load(set, "ground_dirt"),
            stone: Texture::load(set, "stone_pattern"),
        }
    }
}
