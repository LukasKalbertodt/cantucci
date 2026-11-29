use lina::{Point3f, Radians, SphericalDir, lerp, vec3};
use winit::{
    event::WindowEvent,
    keyboard::{Key, KeyCode},
};

use super::{CamControl, HeldKeys, key_code};
use crate::{camera::Camera, shape::Shape};


/// Maximum speed (per second) in which theta can change. Phi can change twice
/// as fast, because its range is twice as big.
const MAX_TURN_SPEED: f32 = 1.0;

/// How slowly the maximum speed is reached. Precisely, the time (in seconds)
/// it takes to accelerate from speed `x` to speed `(MAX_TURN_SPEED + x) / 2`.
const TURN_DELAY: f32 = 0.05;

/// How quickly the user can zoom in and out. Precisely, `2^ZOOM_SPEED` is the
/// factor by which the distance grows or shrinks each second.
const ZOOM_SPEED: f32 = 1.0;

#[derive(Clone, Copy, PartialEq)]
enum Action {
    ThetaUp,
    ThetaDown,
    PhiUp,
    PhiDown,
    ZoomIn,
    ZoomOut,
}

/// Orbital control around a fixed origin point.
pub(crate) struct Orbit {
    origin: Point3f,
    cam: Camera,
    keys: HeldKeys<Action>,

    /// Current turning speeds (in rad/s) of the spherical coordinates.
    theta_speed: f32,
    phi_speed: f32,
}

impl Orbit {
    pub(crate) fn around(origin: Point3f) -> Self {
        let dir = vec3(1.0, 0.0, -0.5).normalized();
        let distance = 3.0;

        Self {
            origin,
            cam: Camera::new(origin - dir * distance, dir),
            keys: HeldKeys::new(),
            theta_speed: 0.0,
            phi_speed: 0.0,
        }
    }

    fn distance(&self) -> f32 {
        self.cam.position.distance_from(self.origin)
    }
}

impl CamControl for Orbit {
    fn camera(&self) -> Camera {
        self.cam
    }

    fn update(&mut self, delta: f32, _: &dyn Shape) {
        use Action::*;

        let factor = 1.0 - 2.0f32.powf(-delta / TURN_DELAY);
        let theta_accel = self.keys.axis(ThetaUp, ThetaDown);
        let phi_accel = self.keys.axis(PhiUp, PhiDown);
        self.theta_speed = lerp(self.theta_speed, theta_accel * MAX_TURN_SPEED, factor);
        self.phi_speed = lerp(self.phi_speed, phi_accel * MAX_TURN_SPEED * 2.0, factor);

        let dir = self.cam.spherical();
        self.cam.look_at_sphere(SphericalDir::new(
            dir.theta + Radians(self.theta_speed * delta),
            dir.phi + Radians(self.phi_speed * delta),
        ));

        let zoom = self.keys.axis(ZoomOut, ZoomIn) * ZOOM_SPEED;
        let distance = self.distance() * 2.0f32.powf(zoom * delta);
        self.cam.position = self.origin - self.cam.direction() * distance;
    }

    fn window_event(&mut self, event: &WindowEvent) {
        self.keys.handle(event, |e| {
            // `+` and `-` are matched by character to work on all layouts.
            // `=` is included as `+` requires shift on US layouts.
            if let Key::Character(c) = &e.logical_key {
                match c.as_str() {
                    "+" | "=" => return Some(Action::ZoomIn),
                    "-" => return Some(Action::ZoomOut),
                    _ => {}
                }
            }

            Some(match key_code(e)? {
                KeyCode::ArrowUp => Action::ThetaUp,
                KeyCode::ArrowDown => Action::ThetaDown,
                KeyCode::ArrowRight => Action::PhiUp,
                KeyCode::ArrowLeft => Action::PhiDown,
                KeyCode::NumpadAdd => Action::ZoomIn,
                KeyCode::NumpadSubtract => Action::ZoomOut,
                _ => return None,
            })
        });
    }

    fn match_view(&mut self, other: &Camera) {
        self.cam.position = other.position;
        self.cam.look_in(self.origin - other.position);
    }
}
