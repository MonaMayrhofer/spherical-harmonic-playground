#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    // Sample each color channel with an arbitrary shift
    return vec4<f32>(
        in.uv.x,
        in.uv.y,
        0.0,
        1.0
    );
}
