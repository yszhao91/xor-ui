//! 真实 GPU 离屏绘制与回读，仅用于显式视觉回归。
use super::super::super::UIRenderContext;
use super::pipeline::{FORMAT, Pipelines};
use wgpu::util::DeviceExt;
use wgpu::*;

pub(crate) fn capture(device: &Device, queue: &Queue, ctx: &UIRenderContext) -> Vec<u8> {
    let pipelines = Pipelines::new(device);
    let target = texture(
        device,
        ctx,
        1,
        TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
    );
    let multisample = texture(device, ctx, 4, TextureUsages::RENDER_ATTACHMENT);
    let target_view = target.create_view(&Default::default());
    let msaa_view = multisample.create_view(&Default::default());
    let uniform = buffer(
        device,
        bytemuck::cast_slice(&[
            ctx.width as f32 / ctx.scale_factor,
            ctx.height as f32 / ctx.scale_factor,
            0.0,
            0.0,
            1.0,
            0.0,
            0.0,
            1.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ]),
        BufferUsages::UNIFORM,
    );
    let group = device.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout: &pipelines.uniform_layout,
        entries: &[BindGroupEntry {
            binding: 0,
            resource: uniform.as_entire_binding(),
        }],
    });
    let image = atlas(
        device,
        &pipelines.atlas_layout,
        ctx.image_renderer.view.as_ref().unwrap(),
        ctx.image_renderer.sampler.as_ref().unwrap(),
    );
    let text = atlas(
        device,
        &pipelines.atlas_layout,
        ctx.text_renderer.font_view.as_ref().unwrap(),
        ctx.text_renderer.font_sampler.as_ref().unwrap(),
    );
    let shape_vertices = buffer(
        device,
        bytemuck::cast_slice(&ctx.shape_renderer.vertices),
        BufferUsages::VERTEX,
    );
    let shape_indices = buffer(
        device,
        bytemuck::cast_slice(&ctx.shape_renderer.indices),
        BufferUsages::INDEX,
    );
    let image_vertices = buffer(
        device,
        bytemuck::cast_slice(&ctx.image_renderer.data.vertices),
        BufferUsages::VERTEX,
    );
    let image_indices = buffer(
        device,
        bytemuck::cast_slice(&ctx.image_renderer.data.indices),
        BufferUsages::INDEX,
    );
    let text_vertices = buffer(
        device,
        bytemuck::cast_slice(&ctx.text_renderer.data.vertices),
        BufferUsages::VERTEX,
    );
    let text_indices = buffer(
        device,
        bytemuck::cast_slice(&ctx.text_renderer.data.indices),
        BufferUsages::INDEX,
    );
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("editor UI visual evidence"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &msaa_view,
                resolve_target: Some(&target_view),
                depth_slice: None,
                ops: Operations {
                    load: LoadOp::Clear(Color::BLACK),
                    store: StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        // 层序与生产后端一致，每层依次形状、图片、文字，避免覆盖层穿透。
        for segment in ctx.ordered_render_segments() {
            let Some([x, y, width, height]) =
                ctx.segment_scissor(&segment, (ctx.width, ctx.height))
            else {
                continue;
            };
            pass.set_scissor_rect(x, y, width, height);
            pass.set_pipeline(&pipelines.shape);
            pass.set_bind_group(0, &group, &[]);
            pass.set_vertex_buffer(0, shape_vertices.slice(..));
            pass.set_index_buffer(shape_indices.slice(..), IndexFormat::Uint32);
            pass.draw_indexed(segment.shape, 0, 0..1);
            pass.set_pipeline(&pipelines.image);
            pass.set_bind_group(0, &group, &[]);
            pass.set_bind_group(1, &image, &[]);
            pass.set_vertex_buffer(0, image_vertices.slice(..));
            pass.set_index_buffer(image_indices.slice(..), IndexFormat::Uint32);
            pass.draw_indexed(segment.image, 0, 0..1);
            pass.set_pipeline(&pipelines.text);
            pass.set_bind_group(0, &group, &[]);
            pass.set_bind_group(1, &text, &[]);
            pass.set_vertex_buffer(0, text_vertices.slice(..));
            pass.set_index_buffer(text_indices.slice(..), IndexFormat::Uint32);
            pass.draw_indexed(segment.text, 0, 0..1);
        }
    }
    let pitch = (ctx.width * 4).div_ceil(256) * 256;
    let readback = device.create_buffer(&BufferDescriptor {
        label: Some("UI visual readback"),
        size: u64::from(pitch) * u64::from(ctx.height),
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        target.as_image_copy(),
        TexelCopyBufferInfo {
            buffer: &readback,
            layout: TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(pitch),
                rows_per_image: Some(ctx.height),
            },
        },
        Extent3d {
            width: ctx.width,
            height: ctx.height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);
    let (tx, rx) = std::sync::mpsc::channel();
    readback.slice(..).map_async(MapMode::Read, move |result| {
        tx.send(result).unwrap();
    });
    device.poll(PollType::wait_indefinitely()).unwrap();
    rx.recv().unwrap().unwrap();
    let mapped = readback.slice(..).get_mapped_range();
    let pixels = mapped
        .chunks_exact(pitch as usize)
        .flat_map(|row| row[..(ctx.width * 4) as usize].iter().copied())
        .collect();
    drop(mapped);
    readback.unmap();
    pixels
}

fn buffer(device: &Device, data: &[u8], usage: BufferUsages) -> Buffer {
    device.create_buffer_init(&util::BufferInitDescriptor {
        label: None,
        contents: if data.is_empty() { &[0; 4] } else { data },
        usage,
    })
}

fn texture(
    device: &Device,
    ctx: &UIRenderContext,
    sample_count: u32,
    usage: TextureUsages,
) -> Texture {
    device.create_texture(&TextureDescriptor {
        label: None,
        size: Extent3d {
            width: ctx.width,
            height: ctx.height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count,
        dimension: TextureDimension::D2,
        format: FORMAT,
        usage,
        view_formats: &[],
    })
}

fn atlas(
    device: &Device,
    layout: &BindGroupLayout,
    view: &TextureView,
    sampler: &Sampler,
) -> BindGroup {
    device.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout,
        entries: &[
            BindGroupEntry {
                binding: 0,
                resource: BindingResource::TextureView(view),
            },
            BindGroupEntry {
                binding: 1,
                resource: BindingResource::Sampler(sampler),
            },
        ],
    })
}
