use lina::{Point3f, vec2};

use super::Shape;


/// A torus around the z axis, centered at the origin.
pub(crate) struct Torus {
    /// Distance from the center to the center of the tube.
    pub(crate) major_radius: f32,
    /// Radius of the tube.
    pub(crate) minor_radius: f32,
}

impl Shape for Torus {
    fn de(&self, p: Point3f) -> f32 {
        let q = vec2(vec2(p.x, p.y).length() - self.major_radius, p.z);
        q.length() - self.minor_radius
    }

    fn wgsl(&self) -> &'static str {
        include_str!("torus.wgsl")
    }

    fn gpu_params(&self) -> [f32; 4] {
        [self.major_radius, self.minor_radius, 0.0, 0.0]
    }
}
