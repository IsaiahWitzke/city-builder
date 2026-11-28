// The prepass cuts the same pixels as the main pass. For the outline, a row strip writes the object up axis
// as its normal, so the steps between tile rows do not become outline lines; the tile shader draws its own,
// lighter lines.
import bevy_pbr::prepass::io::{VertexOutput, FragmentOutput};
import super::pbr_common::{local_position, world_axis_y};
import super::tile_common::{own, find_tile, line_width, is_cut};

fn cut(in: VertexOutput) -> bool {
    let p = local_position(in.instance_index, in.world_position.xyz);
    let uv = vec2(p.z, p.x);
    let px = max(fwidth(uv.x), fwidth(uv.y));
    let face = normalize(cross(dpdx(p), dpdy(p)));
    if (abs(face.y) <= 0.5) {
        return false;
    }
    return is_cut(find_tile(uv), px, line_width(uv, px));
}

@if(PREPASS_FRAGMENT)
@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    if (cut(in)) {
        discard;
    }
    var out: FragmentOutput;
    @if(NORMAL_PREPASS) {
        var normal = normalize(in.world_normal);
        if (own.row_mode > 0.5) {
            normal = world_axis_y(in.instance_index);
        }
        out.normal = vec4(normal * 0.5 + vec3(0.5), 1.0);
    }
    return out;
}
@else
@fragment
fn fragment(in: VertexOutput) {
    if (cut(in)) {
        discard;
    }
}
