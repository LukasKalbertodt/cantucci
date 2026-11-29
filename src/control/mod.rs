use std::collections::HashMap;

use winit::{
    event::{DeviceEvent, ElementState, KeyEvent, WindowEvent},
    keyboard::{KeyCode, PhysicalKey},
};

use lina::lerp;

use crate::{camera::Camera, shape::Shape};

mod fly;
mod orbit;

pub(crate) use self::{fly::Fly, orbit::Orbit};


/// Types that manage a camera and change it in reaction to input events.
pub(crate) trait CamControl {
    fn camera(&self) -> Camera;

    /// Is called every frame. `delta` is the time in seconds since the last
    /// call.
    fn update(&mut self, delta: f32, shape: &dyn Shape);

    fn window_event(&mut self, event: &WindowEvent);

    fn device_event(&mut self, _event: &DeviceEvent) {}

    /// Adjusts the camera to match the given one as closely as possible. Used
    /// for a smooth transition between two controls.
    fn match_view(&mut self, other: &Camera);

    fn on_control_gain(&mut self) {}

    fn on_control_loss(&mut self) {}
}

/// Switches between two controls when `switch_key` is pressed, smoothly
/// transitioning between the two cameras.
pub(crate) struct KeySwitcher<A, B> {
    first: A,
    second: B,
    switch_key: KeyCode,
    first_active: bool,

    /// How much the first camera influences the final camera (`0..=1`).
    amount_first: f32,
}

impl<A: CamControl, B: CamControl> KeySwitcher<A, B> {
    pub(crate) fn new(first: A, second: B, switch_key: KeyCode) -> Self {
        Self { first, second, switch_key, first_active: true, amount_first: 1.0 }
    }

    fn active(&mut self) -> &mut dyn CamControl {
        if self.first_active { &mut self.first } else { &mut self.second }
    }
}

impl<A: CamControl, B: CamControl> CamControl for KeySwitcher<A, B> {
    fn camera(&self) -> Camera {
        let (a, b) = (self.first.camera(), self.second.camera());
        let t = self.amount_first;
        let position = b.position + b.position.vec_to(a.position) * t;

        // When interpolating between opposite directions, the result can be
        // zero. Just use the target direction in that case.
        let dir = lerp(b.direction(), a.direction(), t);
        let dir = if dir.length2() < 1e-6 { a.direction() } else { dir };

        Camera::new(position, dir)
    }

    fn update(&mut self, delta: f32, shape: &dyn Shape) {
        const TRANSITION_DURATION: f32 = 0.3;

        let sign = if self.first_active { 1.0 } else { -1.0 };
        self.amount_first = (self.amount_first + sign * delta / TRANSITION_DURATION)
            .clamp(0.0, 1.0);
        self.active().update(delta, shape);
    }

    fn window_event(&mut self, event: &WindowEvent) {
        if let WindowEvent::KeyboardInput {
            event: KeyEvent {
                physical_key: PhysicalKey::Code(key),
                state: ElementState::Pressed,
                repeat: false,
                ..
            },
            ..
        } = event
            && *key == self.switch_key
        {
            let current = self.active().camera();
            self.active().on_control_loss();
            self.first_active = !self.first_active;
            self.active().match_view(&current);
            self.active().on_control_gain();
            return;
        }

        self.active().window_event(event);
    }

    fn device_event(&mut self, event: &DeviceEvent) {
        self.active().device_event(event);
    }

    fn match_view(&mut self, other: &Camera) {
        self.active().match_view(other);
    }
}

/// Tracks which actions are currently held down. Keyed by physical key, so
/// that a release always matches its press, regardless of layout or
/// modifiers changing in between.
pub(crate) struct HeldKeys<A>(HashMap<PhysicalKey, A>);

impl<A: Copy + PartialEq> HeldKeys<A> {
    pub(crate) fn new() -> Self {
        Self(HashMap::new())
    }

    /// Handles window events relevant for held keys. `map` maps a key press to
    /// an action. Returns `true` if the event was a key event mapped to an
    /// action.
    pub(crate) fn handle(
        &mut self,
        event: &WindowEvent,
        map: impl FnOnce(&KeyEvent) -> Option<A>,
    ) -> bool {
        match event {
            WindowEvent::KeyboardInput { event, .. } => match event.state {
                ElementState::Pressed if !event.repeat => match map(event) {
                    Some(action) => {
                        self.0.insert(event.physical_key, action);
                        true
                    }
                    None => false,
                },
                ElementState::Pressed => false,
                ElementState::Released => self.0.remove(&event.physical_key).is_some(),
            },
            WindowEvent::Focused(false) => {
                self.clear();
                false
            }
            _ => false,
        }
    }

    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }

    pub(crate) fn is_held(&self, action: A) -> bool {
        self.0.values().any(|&a| a == action)
    }

    /// Returns `1`, `0` or `-1` depending on which of the two actions are held.
    pub(crate) fn axis(&self, pos: A, neg: A) -> f32 {
        self.is_held(pos) as i8 as f32 - self.is_held(neg) as i8 as f32
    }
}

/// Returns the physical key code of the event, if any.
pub(crate) fn key_code(event: &KeyEvent) -> Option<KeyCode> {
    match event.physical_key {
        PhysicalKey::Code(code) => Some(code),
        PhysicalKey::Unidentified(_) => None,
    }
}
