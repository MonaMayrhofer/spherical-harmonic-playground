use bevy::{app::Plugin, render::extract_component::ExtractComponentPlugin};

use crate::sph_plugin::{
    sph_baking::SphBakingPlugin, spherical_harmonic::SphericalHarmonicParameters,
};

pub mod sph_baking;
pub mod spherical_harmonic;

pub struct SphPlugin;

impl Plugin for SphPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins(SphBakingPlugin);
        app.add_plugins(ExtractComponentPlugin::<SphericalHarmonicParameters>::default());
    }
}
