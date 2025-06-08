use bevy::{
    app::Plugin,
    asset::{AssetId, embedded_asset},
    core_pipeline::core_3d::{Opaque3d, Opaque3dBatchSetKey, Opaque3dBinKey},
    ecs::{
        component::Tick,
        entity::Entity,
        query::{ROQueryItem, With},
        schedule::IntoScheduleConfigs,
        system::{
            Local, Query, Res, ResMut, SystemParamItem,
            lifetimeless::{Read, SRes},
        },
    },
    render::{
        Render, RenderApp, RenderSet,
        mesh::Mesh,
        render_phase::{
            AddRenderCommand, BinnedRenderPhaseType, DrawFunctions, InputUniformIndex, PhaseItem,
            RenderCommand, RenderCommandResult, SetItemPipeline, TrackedRenderPass,
            ViewBinnedRenderPhases,
        },
        render_resource::{PipelineCache, SpecializedRenderPipelines},
        sync_world::MainEntity,
        view::{ExtractedView, Msaa, RenderVisibleEntities, ViewUniformOffset},
    },
    utils::default,
};

use crate::sph_plugin::{
    sph_baking::BakedSphericalHarmonic,
    sph_tracing::{
        pipeline::TraceSphericalHarmonicsPipeline,
        sample_baked_harmonic_bind_group::{
            SampleBakedHarmonicBindGroup, SampleBakedHarmonicBindGroupLayout,
            prepare_sample_baked_harmonic_bind_groups,
        },
    },
    spherical_harmonic::SphericalHarmonicParameters,
    view_bind_group::{SetViewUniformBindGroup, ViewBindGroupPlugin, ViewUniformsBindGroup},
};

mod pipeline;
mod sample_baked_harmonic_bind_group;

pub struct SphTracingPlugin;

impl Plugin for SphTracingPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        embedded_asset!(app, "trace_sph.wgsl");
        {
            let render_app = app.get_sub_app_mut(RenderApp).unwrap();

            render_app
                .init_resource::<SpecializedRenderPipelines<TraceSphericalHarmonicsPipeline>>();
            render_app.add_render_command::<Opaque3d, DrawTracedSphericalHarmonicsCommands>();
            render_app.add_systems(
                Render,
                (
                    (queue_traced_spherical_harmonics.in_set(RenderSet::Queue)),
                    (prepare_sample_baked_harmonic_bind_groups
                        .in_set(RenderSet::PrepareBindGroups)),
                ),
            );
        }
    }
    fn finish(&self, app: &mut bevy::app::App) {
        let render_app = app.get_sub_app_mut(RenderApp).unwrap();
        render_app.init_resource::<SampleBakedHarmonicBindGroupLayout>();
        render_app.init_resource::<TraceSphericalHarmonicsPipeline>();
    }
}

type DrawTracedSphericalHarmonicsCommands = (
    SetItemPipeline,
    SetViewUniformBindGroup<0>,
    TraceSphericalHarmonics,
);

struct TraceSphericalHarmonics;

impl<P> RenderCommand<P> for TraceSphericalHarmonics
where
    P: PhaseItem,
{
    type Param = ();

    type ViewQuery = ();

    type ItemQuery = (Read<SampleBakedHarmonicBindGroup>);

    fn render<'w>(
        item: &P,
        (): ROQueryItem<'w, Self::ViewQuery>,
        entity: Option<ROQueryItem<'w, Self::ItemQuery>>,
        (): SystemParamItem<'w, '_, Self::Param>,
        pass: &mut TrackedRenderPass<'w>,
    ) -> RenderCommandResult {
        let (sample_baked_harmonic_bind_group) = entity.unwrap();
        pass.set_bind_group(1, &sample_baked_harmonic_bind_group.0, &[]);

        pass.draw(0..3, 0..1);

        RenderCommandResult::Success
    }
}

/// A render-world system that enqueues the entity with custom rendering into
/// the opaque render phases of each view.
fn queue_traced_spherical_harmonics(
    pipeline_cache: Res<PipelineCache>,
    custom_phase_pipeline: Res<TraceSphericalHarmonicsPipeline>,
    mut opaque_render_phases: ResMut<ViewBinnedRenderPhases<Opaque3d>>,
    opaque_draw_functions: Res<DrawFunctions<Opaque3d>>,
    mut specialized_render_pipelines: ResMut<
        SpecializedRenderPipelines<TraceSphericalHarmonicsPipeline>,
    >,
    views: Query<(&ExtractedView, &RenderVisibleEntities)>,
    spherical_harmonics: Query<(Entity, &MainEntity), With<BakedSphericalHarmonic>>,
    mut next_tick: Local<Tick>,
) {
    let draw_traced_spherical_harmonics = opaque_draw_functions
        .read()
        .id::<DrawTracedSphericalHarmonicsCommands>();

    for (view, view_visible_entities) in views.iter() {
        let Some(opaque_phase) = opaque_render_phases.get_mut(&view.retained_view_entity) else {
            continue;
        };

        //TODO Check visibility
        //for &entity in view_visible_entities.get::<CustomRenderedEntity>().iter() {
        for (entity, &main_entity) in spherical_harmonics.iter() {
            let entity = (entity, main_entity);
            let pipeline_id = specialized_render_pipelines.specialize(
                &pipeline_cache,
                &custom_phase_pipeline,
                (),
            );

            // Bump the change tick in order to force Bevy to rebuild the bin.
            let this_tick = next_tick.get() + 1;
            next_tick.set(this_tick);

            // Add the custom render item. We use the
            // [`BinnedRenderPhaseType::NonMesh`] type to skip the special
            // handling that Bevy has for meshes (preprocessing, indirect
            // draws, etc.)
            //
            // The asset ID is arbitrary; we simply use [`AssetId::invalid`],
            // but you can use anything you like. Note that the asset ID need
            // not be the ID of a [`Mesh`].
            opaque_phase.add(
                Opaque3dBatchSetKey {
                    draw_function: draw_traced_spherical_harmonics,
                    pipeline: pipeline_id,
                    material_bind_group_index: None,
                    lightmap_slab: None,
                    vertex_slab: default(),
                    index_slab: None,
                },
                Opaque3dBinKey {
                    asset_id: AssetId::<Mesh>::invalid().untyped(),
                },
                entity,
                InputUniformIndex::default(),
                BinnedRenderPhaseType::NonMesh,
                *next_tick,
            );
        }
    }
}
