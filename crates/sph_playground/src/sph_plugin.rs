use bevy::{
    app::{Plugin, Startup},
    asset::{AssetServer, Assets, Handle, RenderAssetUsages, embedded_asset},
    color::{Color, Gray, LinearRgba},
    core_pipeline::fullscreen_vertex_shader::fullscreen_shader_vertex_state,
    ecs::{
        component::Component,
        entity::Entity,
        query::{self, QueryItem, With},
        resource::Resource,
        schedule::IntoScheduleConfigs,
        system::{Commands, Query, ResMut},
        world::{FromWorld, World},
    },
    image::Image,
    log::info,
    math::FloatOrd,
    render::{
        Render, RenderApp, RenderSet,
        camera::{CameraRenderGraph, ImageRenderTarget, NormalizedRenderTarget},
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        render_asset::RenderAssets,
        render_graph::{
            Node, NodeRunError, RenderGraph, RenderGraphApp, RenderGraphContext, RenderSubGraph,
            ViewNode, ViewNodeRunner,
        },
        render_resource::{
            BindGroupLayout, BindGroupLayoutEntries, CachedRenderPipelineId, ColorTargetState,
            ColorWrites, Extent3d, FragmentState, LoadOp, MultisampleState, Operations, Pipeline,
            PipelineCache, PrimitiveState, RawRenderPipelineDescriptor, RenderPassColorAttachment,
            RenderPassDescriptor, RenderPipelineDescriptor, Shader, ShaderStages,
            SpecializedRenderPipeline, StoreOp, TextureDescriptor, TextureDimension, TextureFormat,
            TextureUsages, VertexState,
        },
        renderer::{RenderContext, RenderDevice},
        texture::GpuImage,
    },
    utils::default,
};
use bevy_egui::EguiUserTextures;

use crate::sph_plugin::graph::SphericalHarmonicsSubGraph;

pub struct SphPlugin;

impl Plugin for SphPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        embedded_asset!(app, "sph_to_texture.wgsl");

        app.add_systems(Startup, setup_sph);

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

#[derive(Resource, Default)]
pub struct ExtractedSphericalHarmonics {
    pub entities: Vec<Entity>,
}

#[derive(Default)]
struct RunSphericalHarmonicsSubGraph;

impl Node for RunSphericalHarmonicsSubGraph {
    fn run<'w>(
        &self,
        graph: &mut RenderGraphContext,
        render_context: &mut RenderContext<'w>,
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
    extracted: Query<(Entity), With<SphericalHarmonicTexture>>,
) {
    collected.entities = extracted.iter().collect();
}

#[derive(Default)]
struct SphericalHarmonicRenderTexturesNode;

impl ViewNode for SphericalHarmonicRenderTexturesNode {
    type ViewQuery = (&'static SphericalHarmonicTexture);

    fn run<'w>(
        &self,
        graph: &mut RenderGraphContext,
        render_context: &mut RenderContext<'w>,
        (spherical_harmonic_texture): QueryItem<'w, Self::ViewQuery>,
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

#[derive(Component, ExtractComponent, Clone)]
pub struct SphericalHarmonicTexture {
    pub image: Handle<Image>,
}

fn setup_sph(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,

    mut egui_user_textures: ResMut<EguiUserTextures>,
) {
    let size = Extent3d {
        width: 1000,
        height: 500,
        depth_or_array_layers: 1,
    };
    let mut image = Image {
        texture_descriptor: TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::R32Float,
            usage: TextureUsages::TEXTURE_BINDING
                | TextureUsages::COPY_DST
                | TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        },
        asset_usage: RenderAssetUsages::all(),
        ..default()
    };
    // fill image.data with zeroes
    image.resize(size);

    let image = images.add(image);

    egui_user_textures.add_image(image.clone());

    commands.spawn((SphericalHarmonicTexture { image },));
}
