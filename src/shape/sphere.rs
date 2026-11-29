use lina::Point3f;

use super::Shape;

pub struct Sphere {
    center: Point3f,
    radius: f32,
}

impl Sphere {
    pub fn new(center: Point3f, radius: f32) -> Self {
        Sphere { center, radius }
    }
}

impl Shape for Sphere {
    fn min_distance_from(&self, p: Point3f) -> f32 {
        self.center.distance_from(p) - self.radius
    }
}
