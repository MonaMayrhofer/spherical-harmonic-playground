use bevy::{
    ecs::{
        component::Component,
        entity::Entity,
        resource::Resource,
        system::{Commands, Query, Res},
        world::FromWorld,
    },
    render::{
        render_asset::RenderAssets,
        render_resource::{
            BindGroup, BindGroupEntries, BindGroupLayout, BindGroupLayoutEntries, IntoBinding,
            SamplerBindingType, ShaderStages, TextureSampleType,
            binding_types::{sampler, texture_2d},
        },
        renderer::RenderDevice,
        texture::GpuImage,
    },
    state::commands,
};

use crate::sph_plugin::sph_baking::BakedSphericalHarmonic;

#[derive(Resource, Clone)]
pub struct SampleBakedHarmonicBindGroupLayout(pub BindGroupLayout);

impl FromWorld for SampleBakedHarmonicBindGroupLayout {
    fn from_world(world: &mut bevy::ecs::world::World) -> Self {
        let device = world.get_resource::<RenderDevice>().unwrap();

        let layout = device.create_bind_group_layout(
            "sample_baked_harmonic_bind_group_layout",
            &BindGroupLayoutEntries::sequential(
                ShaderStages::FRAGMENT,
                (
                    texture_2d(TextureSampleType::Float { filterable: true }),
                    sampler(SamplerBindingType::Filtering),
                ),
            ),
        );
        Self(layout)
    }
}

#[derive(Component)]
pub struct SampleBakedHarmonicBindGroup(pub BindGroup);

pub fn prepare_sample_baked_harmonic_bind_groups(
    mut commands: Commands,
    harmonics: Query<(Entity, &BakedSphericalHarmonic)>,
    device: Res<RenderDevice>,
    layout: Res<SampleBakedHarmonicBindGroupLayout>,
    images: Res<RenderAssets<GpuImage>>,
) {
    for (entity, harmonic) in &harmonics {
        let img = images.get(&harmonic.image).unwrap();

        let bg = device.create_bind_group(
            "sample_baked_harmonic_bind_group",
            &layout.0,
            &BindGroupEntries::sequential((
                img.texture_view.into_binding(),
                img.sampler.into_binding(),
            )),
        );

        commands
            .entity(entity)
            .insert(SampleBakedHarmonicBindGroup(bg));
    }
}
