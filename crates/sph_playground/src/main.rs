// use std::any::TypeId;

// use transform_gizmo_egui::{Gizmo, GizmoConfig, GizmoExt, GizmoOrientation};

use bevy::{
    DefaultPlugins,
    app::App,
    log::{Level, LogPlugin},
    prelude::*,
    utils::default,
};

mod editor;
mod sph_plugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(LogPlugin {
            level: Level::INFO,
            filter: "wgpu_hal=warn,sph_playground=trace,bevy_render=trace".into(),
            ..default()
        }))
        .add_plugins(sph_plugin::SphPlugin)
        .add_plugins(editor::EditorPlugin)
        .run();
}
