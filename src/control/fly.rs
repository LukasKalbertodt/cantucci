use std::sync::Arc;

use lina::{Radians, SphericalDir, Vec3f, cross, lerp, vec3};
use winit::{
    event::{DeviceEvent, WindowEvent},
    keyboard::KeyCode,
    window::{CursorGrabMode, Window},
};

use super::{CamControl, HeldKeys, key_code};
use crate::{camera::Camera, prelude::*, shape::Shape};


/// Maximum speed (per second) in which the camera can fly around.
const MAX_MOVE_SPEED: f32 = 1.0;

/// How slowly the maximum speed is reached. Precisely, the time (in seconds)
/// it takes to accelerate from speed `x` to speed `(MAX_MOVE_SPEED + x) / 2`.
const MOVE_DELAY: f32 = 0.05;

/// How much faster the move speed is in fast mode.
const FAST_MOVE_MULTIPLIER: f32 = 3.0;

/// How much the angle of the look-at vector changes when the mouse moves one
/// pixel. This is doubled for phi, as its range is twice as big.
const TURN_PER_PIXEL: f32 = 0.00025;

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Forward,
    Backward,
    Left,
    Right,
    Up,
    Down,
    Fast,
}

/// Free-fly control: WASD + Space/Ctrl to move, mouse to look around.
pub(crate) struct Fly {
    cam: Camera,
    window: Arc<Window>,
    keys: HeldKeys<Action>,

    /// Current speed (forward, left, up).
    speed: Vec3f,
}

impl Fly {
    pub(crate) fn new(cam: Camera, window: Arc<Window>) -> Self {
        Self { cam, window, keys: HeldKeys::new(), speed: Vec3f::zero() }
    }
}

impl CamControl for Fly {
    fn camera(&self) -> Camera {
        self.cam
    }

    fn update(&mut self, delta: f32, shape: &dyn Shape) {
        use Action::*;

        let accel = vec3(
            self.keys.axis(Forward, Backward),
            self.keys.axis(Left, Right),
            self.keys.axis(Up, Down),
        );
        self.speed = lerp(
            self.speed,
            accel * MAX_MOVE_SPEED,
            1.0 - 2.0f32.powf(-delta / MOVE_DELAY),
        );

        let speed_multiplier = if self.keys.is_held(Fast) { FAST_MOVE_MULTIPLIER } else { 1.0 };
        let distance_multiplier = (2.0 * shape.de(self.cam.position).abs())
            .clamp(0.0005, 2.0);

        let up = Vec3f::unit_z();
        let left = cross(up, self.cam.direction()).normalized();
        let velocity = self.cam.direction() * self.speed.x
            + left * self.speed.y
            + up * self.speed.z;
        self.cam.position += distance_multiplier * speed_multiplier * delta * velocity;
    }

    fn window_event(&mut self, event: &WindowEvent) {
        self.keys.handle(event, |e| {
            Some(match key_code(e)? {
                KeyCode::KeyW => Action::Forward,
                KeyCode::KeyS => Action::Backward,
                KeyCode::KeyA => Action::Left,
                KeyCode::KeyD => Action::Right,
                KeyCode::Space => Action::Up,
                KeyCode::ControlLeft => Action::Down,
                KeyCode::ShiftLeft => Action::Fast,
                _ => return None,
            })
        });
    }

    fn device_event(&mut self, event: &DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta: (x, y) } = *event {
            let dir = self.cam.spherical();
            self.cam.look_at_sphere(SphericalDir::new(
                dir.theta + Radians(TURN_PER_PIXEL * y as f32),
                dir.phi - Radians(TURN_PER_PIXEL * 2.0 * x as f32),
            ));
        }
    }

    fn match_view(&mut self, other: &Camera) {
        self.cam = *other;
    }

    fn on_control_gain(&mut self) {
        self.window.set_cursor_visible(false);
        let res = self.window.set_cursor_grab(CursorGrabMode::Locked)
            .or_else(|_| self.window.set_cursor_grab(CursorGrabMode::Confined));
        if let Err(e) = res {
            warn!("Failed to grab cursor: {e}");
        }
    }

    fn on_control_loss(&mut self) {
        self.keys.clear();
        self.window.set_cursor_visible(true);
        if let Err(e) = self.window.set_cursor_grab(CursorGrabMode::None) {
            warn!("Failed to release cursor: {e}");
        }
    }
}
