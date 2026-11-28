import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};
import super::pbr_common::{local_position, local_normal, world_axis_x, world_axis_z, hemisphere};
import super::tile_common::{tile, find_tile, line_width, is_cut, tile_surface, tile_normal};

// The cut uses the face normal from derivatives, the same test as the prepass, so both passes cut the same
// pixels. The color uses the vertex normal, as in the web version.
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    let p = local_position(in.instance_index, in.world_position.xyz);
    let uv = vec2(p.z, p.x);
    let px = max(fwidth(uv.x), fwidth(uv.y));
    let face = normalize(cross(dpdx(p), dpdy(p)));
    let n = local_normal(in.instance_index, in.world_normal);
    let top = abs(n.y) > 0.5;
    let face_top = abs(face.y) > 0.5;

    var pbr_input = pbr_input_from_standard_material(in, is_front);
    var normal = normalize(pbr_input.world_normal);
    var color = tile.color * 0.7;
    if (top || face_top) {
        let hit = find_tile(uv);
        let w = line_width(uv, px);
        if (face_top && is_cut(hit, px, w)) {
            discard;
        }
        if (top) {
            color = tile_surface(uv, px, hit, w);
            normal = tile_normal(normal, hit, world_axis_z(in.instance_index), world_axis_x(in.instance_index));
        }
    }
    pbr_input.material.base_color = vec4(color, 1.0);
    pbr_input.N = normal;
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = vec4(out.color.rgb + hemisphere(pbr_input.N, color), out.color.a);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
