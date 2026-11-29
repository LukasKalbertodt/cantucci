use std::f32::consts::PI;

use lina::{Point3f, Radians, SphericalDir, Vec3f, cross};


/// The camera always uses +z as up-vector. Because the direction vector must
/// never be linearly dependent on the up-vector, theta is clamped to
/// `ε..=π - ε`.
const THETA_SAFE_EPSILON: f32 = 0.02;

/// Camera position and look direction.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Camera {
    pub(crate) position: Point3f,
    direction: SphericalDir<f32>,
}

impl Camera {
    /// Creates a new camera. `dir` must not be zero.
    pub(crate) fn new(position: Point3f, dir: Vec3f) -> Self {
        let mut out = Self { position, direction: SphericalDir::unit_x() };
        out.look_in(dir);
        out
    }

    /// Returns the direction in spherical coordinates.
    pub(crate) fn spherical(&self) -> SphericalDir<f32> {
        self.direction
    }

    /// Sets the direction to the given vector. `dir` must not be zero.
    pub(crate) fn look_in(&mut self, dir: Vec3f) {
        self.look_at_sphere(dir.into());
    }

    /// Sets the direction from the given spherical coordinates, clamping theta
    /// into the allowed range.
    pub(crate) fn look_at_sphere(&mut self, mut dir: SphericalDir<f32>) {
        dir.theta = Radians(dir.theta.0.clamp(THETA_SAFE_EPSILON, PI - THETA_SAFE_EPSILON));
        self.direction = dir;
    }

    /// Returns the normalized direction vector.
    pub(crate) fn direction(&self) -> Vec3f {
        self.direction.to_unit_vec()
    }

    /// Returns the normalized up vector, orthogonal to the direction.
    pub(crate) fn up(&self) -> Vec3f {
        let dir = self.direction();
        let right = cross(dir, Vec3f::unit_z()).normalized();
        cross(right, dir)
    }
}
