use bevy::{ecs::component::Component, render::extract_component::ExtractComponent};

#[derive(Component, ExtractComponent, Clone)]
pub struct SphericalHarmonicParameters {
    pub parameters: Vec<f32>,
}
impl SphericalHarmonicParameters {
    pub fn zero(degree: u32) -> Self {
        Self {
            parameters: (0..(degree + 1).pow(2)).map(|_| 0.0).collect(),
        }
    }
}
