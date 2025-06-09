
#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
//https://github.com/bevyengine/bevy/blob/a16adc751b6b39728840be921eaa6edeb98d857d/crates/bevy_render/src/view/view.wgsl
#import bevy_render::view::View;

@group(0) @binding(0) var<uniform> view: View;

@group(1) @binding(0) var baked_spherical_harmonic: texture_2d<f32>;
@group(1) @binding(1) var baked_spherical_harmonic_sampler: sampler;


const PI: f32 = 3.14159265358979323846264338327950288;

struct FragOut {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32
}

struct SdfResult {
    normal: vec3<f32>,
    distance: f32,
    uv: vec2<f32>,
}

fn sdf_sphere(pos: vec3<f32>) -> SdfResult {
    let sphere_center = vec3<f32>(0.0, 0.0, 0.0);
    let sphere_radius = 1.0;

    let pos_in_sphere_space = pos - sphere_center;
    let dist_from_center = length(pos_in_sphere_space);

    let dist = dist_from_center - sphere_radius;


    let theta = acos(pos_in_sphere_space.y/dist_from_center);
    let phi = select(-1.0, 1.0,pos_in_sphere_space.x > 0.0)*acos(
        //Extra clamp because of weird floating point inaccuracies, where z/length(xz) sometimes is > 0 (see https://gpuweb.github.io/gpuweb/wgsl/#length-builtin)
        clamp(pos_in_sphere_space.z/length(pos_in_sphere_space.xz), -1.0, 1.0)
    );


    return SdfResult(
        normalize(pos-sphere_center),
        dist,
        vec2<f32>(((phi / (PI))+1.0)/2.0, (theta/PI))
    );
}

struct MarchHit {
    hit: bool,
    world_pos: vec3<f32>,
    world_normal: vec3<f32>,
    uv: vec2<f32>
}

struct Ray {
    start: vec3<f32>,
    dir: vec3<f32>,
}

fn shoot_ray(uv: vec2<f32>) -> Ray {
    let ndc = vec2<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);

    let ray_view_u = view.view_from_clip * vec4<f32>(ndc, 1.0, 1.0);
    let ray_view = ray_view_u.xyz * ray_view_u.w;
    let ray_dir_world = normalize((view.world_from_view * vec4<f32>(ray_view, 0.0)).xyz);

    let ray_start = view.world_position;
    return Ray(ray_start, ray_dir_world);
}

fn march(ray: Ray) -> MarchHit {

    var pos = ray.start;

    for(var i = 0; i < 100; i++) {
        let sphere_dist = sdf_sphere(pos);

        pos = pos + ray.dir * sphere_dist.distance;

        if(sphere_dist.distance < 0.001) {
            return MarchHit(true, pos, sphere_dist.normal, sphere_dist.uv);
        }

        //Even if we hit, we want to advance the distanc
    }

    return MarchHit(false, vec3<f32>(0.0), vec3<f32>(0.0), vec2<f32>(0.0));
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> FragOut {
    // Sample each color channel with an arbitrary shift

    let ray = shoot_ray(in.uv);
    let sphere_hit = march(ray);

    if(!sphere_hit.hit) {
        discard;
        // return FragOut(
        //     vec4<f32>(
        //         1.0,
        //         0.0,
        //         0.0,
        //         1.0
        //     ),
        //     0.0
        // );
    }

    let sphere_hit_clip_space_u = view.clip_from_view * view.view_from_world * vec4<f32>(sphere_hit.world_pos, 1.0);
    let sphere_hit_clip_space = sphere_hit_clip_space_u.xyz / sphere_hit_clip_space_u.w;


    let harm = textureSample(baked_spherical_harmonic, baked_spherical_harmonic_sampler, sphere_hit.uv);

    return FragOut(
        // vec4<f32>(
        //     sphere_hit.world_normal,
        //     1.0
        // ),
        // vec4<f32>(
        //     sphere_hit.uv.x,
        //     sphere_hit.uv.y,
        //     0.0,
        //     1.0
        // ),
        vec4<f32>(
            harm.x,
            harm.x,
            harm.x,
            1.0
        ),
        // vec4<f32>(
        //     1.0,
        //     1.0,
        //     0.0,
        //     1.0
        // ),
        sphere_hit_clip_space.z
    );
}
