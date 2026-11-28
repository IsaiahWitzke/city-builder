// Painted wood. Layer 1: large, soft smears along the grain (object z), from noise on the object position,
// stretched along z and a little warped, with a soft threshold for a light and a dark color. Layer 2: thin
// dark strokes along the grain. Planks (optional): the surface is split into boards across object x, and
// each board gets its own wood pattern, edges, seam, and a small normal tilt.
import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};
import super::noise::{hash3, fbm3};
import super::pbr_common::{local_position, local_normal, world_axis_x, hemisphere};

struct WoodShared {
    base: vec3<f32>,
    scale: f32,
    light: vec3<f32>,
    stretch: f32,
    dark: vec3<f32>,
    light_amount: f32,
    dark_amount: f32,
    softness: f32,
    warp: f32,
    seed: f32,
    strength: f32,
    grain_on: f32,
    grain_strength: f32,
    grain_density: f32,
    grain_color: vec3<f32>,
    grain_length: f32,
    grain_cell: vec2<f32>,
    grain_width: f32,
    grain_taper: f32,
    grain_bend: f32,
    grain_angle: f32,
    grain_softness: f32,
    grain_seed: f32,
    plank_seam_color: vec3<f32>,
    plank_width: f32,
    plank_seam: f32,
    plank_variation: f32,
    plank_edge_light: f32,
    plank_edge_dark: f32,
    plank_edge_size: f32,
    plank_curve: f32,
    plank_warp: f32,
}

struct WoodOwn {
    offset: vec3<f32>,
    plank_on: f32,
    beam_half: vec2<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> wood: WoodShared;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var<uniform> own: WoodOwn;

fn wood_color(p: vec3<f32>) -> vec3<f32> {
    var q = p * wood.scale;
    q.z = q.z / wood.stretch;
    q += wood.seed * vec3(17.13, 31.71, 7.37);
    let bend = vec3(fbm3(q + vec3(1.7, 9.2, 0.0)), fbm3(q + vec3(8.3, 2.8, 0.0)), fbm3(q + vec3(5.1, 4.4, 0.0))) - 0.5;
    q += wood.warp * bend;
    let light = smoothstep(-wood.softness, wood.softness, fbm3(q) - (0.75 - 0.4 * wood.light_amount));
    let dark = smoothstep(-wood.softness, wood.softness, fbm3(q + vec3(41.0, 13.0, 5.0)) - (0.75 - 0.4 * wood.dark_amount));
    let c = mix(wood.base, wood.dark, dark * wood.strength);
    return mix(c, wood.light, light * wood.strength);
}

// The distance around the beam cross-section, starting at the corner (+x, -y), so strokes continue from
// one side to the next.
fn perimeter(p: vec2<f32>) -> f32 {
    let h = own.beam_half;
    if (abs(p.x) / h.x >= abs(p.y) / h.y) {
        if (p.x > 0.0) {
            return p.y + h.y;
        }
        return 3.0 * h.y + 2.0 * h.x - p.y;
    }
    if (p.y > 0.0) {
        return 2.0 * h.y + h.x - p.x;
    }
    return 4.0 * h.y + 3.0 * h.x + p.x;
}

// Each cell holds at most one stroke with a random position, length, width, tilt, and bend. Its width is
// largest in the middle and goes to 0 at both ends.
fn grain_mask(uv: vec2<f32>) -> f32 {
    let cell = floor(uv / wood.grain_cell);
    var mask = 0.0;
    for (var i = -1; i <= 1; i++) {
        for (var j = -1; j <= 1; j++) {
            let c = cell + vec2(f32(i), f32(j));
            let k = vec3(c, wood.grain_seed * 7.31);
            if (hash3(k) > wood.grain_density) {
                continue;
            }
            let center = (c + vec2(hash3(k + 1.1), hash3(k + 2.3))) * wood.grain_cell;
            let len = wood.grain_length * mix(0.6, 1.4, hash3(k + 3.7));
            let half_width = wood.grain_width * mix(0.5, 1.2, hash3(k + 4.9));
            let angle = wood.grain_angle * (2.0 * hash3(k + 6.1) - 1.0);
            let bend = wood.grain_bend * (2.0 * hash3(k + 7.3) - 1.0);
            let d = uv - center;
            let x = cos(angle) * d.x + sin(angle) * d.y;
            var y = -sin(angle) * d.x + cos(angle) * d.y;
            let t = x / (0.5 * len);
            if (abs(t) >= 1.0) {
                continue;
            }
            y -= bend * half_width * 4.0 * (t * t - 0.33);
            let w = half_width * pow(1.0 - t * t, wood.grain_taper);
            mask = max(mask, 1.0 - smoothstep(-wood.grain_softness, wood.grain_softness, abs(y) - w));
        }
    }
    return mask;
}

fn grain_layer(color: vec3<f32>, p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    if (wood.grain_on < 0.5) {
        return color;
    }
    let side = 1.0 - smoothstep(0.5, 0.8, abs(n.z));
    let m = grain_mask(vec2(p.z + own.offset.z, perimeter(p.xy))) * side;
    return mix(color, wood.grain_color, m * wood.grain_strength);
}

// The board number and the distance from the upper edge of the board (object x points down the slope).
fn plank_at(p: vec3<f32>) -> vec2<f32> {
    let s = (p.x + own.beam_half.x) / wood.plank_width;
    return vec2(floor(s), fract(s) * wood.plank_width);
}

fn wood_surface(p: vec3<f32>, n: vec3<f32>, aa: f32) -> vec3<f32> {
    if (own.plank_on < 0.5) {
        return grain_layer(wood_color(p + own.offset), p, n);
    }
    let b = plank_at(p);
    let id = b.x;
    let across = b.y;
    var c = wood_color(p + own.offset + id * vec3(3.17, 5.31, 1.93));
    if (wood.grain_on > 0.5) {
        c = mix(c, wood.grain_color, grain_mask(vec2(p.z + own.offset.z + id * 1.37, across + id * 0.731)) * wood.grain_strength);
    }
    c *= 1.0 + wood.plank_variation * (2.0 * hash3(vec3(id, 3.3, wood.seed)) - 1.0);
    let half_seam = 0.5 * wood.plank_seam;
    let upper = 1.0 - smoothstep(half_seam, half_seam + wood.plank_edge_size, across);
    let lower = smoothstep(wood.plank_width - half_seam - 3.0 * wood.plank_edge_size, wood.plank_width - half_seam, across);
    c = mix(c, c * 1.3 + 0.01, upper * wood.plank_edge_light);
    c = mix(c, c * 0.65, lower * wood.plank_edge_dark);
    let edge = min(across, wood.plank_width - across);
    return mix(c, wood.plank_seam_color, 1.0 - smoothstep(half_seam - aa, half_seam + aa, edge));
}

// Each board on the top face bends a little across its width (curve) and leans a random amount (warp).
fn plank_normal(normal: vec3<f32>, p: vec3<f32>, n: vec3<f32>, tilt_axis: vec3<f32>) -> vec3<f32> {
    if (own.plank_on < 0.5 || abs(n.y) < 0.5) {
        return normal;
    }
    let b = plank_at(p);
    let tilt = wood.plank_curve * (1.0 - 2.0 * b.y / wood.plank_width) + wood.plank_warp * (2.0 * hash3(vec3(b.x, 9.1, wood.seed)) - 1.0);
    return normalize(normal - tilt_axis * tilt);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    let p = local_position(in.instance_index, in.world_position.xyz);
    let aa = fwidth(p.x);
    let n = local_normal(in.instance_index, in.world_normal);
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let color = wood_surface(p, n, aa);
    pbr_input.material.base_color = vec4(color, 1.0);
    pbr_input.N = plank_normal(normalize(pbr_input.world_normal), p, n, world_axis_x(in.instance_index));
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = vec4(out.color.rgb + hemisphere(pbr_input.N, color), out.color.a);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
