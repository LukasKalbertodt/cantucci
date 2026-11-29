use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use cgmath::{Point3, Rad};
use winit::{
    event::{Event, VirtualKeyCode, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::Window,
};

use crate::{
    camera::Projection,
    control::{CamControl, Fly as FlyControl, KeySwitcher, Orbit as OrbitControl},
    event::{EventHandler, EventResponse, QuitHandler},
    prelude::*,
    shape::{Shape, Sphere},
    sky::Sky,
    wgpu::{DrawContext, Wgpu},
};


const WINDOW_TITLE: &'static str = "Cantucci ◕ ◡ ◕";

pub(crate) async fn run() -> Result<()> {
    let event_loop = EventLoop::new();
    debug!("Created event loop");

    let window = Window::new(&event_loop).context("failed to open window")?;
    window.set_title(WINDOW_TITLE);
    // TODO: maybe chose initial dimension of the window
    debug!("Created window");

    let mut app = App::new(Rc::new(window)).await.context("failed to initialize `App`")?;

    info!("Initialized app");
    event_loop.run(move |event, _, control_flow| {
        match event {
            Event::MainEventsCleared => app.update(),
            Event::RedrawRequested(_) => {
                if let Err(e) = app.draw() {
                    eprintln!("{:?}", e);
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::LoopDestroyed => info!("Bye :-)"),

            // Explicitly list all the events we don't handle (currently)
            Event::NewEvents(_)
            | Event::UserEvent(_)
            | Event::Suspended
            | Event::Resumed
            | Event::RedrawEventsCleared => {}

            // Forward window and device events to handlers.
            event => {
                let resp = app.handle_event(&event);
                if resp == EventResponse::Quit {
                    *control_flow = ControlFlow::Exit;
                }
            }
        }
    });
}

struct App {
    window: Rc<Window>,
    wgpu: Wgpu,

    control: KeySwitcher<OrbitControl, FlyControl>,
    fps_timer: FpsTimer,
    last_update: Instant,

    sky: Sky,
    shape: Box<dyn Shape>,
}

impl App {
    async fn new(window: Rc<Window>) -> Result<Self> {
        let wgpu = Wgpu::new(&window).await.context("failed to initialize wgpu")?;

        // Initialize our projection parameters.
        let proj = Projection::new(Rad(1.0), 0.000_04..10.0, window.inner_size().into());

        let orbit = OrbitControl::around(Point3::new(0.0, 0.0, 0.0), proj);
        let fly = FlyControl::new(orbit.camera().clone(), window.clone());
        let switcher = KeySwitcher::new(orbit, fly, VirtualKeyCode::F);

        let sky = Sky::new(&wgpu.device, wgpu.swap_chain_format)?;
        let shape = Box::new(Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0));

        Ok(Self {
            window,
            wgpu,

            control: switcher,
            fps_timer: FpsTimer::new(),
            last_update: Instant::now(),

            sky,
            shape,
        })
    }

    fn update(&mut self) {
        let now = Instant::now();
        let delta = now - self.last_update;
        self.last_update = now;

        self.control.update(delta.as_secs_f32(), &*self.shape);
    }

    fn draw(&mut self) -> Result<()> {
        self.fps_timer.register_frame();
        if let Some(fps) = self.fps_timer.report_fps() {
            self.window.set_title(&format!("{} ({:.1} fps)", WINDOW_TITLE, fps))
        }

        let frame = self.wgpu.swap_chain
            .get_current_frame()
            .context("Failed to acquire next swap chain texture")?
            .output;

        let draw_ctx = DrawContext {
            queue: &self.wgpu.queue,
            device: &self.wgpu.device,
            frame: &frame,
            depth_buffer: &self.wgpu.depth_buffer,
        };

        self.sky.dome().draw(draw_ctx, &self.control.camera());

        self.window.request_redraw();
        Ok(())
    }
}

impl EventHandler for App {
    fn handle_event(&mut self, e: &Event<()>) -> EventResponse {
        if let Event::WindowEvent {
            event: WindowEvent::Resized(new_size),
            ..
        } = e
        {
            self.wgpu.recreate_swap_chain(*new_size);
            self.control.projection_mut().set_aspect_ratio(new_size.width, new_size.height);
            trace!("Window dimension changed to {:?}", new_size);
            return EventResponse::Break;
        }

        crate::event::handle_with(e, &mut [&mut QuitHandler, &mut self.control])
    }
}



/// How often the FPS are reported. Longer times lead to more delay and more
/// smoothing.
const REPORT_INTERVAL: Duration = Duration::from_millis(250);

pub(crate) struct FpsTimer {
    last_report: Instant,
    frames_since_last_report: u32,
}

impl FpsTimer {
    fn new() -> Self {
        Self {
            last_report: Instant::now(),
            frames_since_last_report: 0,
        }
    }

    fn register_frame(&mut self) {
        self.frames_since_last_report += 1;
    }

    /// Returns `Some(fps)` every `REPORT_INTERVAL`.
    pub(crate) fn report_fps(&mut self) -> Option<f64> {
        let elapsed = self.last_report.elapsed();
        if elapsed >= REPORT_INTERVAL {
            let fps = self.frames_since_last_report as f64 / elapsed.as_secs_f64();
            self.last_report = Instant::now();
            self.frames_since_last_report = 0;

            Some(fps)
        } else {
            None
        }
    }
}

