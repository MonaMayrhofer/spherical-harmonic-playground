
#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
//https://github.com/bevyengine/bevy/blob/a16adc751b6b39728840be921eaa6edeb98d857d/crates/bevy_render/src/view/view.wgsl
#import bevy_render::view::View;

@group(0) @binding(0) var<uniform> view: View;

struct FragOut {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32
}

fn sdf_sphere(pos: vec3<f32>) -> vec4<f32> {
    let sphere_center = vec3<f32>(2.0, 2.0, 2.0);
    let sphere_radius = 1.0;

    let pos_in_sphere_space = pos - sphere_center;

    let dist = length(pos_in_sphere_space) - sphere_radius;
    return vec4<f32>(normalize(pos-sphere_center), dist);
}

struct MarchHit {
    hit: bool,
    world_pos: vec3<f32>,
    world_normal: vec3<f32>
}

fn march(start: vec3<f32>, dir: vec3<f32>) -> MarchHit {

    var pos = start;

    for(var i = 0; i < 100; i++) {
        let sphere_dist = sdf_sphere(pos);

        if(sphere_dist.w < 0.001) {
            return MarchHit(true, pos, sphere_dist.xyz);
        }

        pos = pos + dir * sphere_dist.w;
    }

    return MarchHit(false, vec3<f32>(0.0), vec3<f32>(0.0));
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> FragOut {
    // Sample each color channel with an arbitrary shift

    let ndc = vec2<f32>(in.uv.x * 2.0 - 1.0, 1.0 - in.uv.y * 2.0);

    let ray_view_u = view.view_from_clip * vec4<f32>(ndc, 1.0, 1.0);
    let ray_view = ray_view_u.xyz * ray_view_u.w;
    let ray_dir_world = normalize((view.world_from_view * vec4<f32>(ray_view, 0.0)).xyz);

    let ray_start = view.world_position;

    let sphere_hit = march(ray_start, ray_dir_world);

    if(!sphere_hit.hit) {
        discard;
    }

    let sphere_hit_clip_space_u = view.clip_from_view * view.view_from_world * vec4<f32>(sphere_hit.world_pos, 1.0);
    let sphere_hit_clip_space = sphere_hit_clip_space_u.xyz / sphere_hit_clip_space_u.w;


    return FragOut(
        vec4<f32>(
            sphere_hit.world_normal,
            0.0
        ),
        sphere_hit_clip_space.z
    );
}
