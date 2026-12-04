//! Canvas失败时用独立清屏命令归还已取得的Surface图像，原外部错误仍由调用者返回。
use super::WgpuBackend;

pub(super) fn encode_frame_clear(
    encoder: &mut wgpu::CommandEncoder,
    attachment_view: &wgpu::TextureView,
    resolve_target: Option<&wgpu::TextureView>,
    color: [f32; 4],
) {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("Xor UI frame clear"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: attachment_view,
            depth_slice: None,
            resolve_target,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color {
                    r: color[0] as f64,
                    g: color[1] as f64,
                    b: color[2] as f64,
                    a: color[3] as f64,
                }),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
}

impl WgpuBackend {
    /// 仅归还成功acquire的窗口图像；不能把失败Canvas的原encoder提交出去。
    pub(super) fn present_failed_frame(&self, output: wgpu::SurfaceTexture, color: [f32; 4]) {
        if self.gpu_context.ensure_available().is_err() {
            return;
        }
        let view = output.texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(self.render_format),
            ..Default::default()
        });
        let mut encoder = self
            .gpu_context
            .create_frame_encoder(Some("Xor UI failed Canvas clear-only encoder"));
        let attachment_view = if self.sample_count == 1 {
            &view
        } else {
            &self.msaa_view
        };
        encode_frame_clear(
            &mut encoder,
            attachment_view,
            (self.sample_count > 1).then_some(&view),
            color,
        );
        // 当前Vulkan HAL的discard为空操作；完成clear→submit→present才真正归还图像。
        // clear-only没有Canvas参与者，不得推进任何renderer历史。
        // 若Context本身已损坏而拒绝提交，只能丢弃图像，不能旁路原共同协议。
        if self.gpu_context.submit_frame(encoder.finish()).is_ok() {
            output.present();
        }
    }
}
