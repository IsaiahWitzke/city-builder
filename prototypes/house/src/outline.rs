use bevy::core_pipeline::prepass::ViewPrepassTextures;
use bevy::core_pipeline::tonemapping::tonemapping;
use bevy::core_pipeline::{Core3d, Core3dSystems, FullscreenShader};
use bevy::prelude::*;
use bevy::render::extract_component::{ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin, UniformComponentPlugin};
use bevy::render::render_resource::binding_types::{sampler, texture_2d, texture_depth_2d, uniform_buffer};
use bevy::render::render_resource::*;
use bevy::render::renderer::{RenderContext, RenderDevice, ViewQuery};
use bevy::render::view::ViewTarget;
use bevy::render::{RenderApp, RenderStartup};

use crate::settings::{Settings, linear};

#[derive(Component, Default, Clone, Copy, ExtractComponent, ShaderType)]
#[extract_app(RenderApp)]
pub struct OutlineUniform {
    world_from_clip: Mat4,
    line_color: Vec3,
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

impl OutlineUniform {
    pub fn new(s: &Settings, world_from_clip: Mat4, near: f32, scale_factor: f32, seconds: f32) -> Self {
        let o = &s.outline;
        OutlineUniform {
            world_from_clip,
            line_color: linear(o.color),
            line_width: o.line_width * scale_factor,
            wobble: o.wobble,
            scale: o.wobble_scale,
            time: if o.boil { (seconds * o.boil_fps).floor() * 1.37 } else { 0.0 },
            crease: o.crease,
            depth_edge: o.depth_edge,
            near,
            world_space: if o.world_noise { 1.0 } else { 0.0 },
            fade_start: o.fade_start,
            fade_end: o.fade_end.max(o.fade_start + 0.1),
            on: if o.on { 1.0 } else { 0.0 },
        }
    }
}

pub struct OutlinePlugin;

impl Plugin for OutlinePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((ExtractComponentPlugin::<OutlineUniform>::default(), UniformComponentPlugin::<OutlineUniform>::default()));
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app
            .add_systems(RenderStartup, init_pipeline)
            .add_systems(Core3d, outline.in_set(Core3dSystems::PostProcess).before(tonemapping));
    }
}

#[derive(Resource)]
struct OutlinePipeline {
    layout: BindGroupLayoutDescriptor,
    sampler: Sampler,
    pipeline: CachedRenderPipelineId,
}

fn init_pipeline(mut commands: Commands, device: Res<RenderDevice>, assets: Res<AssetServer>, fullscreen: Res<FullscreenShader>, cache: Res<PipelineCache>) {
    let layout = BindGroupLayoutDescriptor::new(
        "outline_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
                texture_depth_2d(),
                texture_2d(TextureSampleType::Float { filterable: true }),
                uniform_buffer::<OutlineUniform>(true),
            ),
        ),
    );
    let sampler = device.create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..default() });
    let pipeline = cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("outline_pipeline".into()),
        layout: vec![layout.clone()],
        vertex: fullscreen.to_vertex_state(),
        fragment: Some(FragmentState {
            shader: assets.load("shaders/outline.wesl"),
            targets: vec![Some(ColorTargetState { format: TextureFormat::Rgba16Float, blend: None, write_mask: ColorWrites::ALL })],
            ..default()
        }),
        ..default()
    });
    commands.insert_resource(OutlinePipeline { layout, sampler, pipeline });
}

fn outline(
    view: ViewQuery<(&ViewTarget, &ViewPrepassTextures, &OutlineUniform, &DynamicUniformIndex<OutlineUniform>)>,
    pipeline: Option<Res<OutlinePipeline>>,
    cache: Res<PipelineCache>,
    uniforms: Res<ComponentUniforms<OutlineUniform>>,
    device: Res<RenderDevice>,
    mut ctx: RenderContext,
) {
    let Some(pipeline) = pipeline else { return };
    let (target, prepass, settings, index) = view.into_inner();
    if settings.on < 0.5 {
        return;
    }
    let (Some(depth), Some(normal)) = (prepass.depth_only_view(), prepass.normal_view()) else { return };
    let Some(render_pipeline) = cache.get_render_pipeline(pipeline.pipeline) else { return };
    let Some(binding) = uniforms.uniforms().binding() else { return };
    let post = target.post_process_write();
    let bind_group = device.create_bind_group(
        "outline_bind_group",
        &cache.get_bind_group_layout(&pipeline.layout),
        &BindGroupEntries::sequential((post.source, &pipeline.sampler, depth, normal, binding)),
    );
    let mut pass = ctx.command_encoder().begin_render_pass(&RenderPassDescriptor {
        label: Some("outline_pass"),
        color_attachments: &[Some(RenderPassColorAttachment { view: post.destination, depth_slice: None, resolve_target: None, ops: Operations::default() })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_pipeline(render_pipeline);
    pass.set_bind_group(0, &bind_group, &[index.index()]);
    pass.draw(0..3, 0..1);
}
