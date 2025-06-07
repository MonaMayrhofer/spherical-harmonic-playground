use bevy::{
    ecs::{
        component::Component,
        query::Without,
        resource::Resource,
        system::{Commands, Query, Res},
    },
    render::{
        render_resource::{BindGroup, BindGroupEntries, StorageBuffer},
        renderer::RenderDevice,
    },
    state::commands,
};

use crate::sph_plugin::{
    sph_baking::{
        parameters_buffer::SphericalHarmonicParametersBuffer,
        pipeline::SphericalHarmonicBakingPipeline,
    },
    spherical_harmonic::SphericalHarmonicParameters,
};

// #[derive(Resource)]
// pub struct SphericalHarmonicParametersBindGroup(BindGroup);

// pub fn prepare_spherical_harmonic_parameters_bind_group(
//     mut commands: Commands,
//     device: Res<RenderDevice>,
//     pipeline: Res<SphericalHarmonicBakingPipeline>,
// ) {
//     for (buffer,) in components.iter() {
//         device.create_bind_group(
//             "spherical_harmonic_parameters",
//             &pipeline.layout,
//             &BindGroupEntries::sequential((buffer.0.binding().unwrap(),)),
//         );
//     }
// }
