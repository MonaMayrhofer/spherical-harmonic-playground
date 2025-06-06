#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    // Sample each color channel with an arbitrary shift
    return vec4<f32>(
        1.0,
        0.0,
        0.0,
        0.0
    );
}
