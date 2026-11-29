use cgmath::{Point3, Rad, Vector3, prelude::*};


/// The camera always uses (0, 0, 1) as up-vector. Because the direction vector
/// must never be linearly dependent on the up-vector, theta is clamped to
/// `ε..=π - ε`.
const THETA_SAFE_EPSILON: f32 = 0.02;

/// Camera position and look direction.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Camera {
    pub(crate) position: Point3<f32>,
    direction: Vector3<f32>,
}

impl Camera {
    /// Creates a new camera. `dir` must not be zero.
    pub(crate) fn new(position: Point3<f32>, dir: Vector3<f32>) -> Self {
        let mut out = Self { position, direction: Vector3::unit_x() };
        out.look_in(dir);
        out
    }

    /// Returns the spherical coordinates of the direction vector as
    /// `(theta, phi)`.
    pub(crate) fn spherical_coords(&self) -> (Rad<f32>, Rad<f32>) {
        let d = self.direction;
        (Rad(d.z.acos()), Rad(f32::atan2(d.y, d.x)))
    }

    /// Sets the direction to the given vector (normalized). `dir` must not be
    /// zero.
    pub(crate) fn look_in(&mut self, dir: Vector3<f32>) {
        assert!(!dir.is_zero());
        self.direction = dir.normalize();
        let (theta, phi) = self.spherical_coords();
        self.look_at_sphere(theta, phi);
    }

    /// Sets the direction vector from the given spherical coordinates.
    pub(crate) fn look_at_sphere(&mut self, theta: Rad<f32>, phi: Rad<f32>) {
        use std::f32::consts::PI;

        let theta = Rad(theta.0.clamp(THETA_SAFE_EPSILON, PI - THETA_SAFE_EPSILON));
        self.direction = Vector3::new(
            theta.sin() * phi.cos(),
            theta.sin() * phi.sin(),
            theta.cos(),
        );
    }

    /// Returns the normalized direction vector.
    pub(crate) fn direction(&self) -> Vector3<f32> {
        self.direction
    }

    /// Returns the normalized up vector, orthogonal to the direction.
    pub(crate) fn up(&self) -> Vector3<f32> {
        let right = self.direction.cross(Vector3::unit_z()).normalize();
        right.cross(self.direction)
    }
}
