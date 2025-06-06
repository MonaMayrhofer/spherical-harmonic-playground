use bevy::{
    asset::{AssetServer, Handle},
    color::LinearRgba,
    core_pipeline::fullscreen_vertex_shader::fullscreen_shader_vertex_state,
    ecs::{
        entity::Entity,
        query::{QueryItem, With},
        resource::Resource,
        system::{Query, ResMut},
        world::{FromWorld, World},
    },
    log::info,
    render::{
        render_asset::RenderAssets,
        render_graph::{Node, NodeRunError, RenderGraphContext, ViewNode},
        render_resource::{
            BindGroupLayout, BindGroupLayoutEntries, CachedRenderPipelineId, ColorTargetState,
            ColorWrites, FragmentState, LoadOp, MultisampleState, Operations, PipelineCache,
            PrimitiveState, RenderPassColorAttachment, RenderPassDescriptor,
            RenderPipelineDescriptor, Shader, ShaderStages, StoreOp, TextureFormat,
        },
        renderer::{RenderContext, RenderDevice},
        texture::GpuImage,
    },
};

use crate::sph_plugin::sph_baking::{SphericalHarmonicTexture, graph::SphericalHarmonicsSubGraph};

#[derive(Resource, Default)]
pub struct ExtractedSphericalHarmonics {
    pub entities: Vec<Entity>,
}

#[derive(Default)]
pub struct RunSphericalHarmonicsSubGraph;

impl Node for RunSphericalHarmonicsSubGraph {
    fn run<'w>(
        &self,
        graph: &mut RenderGraphContext,
        _render_context: &mut RenderContext<'w>,
        world: &'w World,
    ) -> Result<(), NodeRunError> {
        let harmonics = world.resource::<ExtractedSphericalHarmonics>();

        for e in harmonics.entities.iter() {
            graph.run_sub_graph(SphericalHarmonicsSubGraph, vec![], Some(*e))?;
        }
        Ok(())
    }
}

pub fn collect_extracted_spherical_harmonics(
    mut collected: ResMut<ExtractedSphericalHarmonics>,
    extracted: Query<Entity, With<SphericalHarmonicTexture>>,
) {
    collected.entities = extracted.iter().collect();
}

#[derive(Default)]
pub struct SphericalHarmonicRenderTexturesNode;

impl ViewNode for SphericalHarmonicRenderTexturesNode {
    type ViewQuery = (&'static SphericalHarmonicTexture,);

    fn run<'w>(
        &self,
        _graph: &mut RenderGraphContext,
        render_context: &mut RenderContext<'w>,
        (spherical_harmonic_texture,): QueryItem<'w, Self::ViewQuery>,
        world: &'w World,
    ) -> Result<(), NodeRunError> {
        let command_encoder = render_context.command_encoder();

        let images = world.get_resource::<RenderAssets<GpuImage>>().unwrap();
        let Some(render_target) = images.get(&spherical_harmonic_texture.image) else {
            info!("Spherical harmonic texture image not yet ready.");
            return Ok(());
        };

        let pipeline_id = world.get_resource::<SphericalHarmonicPipeline>().unwrap();
        let pipeline_cache = world.get_resource::<PipelineCache>().unwrap();
        let Some(pipeline) = pipeline_cache.get_render_pipeline(pipeline_id.pipeline) else {
            return Ok(());
        };

        {
            let mut pass = command_encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("render_spherical_harmonic_texture"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &render_target.texture_view,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(LinearRgba::BLACK.into()),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            pass.set_pipeline(pipeline);

            pass.draw(0..3, 0..1);
        }
        Ok(())
    }
}

#[derive(Resource)]
pub struct SphericalHarmonicPipeline {
    layout: BindGroupLayout,
    shader: Handle<Shader>,
    pipeline: CachedRenderPipelineId,
}

impl FromWorld for SphericalHarmonicPipeline {
    fn from_world(world: &mut World) -> Self {
        let server = world.get_resource_mut::<AssetServer>().unwrap();

        let shader = server.load("embedded://sph_playground/sph_to_texture.wgsl");

        let render_device = world.get_resource_mut::<RenderDevice>().unwrap();

        let layout = render_device.create_bind_group_layout(
            "spherical_harmonic_pipeline_layout",
            &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, []),
        );

        let pipeline_cache = world.get_resource_mut::<PipelineCache>().unwrap();

        let pipeline = pipeline_cache.queue_render_pipeline(RenderPipelineDescriptor {
            label: Some("spherical_harmonic_pipeline".into()),
            layout: vec![],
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
