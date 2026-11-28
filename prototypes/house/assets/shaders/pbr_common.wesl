import bevy_pbr::render::{
    mesh_view_bindings::view,
    mesh_functions::{get_world_from_local, get_local_from_world},
};

// The three.js HemisphereLight('#dfe8f5', '#8d8a86', 1.3) of the web prototype, in linear color.
const SKY: vec3<f32> = vec3<f32>(0.7379, 0.8070, 0.8904);
const GROUND: vec3<f32> = vec3<f32>(0.2664, 0.2542, 0.2384);
const HEMISPHERE_INTENSITY: f32 = 1.3;
const PI: f32 = 3.14159265;

fn hemisphere(n: vec3<f32>, albedo: vec3<f32>) -> vec3<f32> {
    let irradiance = mix(GROUND, SKY, 0.5 * n.y + 0.5) * HEMISPHERE_INTENSITY;
    return irradiance * albedo / PI * view.exposure;
}

fn local_position(instance: u32, world: vec3<f32>) -> vec3<f32> {
    return (get_local_from_world(instance) * vec4(world, 1.0)).xyz;
}

fn local_normal(instance: u32, world_normal: vec3<f32>) -> vec3<f32> {
    let m = get_world_from_local(instance);
    return normalize(transpose(mat3x3<f32>(m[0].xyz, m[1].xyz, m[2].xyz)) * world_normal);
}

fn world_axis_x(instance: u32) -> vec3<f32> {
    return normalize(get_world_from_local(instance)[0].xyz);
}

fn world_axis_y(instance: u32) -> vec3<f32> {
    return normalize(get_world_from_local(instance)[1].xyz);
}

fn world_axis_z(instance: u32) -> vec3<f32> {
    return normalize(get_world_from_local(instance)[2].xyz);
}
