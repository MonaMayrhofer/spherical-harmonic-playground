use bevy::{
    app::Plugin,
    asset::embedded_asset,
    ecs::schedule::IntoScheduleConfigs,
    render::{
        Render, RenderApp, RenderSet,
        extract_component::ExtractComponentPlugin,
        render_graph::{RenderGraph, RenderGraphApp, ViewNodeRunner},
    },
};

mod baked_spherical_harmonic;
mod parameters_bind_group;
mod parameters_buffer;
mod pipeline;
mod render_graph;

pub use baked_spherical_harmonic::BakedSphericalHarmonic;

use crate::sph_plugin::sph_baking::{
    parameters_buffer::{
        SphericalHarmonicParametersBindGroup, SphericalHarmonicParametersBuffer,
        prepare_spherical_harmonic_parameter_buffer,
        prepare_spherical_harmonic_parameters_bind_group,
    },
    pipeline::SphericalHarmonicBakingPipeline,
    render_graph::{
        BakeSphericalHarmonicNode, BakeSphericalHarmonics, RunSphericalHarmonicBakingSubGraph,
        collect_bakeable_spherical_harmonics,
    },
};

mod graph {
    use bevy::render::render_graph::{RenderLabel, RenderSubGraph};

    #[derive(Debug, Clone, PartialEq, Eq, Hash, RenderSubGraph)]
    pub struct SphericalHarmonicBakingSubGraph;

    #[derive(Debug, Clone, PartialEq, Eq, Hash, RenderLabel)]
    pub enum SphericalHarmonics {
        RunSphericalHarmonicBakingGraph,
        Bake,
    }
}

pub struct SphBakingPlugin;

impl Plugin for SphBakingPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        embedded_asset!(app, "bake_sph.wgsl");

        app.add_plugins(ExtractComponentPlugin::<BakedSphericalHarmonic>::default());

        {
            let render_app = app.get_sub_app_mut(RenderApp).unwrap();

            render_app.add_systems(
                Render,
                (
                    (collect_bakeable_spherical_harmonics).in_set(RenderSet::ManageViews),
                    (prepare_spherical_harmonic_parameter_buffer)
                        .in_set(RenderSet::PrepareResources),
                    (prepare_spherical_harmonic_parameters_bind_group)
                        .in_set(RenderSet::PrepareBindGroups),
                ),
            );

            let mut graph_3d = render_app.world_mut().resource_mut::<RenderGraph>();

            graph_3d.add_node(
                graph::SphericalHarmonics::RunSphericalHarmonicBakingGraph,
                RunSphericalHarmonicBakingSubGraph,
            );

            render_app.add_render_sub_graph(graph::SphericalHarmonicBakingSubGraph);
            render_app.add_render_graph_node::<ViewNodeRunner<BakeSphericalHarmonicNode>>(
                graph::SphericalHarmonicBakingSubGraph,
                graph::SphericalHarmonics::Bake,
            );
        }
    }

    fn finish(&self, app: &mut bevy::app::App) {
        let render_app = app.get_sub_app_mut(RenderApp).unwrap();
        render_app.init_resource::<BakeSphericalHarmonics>();
        render_app.init_resource::<SphericalHarmonicBakingPipeline>();
        render_app.init_resource::<SphericalHarmonicParametersBuffer>();
    }
}
