use bevy::{
    asset::{AssetServer, Handle},
    core_pipeline::fullscreen_vertex_shader::fullscreen_shader_vertex_state,
    ecs::{
        resource::Resource,
        world::{FromWorld, World},
    },
    render::{
        render_resource::{
            BindGroupLayout, BindGroupLayoutEntries, CachedRenderPipelineId, ColorTargetState,
            ColorWrites, FragmentState, MultisampleState, PipelineCache, PrimitiveState,
            RenderPipelineDescriptor, Shader, ShaderStages, TextureFormat,
            binding_types::{storage_buffer_read_only, uniform_buffer},
        },
        renderer::RenderDevice,
    },
};

use crate::sph_plugin::sph_baking::parameters_buffer::gpu;

#[derive(Resource)]
pub struct SphericalHarmonicBakingPipeline {
    pub layout: BindGroupLayout,
    pub shader: Handle<Shader>,
    pub pipeline: CachedRenderPipelineId,
}

impl FromWorld for SphericalHarmonicBakingPipeline {
    fn from_world(world: &mut World) -> Self {
        let server = world.get_resource_mut::<AssetServer>().unwrap();

        let shader = server.load("embedded://sph_playground/sph_plugin/sph_baking/bake_sph.wgsl");

        let render_device = world.get_resource_mut::<RenderDevice>().unwrap();

        let layout = render_device.create_bind_group_layout(
            "spherical_harmonic_baking_pipeline_layout",
            &BindGroupLayoutEntries::sequential(
                ShaderStages::FRAGMENT,
                (uniform_buffer::<gpu::SphericalHarmonicParameters>(true),),
            ),
        );

        let pipeline_cache = world.get_resource_mut::<PipelineCache>().unwrap();

        let pipeline = pipeline_cache.queue_render_pipeline(RenderPipelineDescriptor {
            label: Some("spherical_harmonic_baking_pipeline".into()),
            layout: vec![layout.clone()],
            push_constant_ranges: vec![],
            vertex: fullscreen_shader_vertex_state(),
            fragment: Some(FragmentState {
                shader: shader.clone(),
                shader_defs: vec![],
                entry_point: "fragment".into(),
                targets: vec![Some(ColorTargetState {
                    format: TextureFormat::R32Float,
                    blend: None,
                    write_mask: ColorWrites::all(),
                })],
            }),
            primitive: PrimitiveState::default(),
            depth_stencil: None,
            multisample: MultisampleState::default(),
            zero_initialize_workgroup_memory: false,
        });

        Self {
            layout,
            shader,
            pipeline,
        }
    }
}
