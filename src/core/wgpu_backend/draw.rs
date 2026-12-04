//! 形状与文字/图像批次编码从旧宿主机械迁出；绘制语义保持。
use crate::core::renderer::{RenderSegment, ShapeRenderer, TextRenderData, UIRenderContext};
use std::sync::Arc;
use wgpu::util::DeviceExt;
mod canvas_phase;
pub(super) use canvas_phase::UiShapePhase;

pub(super) struct TextureBatch {
    pub(super) bind_group: wgpu::BindGroup,
    pub(super) vertex_buffer: wgpu::Buffer,
    pub(super) index_buffer: wgpu::Buffer,
    pub(super) index_count: u32,
}

pub(super) fn prepare_texture_batch(
    device: &wgpu::Device,
    pipeline: &wgpu::RenderPipeline,
    view: Option<&Arc<wgpu::TextureView>>,
    sampler: Option<&Arc<wgpu::Sampler>>,
    data: &TextRenderData,
) -> Option<TextureBatch> {
    if data.vertices.is_empty() {
        return None;
    }
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        layout: &pipeline.get_bind_group_layout(1),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(view?.as_ref()),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(sampler?.as_ref()),
            },
        ],
        label: Some("Xor UI texture batch bind group"),
    });
    let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Xor UI texture vertices"),
        contents: bytemuck::cast_slice(&data.vertices),
        usage: wgpu::BufferUsages::VERTEX,
    });
    let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Xor UI texture indices"),
        contents: bytemuck::cast_slice(&data.indices),
        usage: wgpu::BufferUsages::INDEX,
    });
    Some(TextureBatch {
        bind_group,
        vertex_buffer,
        index_buffer,
        index_count: data.indices.len() as u32,
    })
}

/// Canvas两侧复用同一批次编码，裁剪和层序只在此处拥有一份实现。
pub(super) struct UiPass<'a> {
    pub(super) attachment_view: &'a wgpu::TextureView,
    pub(super) resolve_target: Option<&'a wgpu::TextureView>,
    pub(super) pipeline: &'a wgpu::RenderPipeline,
    pub(super) bind_group: &'a wgpu::BindGroup,
    pub(super) renderer: &'a ShapeRenderer,
    /// Surface真实附件尺寸；UIRenderContext.width/height是逻辑布局尺寸。
    pub(super) target_size: (u32, u32),
    pub(super) image: Option<(&'a wgpu::RenderPipeline, &'a TextureBatch)>,
    pub(super) text: Option<(&'a wgpu::RenderPipeline, &'a TextureBatch)>,
}

impl UiPass<'_> {
    pub(super) fn draw_segments(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        ctx: &UIRenderContext,
        segments: &[RenderSegment],
        phase: UiShapePhase,
        label: &'static str,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some(label),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: self.attachment_view,
                depth_slice: None,
                resolve_target: self.resolve_target,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        for segment in segments {
            let Some([x, y, width, height]) = ctx.segment_scissor(segment, self.target_size) else {
                continue;
            };
            pass.set_scissor_rect(x, y, width, height);
            let range = phase.range(segment);
            if !range.is_empty()
                && let (Some(vertices), Some(indices)) = (
                    self.renderer.vertex_buffer.as_ref(),
                    self.renderer.index_buffer.as_ref(),
                )
            {
                pass.set_pipeline(self.pipeline);
                pass.set_bind_group(0, self.bind_group, &[]);
                pass.set_vertex_buffer(0, vertices.slice(..));
                pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(range, 0, 0..1);
            }
            // 三种管线在同一个RenderPass内切换；不按每次clip开关重复创建Pass。
            for (batch, range) in [
                (self.image, segment.image.clone()),
                (self.text, segment.text.clone()),
            ] {
                let Some((pipeline, batch)) = batch else {
                    continue;
                };
                let range = range.start.min(batch.index_count)..range.end.min(batch.index_count);
                if range.is_empty() {
                    continue;
                }
                pass.set_pipeline(pipeline);
                pass.set_bind_group(0, self.bind_group, &[]);
                pass.set_bind_group(1, &batch.bind_group, &[]);
                pass.set_vertex_buffer(0, batch.vertex_buffer.slice(..));
                pass.set_index_buffer(batch.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(range, 0, 0..1);
            }
        }
    }
}
