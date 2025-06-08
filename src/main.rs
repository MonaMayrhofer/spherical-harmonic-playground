#![allow(clippy::too_many_arguments)]
// use std::any::TypeId;

// use transform_gizmo_egui::{Gizmo, GizmoConfig, GizmoExt, GizmoOrientation};

use bevy::{
    DefaultPlugins,
    app::App,
    log::{Level, LogPlugin},
    prelude::*,
    utils::default,
};
use bevy_egui::EguiUserTextures;
use bevy_infinite_grid::{InfiniteGridBundle, InfiniteGridPlugin};
use bevy_panorbit_camera::{PanOrbitCamera, PanOrbitCameraPlugin};

use crate::{
    editor::ScaleCameraViewportToEgui,
    sph_plugin::{
        sph_baking::BakedSphericalHarmonic, spherical_harmonic::SphericalHarmonicParameters,
    },
};

mod editor;
mod sph_plugin;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(LogPlugin {
                    level: Level::INFO,
                    filter: "wgpu_hal=warn,sph_playground=trace,bevy_render=trace".into(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        fit_canvas_to_parent: true,
                        ..Default::default()
                    }),
                    ..Default::default()
                }),
        )
        .add_plugins(sph_plugin::SphPlugin)
        .add_plugins(editor::EditorPlugin)
        .add_plugins(PanOrbitCameraPlugin)
        .add_plugins(InfiniteGridPlugin)
        .add_systems(Startup, setup)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut egui_images: ResMut<EguiUserTextures>,
) {
    commands.spawn(InfiniteGridBundle::default());
    // camera
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(Vec3::new(0.0, 1.5, 5.0)),
        ScaleCameraViewportToEgui,
        PanOrbitCamera::default(), // PickRaycastSource,
        Msaa::Off,
    ));

    let baked_texture = images.add(BakedSphericalHarmonic::image(UVec2::new(1000, 500)));
    egui_images.add_image(baked_texture.clone());
    commands.spawn((
        BakedSphericalHarmonic {
            image: baked_texture,
        },
        SphericalHarmonicParameters::zero(2),
    ));

    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb_u8(124, 144, 255))),
        Transform::from_xyz(4.0, 0.5, 4.0),
    ));
}
