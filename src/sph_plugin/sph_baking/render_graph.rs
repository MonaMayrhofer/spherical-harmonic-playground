use bevy::{
    color::LinearRgba,
    ecs::{
        entity::Entity,
        query::{QueryItem, With},
        resource::Resource,
        system::{Query, ResMut},
        world::World,
    },
    log::info,
    render::{
        render_asset::RenderAssets,
        render_graph::{Node, NodeRunError, RenderGraphContext, ViewNode},
        render_resource::{
            LoadOp, Operations, PipelineCache, RenderPassColorAttachment, RenderPassDescriptor,
            StoreOp,
        },
        renderer::RenderContext,
        texture::GpuImage,
    },
};

use crate::sph_plugin::sph_baking::{
    BakedSphericalHarmonic, graph::SphericalHarmonicBakingSubGraph,
    parameters_buffer::SphericalHarmonicParametersBindGroup,
    pipeline::SphericalHarmonicBakingPipeline,
};

#[derive(Resource, Default)]
pub struct BakeSphericalHarmonics {
    pub entities: Vec<Entity>,
}

#[derive(Default)]
pub struct RunSphericalHarmonicBakingSubGraph;

impl Node for RunSphericalHarmonicBakingSubGraph {
    fn run<'w>(
        &self,
        graph: &mut RenderGraphContext,
        _render_context: &mut RenderContext<'w>,
        world: &'w World,
    ) -> Result<(), NodeRunError> {
        let harmonics = world.resource::<BakeSphericalHarmonics>();

        for e in harmonics.entities.iter() {
            graph.run_sub_graph(SphericalHarmonicBakingSubGraph, vec![], Some(*e))?;
        }
        Ok(())
    }
}

pub fn collect_bakeable_spherical_harmonics(
    mut collected: ResMut<BakeSphericalHarmonics>,
    extracted: Query<Entity, With<BakedSphericalHarmonic>>,
) {
    collected.entities = extracted.iter().collect();
}

#[derive(Default)]
pub struct BakeSphericalHarmonicNode;

impl ViewNode for BakeSphericalHarmonicNode {
    type ViewQuery = (&'static BakedSphericalHarmonic,);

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

        let pipeline_id = world
            .get_resource::<SphericalHarmonicBakingPipeline>()
            .unwrap();
        let pipeline_cache = world.get_resource::<PipelineCache>().unwrap();
        let Some(pipeline) = pipeline_cache.get_render_pipeline(pipeline_id.pipeline) else {
            return Ok(());
        };

        let bind_group = world
            .get_resource::<SphericalHarmonicParametersBindGroup>()
            .unwrap();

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

            pass.set_bind_group(0, &bind_group.0, &[0]);

            pass.set_pipeline(pipeline);

            pass.draw(0..3, 0..1);
        }
        Ok(())
    }
}
