use bevy::{app::Plugin, render::extract_component::ExtractComponentPlugin};

use crate::sph_plugin::{
    sph_baking::SphBakingPlugin, sph_tracing::SphTracingPlugin,
    spherical_harmonic::SphericalHarmonicParameters, view_bind_group::ViewBindGroupPlugin,
};

pub mod sph_baking;
pub mod sph_tracing;
pub mod spherical_harmonic;
pub mod view_bind_group;

pub struct SphPlugin;

impl Plugin for SphPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins(ViewBindGroupPlugin);
        app.add_plugins(SphBakingPlugin);
        app.add_plugins(SphTracingPlugin);
        app.add_plugins(ExtractComponentPlugin::<SphericalHarmonicParameters>::default());
    }
}
