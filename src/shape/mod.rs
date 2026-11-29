use cgmath::Point3;

mod sphere;

pub use self::sphere::Sphere;

/// Describes a 3D object via a distance estimator (DE).
pub trait Shape: 'static {
    /// Returns a lower bound of the distance from `p` to the closest surface
    /// point of the shape. Negative if `p` is inside the shape.
    fn min_distance_from(&self, p: Point3<f32>) -> f32;
}
