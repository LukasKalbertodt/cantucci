// Params: x = power, y = max iterations, z = bailout.
fn shape_de(p: vec3f, params: vec4f) -> f32 {
    let power = params.x;
    let max_iters = u32(params.y);
    let bailout2 = params.z * params.z;

    var z = p;
    var dr = 1.0;
    var r2 = dot(z, z);
    for (var i = 0u; i < max_iters && r2 <= bailout2; i++) {
        let r = sqrt(r2);

        // r^(power - 1), used for the derivative and (times r) the new radius.
        let r_pow = pow(r, power - 1.0);
        dr = power * r_pow * dr + 1.0;

        // Clamping protects against `|z.z| > r` due to rounding.
        let theta = acos(clamp(z.z / r, -1.0, 1.0)) * power;
        let phi = atan2(z.y, z.x) * power;
        let sin_theta = sin(theta);
        z = r_pow * r * vec3f(sin_theta * cos(phi), sin_theta * sin(phi), cos(theta)) + p;
        r2 = dot(z, z);
    }

    let r = sqrt(r2);
    return 0.5 * log(r) * r / dr;
}
