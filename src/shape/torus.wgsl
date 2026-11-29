// Params: x = major radius, y = minor radius.
fn shape_de(p: vec3f) -> f32 {
    let q = vec2f(length(p.xy) - imme.shape_params.x, p.z);
    return length(q) - imme.shape_params.y;
}
