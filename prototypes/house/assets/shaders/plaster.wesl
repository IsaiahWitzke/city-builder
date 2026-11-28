// Painted lime plaster on flat panels in the object x (across) / y (up) plane. Soft blotches, faint vertical
// smudges, and a painted shadow along the panel edges. The panel edges come in as lines, so the shadow is
// exact for any convex panel.
import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};
import super::noise::fbm3;
import super::pbr_common::{local_position, hemisphere};

struct PlasterShared {
    base: vec3<f32>,
    strength: f32,
    light: vec3<f32>,
    scale: f32,
    dark: vec3<f32>,
    light_amount: f32,
    edge_color: vec3<f32>,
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

struct PlasterOwn {
    edges: array<vec4<f32>, 6>,
    offset: vec2<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> plaster: PlasterShared;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var<uniform> own: PlasterOwn;

// The distance to the nearest panel edge, divided by a factor for the edge type.
fn edge_distance(p: vec2<f32>) -> f32 {
    var d = 100.0;
    for (var i = 0; i < 6; i++) {
        let e = own.edges[i];
        if (e.w < 0.0) {
            continue;
        }
        var factor = 0.6;
        if (e.w < 0.5) {
            factor = plaster.edge_bottom;
        } else if (e.w < 1.5) {
            factor = 1.0;
        }
        d = min(d, (dot(p, e.xy) + e.z) / factor);
    }
    return d;
}

fn plaster_color(p: vec3<f32>) -> vec3<f32> {
    let seed = plaster.seed * vec3(13.7, 7.1, 29.3) + vec3(own.offset, 0.0);
    var q = vec3(p.x, p.y, 0.0) * plaster.scale + seed;
    q += plaster.warp * (vec3(fbm3(q + vec3(2.1, 8.4, 0.0)), fbm3(q + vec3(6.7, 1.3, 0.0)), 0.0) - 0.5);
    let light = smoothstep(-plaster.softness, plaster.softness, fbm3(q) - (0.75 - 0.4 * plaster.light_amount));
    let dark = smoothstep(-plaster.softness, plaster.softness, fbm3(q + vec3(37.0, 11.0, 0.0)) - (0.75 - 0.4 * plaster.dark_amount));
    var c = mix(plaster.base, plaster.dark, dark * plaster.strength);
    c = mix(c, plaster.light, light * plaster.strength);

    let streak = fbm3(vec3(p.x * plaster.streak_scale, p.y * plaster.streak_scale / plaster.streak_stretch, 0.0) + seed * 0.5) - 0.5;
    c *= 1.0 + streak * plaster.streak;

    let jitter = (fbm3(vec3(p.x, p.y, 0.0) * 9.0 + seed) - 0.5) * plaster.edge_size;
    let shade = 1.0 - smoothstep(0.0, plaster.edge_size, edge_distance(p.xy) + jitter);
    return mix(c, plaster.edge_color, shade * plaster.edge);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    let p = local_position(in.instance_index, in.world_position.xyz);
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let color = plaster_color(p);
    pbr_input.material.base_color = vec4(color, 1.0);
    pbr_input.N = normalize(pbr_input.world_normal);
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = vec4(out.color.rgb + hemisphere(pbr_input.N, color), out.color.a);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
