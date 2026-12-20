mod pipeline;

use crate::pilik::utils::show_shader_errors;

const OBJECT_COUNT: u64 = 1000;
const OBJECT_STRIDE: u64 = 64;

pub struct MainRender {
    device: wgpu::Device,
    queue: wgpu::Queue,

    pub bind_group: wgpu::BindGroup,
    pub pipeline: wgpu::RenderPipeline,

    object_buffer: wgpu::Buffer,
}

impl MainRender {
    pub fn new(device: wgpu::Device, queue: wgpu::Queue) -> Self {
        let error_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);

        let object_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Main Render Object Buffer"),
            size: OBJECT_COUNT * OBJECT_STRIDE,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::VERTEX,
            mapped_at_creation: false,
        });

        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Main Render Bind Group Layout"),
            entries: &[],
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Main Render Bind Group"),
            layout: &layout,
            entries: &[]
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Main Render Pipeline Layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });

        let shader_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Main Render Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../../shaders/main.wgsl").into()),
        });

        if let Some(error) = pollster::block_on(error_scope.pop()) {
            pollster::block_on(show_shader_errors(&shader_module));
        }

        let pipeline = pipeline::create(&device, &pipeline_layout, &shader_module);

        return Self {
            device,
            queue,
            bind_group,
            pipeline,
            object_buffer,
        };
    }
    
    pub fn render(&self, view: &wgpu::TextureView) {
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Main Render Encoder"),
        });

        let color_attachments = [Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                store: wgpu::StoreOp::Store,
            },
        })];

        {
            let mut _render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Main Render Pass"),
                color_attachments: &color_attachments,
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            _render_pass.set_pipeline(&self.pipeline);
            _render_pass.set_bind_group(0, &self.bind_group, &[]);
            _render_pass.set_vertex_buffer(0, self.object_buffer.slice(..));
            _render_pass.draw(0..3, 0..1); // Draw a single triangle
        }

        self.queue.submit(std::iter::once(encoder.finish()));
    }
}
