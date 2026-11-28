// A line where depth or normal changes quickly. Noise moves the sample position first, so the lines wiggle.
// The noise input is the world position of the nearest surface around the pixel, so a line takes its wobble
// from the object in front and not from the ground behind it.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import super::noise::noise3;

struct OutlineSettings {
    world_from_clip: mat4x4<f32>,
    line_color: vec3<f32>,
    line_width: f32,
    wobble: f32,
    scale: f32,
    time: f32,
    crease: f32,
    depth_edge: f32,
    near: f32,
    world_space: f32,
    fade_start: f32,
    fade_end: f32,
    on: f32,
}

@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var linear_sampler: sampler;
@group(0) @binding(2) var depth_texture: texture_depth_2d;
@group(0) @binding(3) var normal_texture: texture_2d<f32>;
@group(0) @binding(4) var<uniform> settings: OutlineSettings;

// Reverse z: larger is nearer, 0 is the background.
fn raw_depth(uv: vec2<f32>) -> f32 {
    let size = vec2<i32>(textureDimensions(depth_texture));
    let c = clamp(vec2<i32>(uv * vec2<f32>(size)), vec2<i32>(0), size - vec2<i32>(1));
    return textureLoad(depth_texture, c, 0);
}

fn depth_at(uv: vec2<f32>) -> f32 {
    return settings.near / max(raw_depth(uv), 1e-6);
}

fn normal_at(uv: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(normal_texture, linear_sampler, uv, 0.0).xyz * 2.0 - 1.0;
}

fn world_at(uv: vec2<f32>, depth: f32) -> vec3<f32> {
    let w = settings.world_from_clip * vec4(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, max(depth, 1e-4), 1.0);
    return w.xyz / w.w;
}

fn noise_seed(uv: vec2<f32>, resolution: vec2<f32>) -> vec3<f32> {
    if (settings.world_space < 0.5) {
        return vec3(uv * resolution / 400.0 * settings.scale, 0.0);
    }
    let px = settings.line_width / resolution;
    var best = uv;
    var nearest = raw_depth(uv);
    for (var i = 0; i < 8; i++) {
        let a = f32(i) * 0.7853982;
        let o = uv + vec2(cos(a), sin(a)) * px;
        let d = raw_depth(o);
        if (d > nearest) {
            nearest = d;
            best = o;
        }
    }
    return world_at(best, nearest) * settings.scale;
}

fn edge(uv: vec2<f32>, width: f32, resolution: vec2<f32>) -> f32 {
    let px = width * 0.5 / resolution;
    let d0 = depth_at(uv);
    let n0 = normal_at(uv);
    var e = 0.0;
    for (var i = 0; i < 8; i++) {
        let a = f32(i) * 0.7853982;
        let o = vec2(cos(a), sin(a)) * px;
        let d = depth_at(uv + o);
        let n = normal_at(uv + o);
        let nearer = min(d, d0);
        let fade = 1.0 - smoothstep(settings.fade_start, settings.fade_end, nearer);
        e = max(e, fade * smoothstep(settings.depth_edge, settings.depth_edge * 1.5, abs(d - d0) / nearer));
        e = max(e, fade * smoothstep(settings.crease, settings.crease * 1.3, 1.0 - dot(n, n0)));
    }
    return e;
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let c = textureSampleLevel(screen_texture, linear_sampler, in.uv, 0.0);
    let resolution = vec2<f32>(textureDimensions(screen_texture));
    let seed = noise_seed(in.uv, resolution) + vec3(0.0, 0.0, settings.time);
    let warp = vec2(noise3(seed), noise3(seed + vec3(31.7, 0.0, 0.0))) - 0.5;
    let uv = in.uv + warp * settings.wobble * settings.line_width * 2.0 / resolution;
    let width = settings.line_width * max(0.2, 1.0 + settings.wobble * (2.0 * noise3(seed * 0.7 + vec3(7.1)) - 1.0));
    let e = edge(uv, width, resolution);
    return vec4(mix(c.rgb, settings.line_color, e), c.a);
}
