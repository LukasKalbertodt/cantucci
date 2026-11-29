use lina::{Point3f, Radians, SphericalDir, lerp, vec3};
use winit::{
    dpi::PhysicalPosition,
    event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent},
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

/// How much one "line" of mouse wheel scrolling zooms. Precisely, each line
/// changes the distance by the factor `2^WHEEL_ZOOM_STEP`.
const WHEEL_ZOOM_STEP: f32 = 0.15;

/// How many pixels of a pixel-based scroll event (e.g. touchpads) count as one
/// line.
const PIXELS_PER_LINE: f32 = 50.0;

/// How much the angles change (in rad) when dragging the mouse by one pixel.
const DRAG_TURN_PER_PIXEL: f32 = 0.005;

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

    /// Whether the left mouse button is held down.
    dragging: bool,
    /// Last known cursor position inside the window.
    cursor: Option<PhysicalPosition<f64>>,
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
            dragging: false,
            cursor: None,
        }
    }

    fn distance(&self) -> f32 {
        self.cam.position.distance_from(self.origin)
    }

    /// Multiplies the distance to the origin by `2^exp`.
    fn zoom(&mut self, exp: f32) {
        let distance = self.distance() * 2.0f32.powf(exp);
        self.cam.position = self.origin - self.cam.direction() * distance;
    }

    /// Changes the view angles and moves the camera accordingly.
    fn turn(&mut self, theta: f32, phi: f32) {
        let distance = self.distance();
        let dir = self.cam.spherical();
        self.cam.look_at_sphere(SphericalDir::new(
            dir.theta + Radians(theta),
            dir.phi + Radians(phi),
        ));
        self.cam.position = self.origin - self.cam.direction() * distance;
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

        self.turn(self.theta_speed * delta, self.phi_speed * delta);
        self.zoom(self.keys.axis(ZoomOut, ZoomIn) * ZOOM_SPEED * delta);
    }

    fn window_event(&mut self, event: &WindowEvent) {
        match *event {
            WindowEvent::MouseWheel { delta, .. } => {
                let lines = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / PIXELS_PER_LINE,
                };
                self.zoom(-lines * WHEEL_ZOOM_STEP);
                return;
            }
            WindowEvent::MouseInput { button: MouseButton::Left, state, .. } => {
                self.dragging = state == ElementState::Pressed;
                return;
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(prev) = self.cursor.replace(position)
                    && self.dragging
                {
                    // Dragging rotates the object with the mouse, i.e. the
                    // camera moves in the opposite direction.
                    self.turn(
                        (position.y - prev.y) as f32 * DRAG_TURN_PER_PIXEL,
                        -(position.x - prev.x) as f32 * DRAG_TURN_PER_PIXEL,
                    );
                }
                return;
            }
            WindowEvent::CursorLeft { .. } => self.cursor = None,
            WindowEvent::Focused(false) => self.dragging = false,
            _ => {}
        }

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

    fn on_control_loss(&mut self) {
        self.keys.clear();
        self.dragging = false;
        self.cursor = None;
    }
}
