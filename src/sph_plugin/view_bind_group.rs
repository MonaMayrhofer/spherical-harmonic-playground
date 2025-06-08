use bevy::{
    app::Plugin,
    ecs::{
        query::ROQueryItem,
        schedule::IntoScheduleConfigs,
        system::{
            SystemParamItem,
            lifetimeless::{Read, SRes},
        },
    },
    prelude::{Commands, FromWorld, Res, Resource},
    render::{
        Render, RenderApp, RenderSet,
        render_phase::{PhaseItem, RenderCommand, RenderCommandResult, TrackedRenderPass},
        render_resource::{
            BindGroup, BindGroupEntries, BindGroupLayout, BindGroupLayoutEntries, ShaderStages,
            binding_types::uniform_buffer,
        },
        renderer::RenderDevice,
        view::{ViewUniform, ViewUniformOffset, ViewUniforms},
    },
};

pub struct ViewBindGroupPlugin;
impl Plugin for ViewBindGroupPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        let render_app = app.get_sub_app_mut(RenderApp).unwrap();
        render_app.add_systems(
            Render,
            (prepare_view_bind_group).in_set(RenderSet::PrepareBindGroups),
        );
    }
    fn finish(&self, app: &mut bevy::app::App) {
        let render_app = app.get_sub_app_mut(RenderApp).unwrap();
        render_app.init_resource::<ViewBindGroupLayout>();
    }
}

#[derive(Resource, Clone)]
pub struct ViewBindGroupLayout(pub BindGroupLayout);

impl FromWorld for ViewBindGroupLayout {
    fn from_world(world: &mut bevy::prelude::World) -> Self {
        let render_device = world.resource::<RenderDevice>();
        let layout = render_device.create_bind_group_layout(
            "view_bind_group_layout",
            &BindGroupLayoutEntries::single(
                ShaderStages::COMPUTE | ShaderStages::VERTEX | ShaderStages::FRAGMENT,
                uniform_buffer::<ViewUniform>(true),
            ),
        );
        Self(layout)
    }
}

//TODO Rename this to ViewUniformsBindGroup
#[derive(Resource)]
pub struct ViewUniformsBindGroup(pub BindGroup);

pub fn prepare_view_bind_group(
    mut commands: Commands,
    view_uniforms: Res<ViewUniforms>,
    render_device: Res<RenderDevice>,
    layout: Res<ViewBindGroupLayout>,
) {
    let view_bind_group = render_device.create_bind_group(
        "view_bind_group",
        &layout.0,
        &BindGroupEntries::single(view_uniforms.uniforms.binding().unwrap()),
    );
    commands.insert_resource(ViewUniformsBindGroup(view_bind_group));
}

pub struct SetViewUniformBindGroup<const N: usize>;

impl<P, const N: usize> RenderCommand<P> for SetViewUniformBindGroup<N>
where
    P: PhaseItem,
{
    type Param = (SRes<ViewUniformsBindGroup>,);

    type ViewQuery = (Read<ViewUniformOffset>,);

    type ItemQuery = ();

    fn render<'w>(
        _item: &P,
        (view_uniform_offset,): ROQueryItem<'w, Self::ViewQuery>,
        _entity: Option<ROQueryItem<'w, Self::ItemQuery>>,
        (view_uniform_bind_group,): SystemParamItem<'w, '_, Self::Param>,
        pass: &mut TrackedRenderPass<'w>,
    ) -> RenderCommandResult {
        pass.set_bind_group(
            N,
            &view_uniform_bind_group.into_inner().0,
            &[view_uniform_offset.offset],
        );

        RenderCommandResult::Success
    }
}
