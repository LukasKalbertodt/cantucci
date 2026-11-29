struct Immediates {
    cam_pos: vec3f,
    tan_half_fov: f32,
    cam_dir: vec3f,
    aspect_ratio: f32,
    cam_up: vec3f,
}

var<immediate> imme: Immediates;

const PI: f32 = 3.14159265;

struct VertexOut {
    @builtin(position) pos: vec4f,
    @location(0) ndc: vec2f,
}

// Fullscreen triangle.
@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> VertexOut {
    let ndc = vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    return VertexOut(vec4f(ndc, 0.0, 1.0), ndc);
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4f {
    let right = cross(imme.cam_dir, imme.cam_up);
    let dir = normalize(
        imme.cam_dir
            + in.ndc.x * imme.aspect_ratio * imme.tan_half_fov * right
            + in.ndc.y * imme.tan_half_fov * imme.cam_up
    );

    return vec4f(sky(dir), 1.0);
}

fn sky(dir: vec3f) -> vec3f {
    let theta = acos(dir.z);   // z in [-1..1] => theta in [PI..0]
    let thn = theta / PI;      // normalize to [1..0]
    let phi = atan2(dir.y, dir.x);

    let horizon_blue = vec3f(0.03, 0.45, 0.9);
    let top_blue = vec3f(0.0, 0.1, 0.42);
    let bottom_grey = vec3f(0.2, 0.1, 0.25);

    var color: vec3f;
    if thn <= 0.5 {
        color = mix(top_blue, horizon_blue, pow(thn * 2.0, 2.0));
    } else if thn <= 0.55 {
        color = horizon_blue;
    } else {
        color = mix(bottom_grey, horizon_blue, pow((1.05 - thn) * 2.0, 4.0));
    }

    // Make one half of the sky a bit brighter
    return color * (1.0 - 0.3 * sin(phi) * sin(theta));
}
