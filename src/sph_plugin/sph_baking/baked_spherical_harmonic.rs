use bevy::{
    asset::{Handle, RenderAssetUsages},
    ecs::component::Component,
    image::Image,
    math::UVec2,
    render::{
        extract_component::ExtractComponent,
        render_resource::{
            Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
        },
    },
    utils::default,
};

#[derive(Component, ExtractComponent, Clone)]
pub struct SphericalHarmonicTexture {
    pub image: Handle<Image>,
}

impl SphericalHarmonicTexture {
    pub fn image(size: UVec2) -> Image {
        let size = Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        };
        let mut image = Image {
            texture_descriptor: TextureDescriptor {
                label: None,
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::R32Float,
                usage: TextureUsages::TEXTURE_BINDING
                    | TextureUsages::COPY_DST
                    | TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            },
            asset_usage: RenderAssetUsages::all(),
            ..default()
        };
        // fill image.data with zeroes
        image.resize(size);
        image
    }
}
