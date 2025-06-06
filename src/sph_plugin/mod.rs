use bevy::app::Plugin;

use crate::sph_plugin::sph_baking::SphBakingPlugin;

pub mod sph_baking;

pub struct SphPlugin;

impl Plugin for SphPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins(SphBakingPlugin);
    }
}
