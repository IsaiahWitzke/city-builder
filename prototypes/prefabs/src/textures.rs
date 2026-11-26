use std::path::PathBuf;

use bevy::asset::RenderAssetUsages;
use bevy::image::{
    CompressedImageFormats, Image, ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor,
    ImageType,
};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// A repeating pixel-art image with a full mipmap chain, so distant ground does not shimmer.
/// `path` is relative to `assets/`.
pub fn tiling_image(path: &str) -> Image {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets").join(path);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let source = Image::from_buffer(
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
    let (width, height) = (source.width(), source.height());
    let rgba = source.data.unwrap();

    let mut data = rgba.clone();
    let (mut w, mut h) = (width, height);
    let mut level = rgba.clone();
    let mut levels = 1;
    while w > 1 && h > 1 && w % 2 == 0 && h % 2 == 0 {
        level = downsample(&level, w, h);
        w /= 2;
        h /= 2;
        data.extend_from_slice(&level);
        levels += 1;
    }
    let mut image = Image::new(
        Extent3d { width, height, depth_or_array_layers: 1 },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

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
