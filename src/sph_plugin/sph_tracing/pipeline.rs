use bevy::{
    asset::{AssetServer, Handle},
    core_pipeline::{
        core_3d::CORE_3D_DEPTH_FORMAT, fullscreen_vertex_shader::fullscreen_shader_vertex_state,
    },
    ecs::{resource::Resource, world::FromWorld},
    image::BevyDefault,
    render::render_resource::{
        BindGroupLayout, ColorTargetState, ColorWrites, CompareFunction, DepthStencilState,
        FragmentState, MultisampleState, PrimitiveState, RenderPipelineDescriptor, Shader,
        SpecializedRenderPipeline, TextureFormat,
    },
    utils::default,
};

use crate::sph_plugin::{
    sph_tracing::sample_baked_harmonic_bind_group::{self, SampleBakedHarmonicBindGroupLayout},
    view_bind_group::ViewBindGroupLayout,
};

#[derive(Resource)]
pub struct TraceSphericalHarmonicsPipeline {
    pub shader: Handle<Shader>,
    pub view_bind_group_layout: ViewBindGroupLayout,
    pub sample_baked_harmonic_bind_group_layout: SampleBakedHarmonicBindGroupLayout,
}

impl FromWorld for TraceSphericalHarmonicsPipeline {
    fn from_world(world: &mut bevy::ecs::world::World) -> Self {
        let asset_server = world.get_resource::<AssetServer>().unwrap();
        let shader =
            asset_server.load("embedded://sph_playground/sph_plugin/sph_tracing/trace_sph.wgsl");

        let view_bind_group_layout = world.get_resource::<ViewBindGroupLayout>().unwrap();
        let sample_baked_harmonic_bind_group_layout = world
            .get_resource::<SampleBakedHarmonicBindGroupLayout>()
            .unwrap();

        Self {
            shader,
            view_bind_group_layout: view_bind_group_layout.clone(),
            sample_baked_harmonic_bind_group_layout: sample_baked_harmonic_bind_group_layout
                .clone(),
        }
    }
}

impl SpecializedRenderPipeline for TraceSphericalHarmonicsPipeline {
    type Key = ();

    fn specialize(
        &self,
        key: Self::Key,
    ) -> bevy::render::render_resource::RenderPipelineDescriptor {
        RenderPipelineDescriptor {
            label: Some("trace_spherical_harmonics".into()),
            layout: vec![
                self.view_bind_group_layout.0.clone(),
                self.sample_baked_harmonic_bind_group_layout.0.clone(),
            ],
            push_constant_ranges: vec![],
            vertex: fullscreen_shader_vertex_state(),
            fragment: Some(FragmentState {
                shader: self.shader.clone(),
                shader_defs: vec![],
                entry_point: "fragment".into(),
                targets: vec![Some(ColorTargetState {
                    format: TextureFormat::bevy_default(),
                    blend: None,
                    write_mask: ColorWrites::all(),
                })],
            }),
            primitive: PrimitiveState::default(),
            depth_stencil: Some(DepthStencilState {
                format: CORE_3D_DEPTH_FORMAT,
                depth_write_enabled: true,
                depth_compare: CompareFunction::GreaterEqual,
                stencil: default(),
                bias: default(),
            }),
            multisample: MultisampleState::default(),
            zero_initialize_workgroup_memory: false,
        }
    }
}
