#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

struct Parameters {
    parameters_0_0: f32,

    parameters_1_n1: f32,
    parameters_1_0: f32,
    parameters_1_1: f32,

    parameters_2_n2: f32,
    parameters_2_n1: f32,
    parameters_2_0: f32,
    parameters_2_1: f32,
    parameters_2_2: f32,

    pad_0: f32,
    pad_1: f32,
    pad_2: f32,
}

@group(0) @binding(0) var<uniform> parameters: Parameters;

const PI: f32 = 3.14159265358979323846264338327950288;

// Real Spherical Harmonics r_sph_[degree]_[idx]
fn r_sph_0_0(theta: f32, phi: f32) -> f32 {
    return 1.0/2.0*sqrt(1.0/PI);
}

fn r_sph_1_n1(theta: f32, phi: f32) -> f32 {
    return sqrt(3.0/(4.0*PI))*sin(theta)*sin(phi);
}

fn r_sph_1_0(theta: f32, phi: f32) -> f32 {
    return sqrt(3.0/(4.0*PI))*cos(theta);
}

fn r_sph_1_1(theta: f32, phi: f32) -> f32 {
    return sqrt(3.0/(4.0*PI))*sin(theta)*cos(phi);
}

fn r_sph_2_n2(theta: f32, phi: f32) -> f32 {
    return 1.0/4.0*sqrt(15.0/PI)*sin(theta)*sin(theta)*sin(2.0*phi);
}

fn r_sph_2_n1(theta: f32, phi: f32) -> f32 {
    return 1.0/4.0*sqrt(15.0/PI)*sin(2.0*theta)*sin(phi);
}

fn r_sph_2_0(theta: f32, phi: f32) -> f32 {
    return 1.0/4.0*sqrt(5.0/PI)*(3.0*cos(theta)*cos(theta) - 1.0);
}

fn r_sph_2_1(theta: f32, phi: f32) -> f32 {
    return 1.0/4.0*sqrt(15.0/PI)*sin(2.0*theta)*cos(phi);
}

fn r_sph_2_2(theta: f32, phi: f32) -> f32 {
    return 1.0/4.0*sqrt(15.0/PI)*sin(theta)*sin(theta)*cos(2.0*phi);
}

fn sph_combination(theta: f32, phi: f32) -> f32 {
    return
          parameters.parameters_0_0  * r_sph_0_0(theta, phi)
        + parameters.parameters_1_n1 * r_sph_1_n1(theta, phi)
        + parameters.parameters_1_0  * r_sph_1_0(theta, phi)
        + parameters.parameters_1_1  * r_sph_1_1(theta, phi)
        + parameters.parameters_2_n2 * r_sph_2_n2(theta, phi)
        + parameters.parameters_2_n1 * r_sph_2_n1(theta, phi)
        + parameters.parameters_2_0 * r_sph_2_0(theta, phi)
        + parameters.parameters_2_1 * r_sph_2_1(theta, phi)
        + parameters.parameters_2_2 * r_sph_2_2(theta, phi);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    // Sample each color channel with an arbitrary shift

    let theta = in.uv.y * PI;
    let phi = in.uv.x * 2.0 * PI;

    let comb = sph_combination(theta, phi);

    return vec4<f32>(
        comb,
        0.0,
        0.0,
        0.0
    );
}
