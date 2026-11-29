use lina::{Point3f, Vec3f};

use crate::{camera::Camera, gpu::Gpu, shape::Shape};


/// Data passed to the shader as immediates. Has to match `Immediates` in
/// `main.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Immediates {
    cam_pos: Point3f,
    tan_half_fov: f32,
    cam_dir: Vec3f,
    aspect_ratio: f32,
    cam_up: Vec3f,
    _padding: f32,
    shape_params: [f32; 4],
}

/// Vertical field of view in radians.
const FOV: f32 = 1.0;

pub(crate) const IMMEDIATE_SIZE: u32 = size_of::<Immediates>() as u32;

/// Ray marches the scene in a single fullscreen pass.
pub(crate) struct Renderer {
    pipeline: wgpu::RenderPipeline,
}

impl Renderer {
    pub(crate) fn new(gpu: &Gpu, shape: &dyn Shape) -> Self {
        let device = &gpu.device;
        let source = format!("{}\n{}", include_str!("shaders/main.wgsl"), shape.wgsl());
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("main"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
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

    pub(crate) fn draw(
        &self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        camera: &Camera,
        shape: &dyn Shape,
    ) {
        let imme = Immediates {
            cam_pos: camera.position,
            tan_half_fov: (FOV / 2.0).tan(),
            cam_dir: camera.direction(),
            aspect_ratio: gpu.aspect_ratio(),
            cam_up: camera.up(),
            _padding: 0.0,
            shape_params: shape.gpu_params(),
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
