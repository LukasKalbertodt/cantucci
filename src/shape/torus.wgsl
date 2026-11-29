// Params: x = major radius, y = minor radius.
fn shape_de(p: vec3f, params: vec4f) -> f32 {
    let q = vec2f(length(p.xy) - params.x, p.z);
    return length(q) - params.y;
}
