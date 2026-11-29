use crate::{camera::Camera, gpu::Gpu};


/// Data passed to the shader as immediates. Has to match `Immediates` in
/// `main.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Immediates {
    cam_pos: [f32; 3],
    tan_half_fov: f32,
    cam_dir: [f32; 3],
    aspect_ratio: f32,
    cam_up: [f32; 3],
    _padding: f32,
}

/// Vertical field of view in radians.
const FOV: f32 = 1.0;

pub(crate) const IMMEDIATE_SIZE: u32 = size_of::<Immediates>() as u32;

/// Renders the scene with a single fullscreen pass.
pub(crate) struct Renderer {
    pipeline: wgpu::RenderPipeline,
}

impl Renderer {
    pub(crate) fn new(gpu: &Gpu) -> Self {
        let device = &gpu.device;
        let module = device.create_shader_module(wgpu::include_wgsl!("shaders/main.wgsl"));
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[],
            immediate_size: IMMEDIATE_SIZE,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("main"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: None,
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: None,
                compilation_options: Default::default(),
                targets: &[Some(gpu.format().into())],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        Self { pipeline }
    }

    pub(crate) fn draw(&self, gpu: &Gpu, target: &wgpu::TextureView, camera: &Camera) {
        let (dir, up) = (camera.direction(), camera.up());
        let imme = Immediates {
            cam_pos: camera.position.into(),
            tan_half_fov: (FOV / 2.0).tan(),
            cam_dir: dir.into(),
            aspect_ratio: gpu.aspect_ratio(),
            cam_up: up.into(),
            _padding: 0.0,
        };

        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_immediates(0, bytemuck::bytes_of(&imme));
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([encoder.finish()]);
    }
}
