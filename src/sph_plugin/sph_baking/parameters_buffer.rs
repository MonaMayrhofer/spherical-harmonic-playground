use bevy::{
    ecs::{
        component::Component,
        entity::Entity,
        resource::Resource,
        system::{Commands, Query, Res, ResMut},
    },
    render::{
        render_resource::{BindGroup, BindGroupEntries, DynamicUniformBuffer, UniformBuffer},
        renderer::{RenderDevice, RenderQueue},
    },
    utils::default,
};

use crate::sph_plugin::{
    sph_baking::pipeline::SphericalHarmonicBakingPipeline,
    spherical_harmonic::SphericalHarmonicParameters,
};

pub mod gpu {
    use bevy::render::render_resource::ShaderType;

    #[derive(ShaderType, Clone, Default)]
    pub struct SphericalHarmonicParameters {
        pub parameters_1: f32,
        pub parameters_2: f32,
        pub parameters_3: f32,
        pub parameters_4: f32,

        pub parameters_5: f32,
        pub parameters_6: f32,
        pub parameters_7: f32,
        pub parameters_8: f32,

        pub parameters_9: f32,

        pub pad_0: f32,
        pub pad_1: f32,
        pub pad_2: f32,
    }
}

#[derive(Resource, Default)]
pub struct SphericalHarmonicParametersBuffer(
    //Use DynamicUniformBuffer to support WebGL which only supports these, yay... :) <- Mad grin
    pub DynamicUniformBuffer<gpu::SphericalHarmonicParameters>,
);

#[derive(Component)]
pub struct SphericalHarmonicParametersBufferOffset(usize);

pub fn prepare_spherical_harmonic_parameter_buffer(
    mut commands: Commands,
    entities: Query<(Entity, &SphericalHarmonicParameters)>,
    mut buffer: ResMut<SphericalHarmonicParametersBuffer>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
) {
    //let mut values = Vec::new();

    buffer.0.clear();

    for (idx, (e, params)) in entities.iter().enumerate() {
        let mut p = [0.0; 12];
        p[0..9].copy_from_slice(params.parameters.as_slice());

        buffer.0.push(&gpu::SphericalHarmonicParameters {
            parameters_1: params.parameters[0],
            parameters_2: params.parameters[1],
            parameters_3: params.parameters[2],
            parameters_4: params.parameters[3],
            parameters_5: params.parameters[4],
            parameters_6: params.parameters[5],
            parameters_7: params.parameters[6],
            parameters_8: params.parameters[7],
            parameters_9: params.parameters[8],

            ..default()
        });

        commands
            .entity(e)
            .insert(SphericalHarmonicParametersBufferOffset(idx));
    }

    buffer.0.write_buffer(&device, &queue);
}

#[derive(Resource)]
pub struct SphericalHarmonicParametersBindGroup(pub BindGroup);

pub fn prepare_spherical_harmonic_parameters_bind_group(
    mut commands: Commands,
    device: Res<RenderDevice>,
    pipeline: Res<SphericalHarmonicBakingPipeline>,
    buffer: Res<SphericalHarmonicParametersBuffer>,
) {
    let bg = device.create_bind_group(
        "spherical_harmonic_parameters",
        &pipeline.layout,
        &BindGroupEntries::sequential((buffer.0.binding().unwrap(),)),
    );

    commands.insert_resource(SphericalHarmonicParametersBindGroup(bg));
}
