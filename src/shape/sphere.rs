use cgmath::{prelude::*, Point3};

use super::Shape;

pub struct Sphere {
    center: Point3<f32>,
    radius: f32,
}

impl Sphere {
    pub fn new(center: Point3<f32>, radius: f32) -> Self {
        Sphere { center, radius }
    }
}

impl Shape for Sphere {
    fn min_distance_from(&self, p: Point3<f32>) -> f32 {
        (self.center - p).magnitude() - self.radius
    }
}
