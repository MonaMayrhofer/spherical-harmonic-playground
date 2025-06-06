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
mod render_graph;

pub use baked_spherical_harmonic::SphericalHarmonicTexture;

use crate::sph_plugin::sph_baking::render_graph::{
    ExtractedSphericalHarmonics, RunSphericalHarmonicsSubGraph, SphericalHarmonicPipeline,
    SphericalHarmonicRenderTexturesNode, collect_extracted_spherical_harmonics,
};

mod graph {
    use bevy::render::render_graph::{RenderLabel, RenderSubGraph};

    #[derive(Debug, Clone, PartialEq, Eq, Hash, RenderSubGraph)]
    pub struct SphericalHarmonicsSubGraph;

    #[derive(Debug, Clone, PartialEq, Eq, Hash, RenderLabel)]
    pub enum SphericalHarmonics {
        RunSphericalHarmonicsGraph,
        RenderTextures,
    }
}

pub struct SphBakingPlugin;

impl Plugin for SphBakingPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        embedded_asset!(app, "sph_to_texture.wgsl");

        app.add_plugins(ExtractComponentPlugin::<SphericalHarmonicTexture>::default());

        {
            let render_app = app.get_sub_app_mut(RenderApp).unwrap();

            render_app.add_systems(
                Render,
                (collect_extracted_spherical_harmonics).in_set(RenderSet::ManageViews),
            );

            let mut graph_3d = render_app.world_mut().resource_mut::<RenderGraph>();

            graph_3d.add_node(
                graph::SphericalHarmonics::RunSphericalHarmonicsGraph,
                RunSphericalHarmonicsSubGraph,
            );

            render_app.add_render_sub_graph(graph::SphericalHarmonicsSubGraph);
            render_app
                .add_render_graph_node::<ViewNodeRunner<SphericalHarmonicRenderTexturesNode>>(
                    graph::SphericalHarmonicsSubGraph,
                    graph::SphericalHarmonics::RenderTextures,
                );
        }
    }

    fn finish(&self, app: &mut bevy::app::App) {
        let render_app = app.get_sub_app_mut(RenderApp).unwrap();
        render_app.init_resource::<ExtractedSphericalHarmonics>();
        render_app.init_resource::<SphericalHarmonicPipeline>();
    }
}
