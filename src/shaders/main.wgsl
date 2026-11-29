// The shape's WGSL (defining `shape_de`) is appended to this file.

struct Immediates {
    cam_pos: vec3f,
    tan_half_fov: f32,
    cam_dir: vec3f,
    aspect_ratio: f32,
    cam_up: vec3f,
    shape_params: vec4f,
}

var<immediate> imme: Immediates;

const PI: f32 = 3.14159265;

const MAX_STEPS: u32 = 256u;
const MAX_DISTANCE: f32 = 100.0;

/// A ray hits the surface if the DE is smaller than this fraction of the
/// pixel footprint at the current distance.
const HIT_THRESHOLD: f32 = 0.5;

/// Direction towards the light.
const LIGHT_DIR: vec3f = vec3f(0.57735, 0.57735, 0.57735);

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

    // Approximate size of a pixel at distance 1 from the camera.
    let pixel_size = imme.tan_half_fov * fwidth(in.ndc.y);

    let t = march(imme.cam_pos, dir, pixel_size);
    if t < 0.0 {
        return vec4f(sky(dir), 1.0);
    }

    let eps = HIT_THRESHOLD * pixel_size * t;
    return vec4f(shade(imme.cam_pos + t * dir, eps), 1.0);
}

fn de(p: vec3f) -> f32 {
    return shape_de(p, imme.shape_params);
}

/// Returns the distance along the ray to the surface or -1 if nothing was hit.
fn march(origin: vec3f, dir: vec3f, pixel_size: f32) -> f32 {
    var t = 0.0;
    for (var i = 0u; i < MAX_STEPS && t < MAX_DISTANCE; i++) {
        let d = de(origin + t * dir);
        if d < HIT_THRESHOLD * pixel_size * t {
            return t;
        }
        t += d;
    }
    return -1.0;
}

/// Approximates the surface normal via the DE gradient (tetrahedron technique)
/// with step size `eps`.
fn normal(p: vec3f, eps: f32) -> vec3f {
    let k = vec2f(1.0, -1.0) * eps;
    return normalize(
        k.xyy * de(p + k.xyy)
            + k.yyx * de(p + k.yyx)
            + k.yxy * de(p + k.yxy)
            + k.xxx * de(p + k.xxx)
    );
}

fn shade(p: vec3f, eps: f32) -> vec3f {
    let n = normal(p, eps);
    let base_color = vec3f(0.9, 0.75, 0.5);
    let diffuse = max(dot(n, LIGHT_DIR), 0.0);
    let ambient = 0.5 + 0.5 * n.z;
    return base_color * (0.8 * diffuse + 0.2 * ambient);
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
