use lina::Point3f;

mod mandelbulb;
// The torus is currently unused, but kept as simple alternative shape.
#[allow(dead_code)]
mod torus;

pub(crate) use self::mandelbulb::Mandelbulb;
#[allow(unused_imports)]
pub(crate) use self::torus::Torus;


/// A 3D object described by a distance estimator (DE), implemented both on
/// the CPU (for e.g. camera speed) and the GPU (for rendering).
pub(crate) trait Shape: 'static {
    /// Returns a lower bound of the distance from `p` to the closest surface
    /// point of the shape. Negative if `p` is inside the shape.
    fn de(&self, p: Point3f) -> f32;

    /// WGSL source defining `fn shape_de(p: vec3f, params: vec4f) -> f32`, the
    /// GPU version of `de`. `params` is the value returned by `gpu_params`.
    fn wgsl(&self) -> &'static str;

    /// Parameters passed to `shape_de` in the shader.
    fn gpu_params(&self) -> [f32; 4];
}
