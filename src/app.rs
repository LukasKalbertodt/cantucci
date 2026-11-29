use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use lina::Point3f;
use winit::{
    application::ApplicationHandler,
    event::{DeviceEvent, DeviceId, ElementState, KeyEvent, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};

use crate::{
    control::{CamControl, Fly, KeySwitcher, Orbit},
    gpu::Gpu,
    prelude::*,
    renderer::{IMMEDIATE_SIZE, Renderer},
    shape::{Shape, Torus},
};


const WINDOW_TITLE: &str = "Cantucci ◕ ◡ ◕";

pub(crate) fn run() -> Result<()> {
    let event_loop = EventLoop::new().context("failed to create event loop")?;
    let mut handler = Handler { app: None, error: None };
    event_loop.run_app(&mut handler)?;
    handler.error.map_or(Ok(()), Err)
}

/// Creates the `App` once the event loop is ready and forwards events to it.
struct Handler {
    app: Option<App>,
    error: Option<Error>,
}

impl Handler {
    fn handle(&mut self, event_loop: &ActiveEventLoop, f: impl FnOnce(&mut App) -> Result<()>) {
        let Some(app) = &mut self.app else { return };
        if let Err(e) = f(app) {
            self.error = Some(e);
            event_loop.exit();
        }
    }
}

impl ApplicationHandler for Handler {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.app.is_some() {
            return;
        }

        match App::new(event_loop) {
            Ok(app) => self.app = Some(app),
            Err(e) => {
                self.error = Some(e.context("failed to initialize app"));
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        self.handle(event_loop, |app| app.window_event(event_loop, event));
    }

    fn device_event(&mut self, event_loop: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        self.handle(event_loop, |app| {
            app.control.device_event(&event);
            Ok(())
        });
    }
}

struct App {
    window: Arc<Window>,
    gpu: Gpu,
    renderer: Renderer,

    control: KeySwitcher<Orbit, Fly>,
    fps_timer: FpsTimer,
    last_update: Instant,

    shape: Box<dyn Shape>,
}

impl App {
    fn new(event_loop: &ActiveEventLoop) -> Result<Self> {
        let window = event_loop
            .create_window(Window::default_attributes().with_title(WINDOW_TITLE))
            .context("failed to open window")?;
        let window = Arc::new(window);

        let gpu = pollster::block_on(Gpu::new(
            window.clone(),
            event_loop.owned_display_handle(),
            IMMEDIATE_SIZE,
        ))?;

        let orbit = Orbit::around(Point3f::origin());
        let fly = Fly::new(orbit.camera(), window.clone());
        let control = KeySwitcher::new(orbit, fly, KeyCode::KeyF);

        let shape = Box::new(Torus { major_radius: 1.0, minor_radius: 0.35 });
        let renderer = Renderer::new(&gpu, &*shape);

        info!("Initialized app");
        Ok(Self {
            window,
            gpu,
            renderer,
            control,
            fps_timer: FpsTimer::new(),
            last_update: Instant::now(),
            shape,
        })
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, event: WindowEvent) -> Result<()> {
        match event {
            WindowEvent::CloseRequested
            | WindowEvent::KeyboardInput {
                event: KeyEvent {
                    physical_key: PhysicalKey::Code(KeyCode::Escape),
                    state: ElementState::Pressed,
                    ..
                },
                ..
            } => event_loop.exit(),
            WindowEvent::Resized(size) => self.gpu.resize(size),
            WindowEvent::RedrawRequested => {
                self.update();
                self.draw()?;
                self.window.request_redraw();
            }
            event => self.control.window_event(&event),
        }

        Ok(())
    }

    fn update(&mut self) {
        let now = Instant::now();
        let delta = now - self.last_update;
        self.last_update = now;

        self.control.update(delta.as_secs_f32(), &*self.shape);
    }

    fn draw(&mut self) -> Result<()> {
        if let Some(fps) = self.fps_timer.register_frame() {
            self.window.set_title(&format!("{WINDOW_TITLE} ({fps:.1} fps)"));
        }

        let Some(frame) = self.gpu.next_frame()? else { return Ok(()) };
        let view = frame.texture.create_view(&Default::default());
        self.renderer.draw(&self.gpu, &view, &self.control.camera(), &*self.shape);
        self.window.pre_present_notify();
        self.gpu.queue.present(frame);

        Ok(())
    }
}


/// How often the FPS are reported. Longer times lead to more delay and more
/// smoothing.
const REPORT_INTERVAL: Duration = Duration::from_millis(250);

struct FpsTimer {
    last_report: Instant,
    frames_since_last_report: u32,
}

impl FpsTimer {
    fn new() -> Self {
        Self { last_report: Instant::now(), frames_since_last_report: 0 }
    }

    /// Registers a frame and returns `Some(fps)` every `REPORT_INTERVAL`.
    fn register_frame(&mut self) -> Option<f64> {
        self.frames_since_last_report += 1;
        let elapsed = self.last_report.elapsed();
        if elapsed < REPORT_INTERVAL {
            return None;
        }

        let fps = self.frames_since_last_report as f64 / elapsed.as_secs_f64();
        self.last_report = Instant::now();
        self.frames_since_last_report = 0;
        Some(fps)
    }
}
