//! 原帧编码仅更换输出附件；离屏准备不冒充Surface呈现，也不增加第二提交入口。
use super::{FrameStatus, WgpuBackend, WgpuRenderError};

pub(super) enum FrameOutput {
    Surface(wgpu::SurfaceTexture, bool, wgpu::TextureFormat),
    Prepared(wgpu::Texture),
    /// 自有附件可跨 await；直到 prepare_submit 才获取 Surface 纹理。
    /// 原生同样不能持 Surface 等待设备失效：wgpu 29 对 lost discard 会 panic。
    DeferredSurface(wgpu::Texture),
}

impl FrameOutput {
    pub(super) fn acquire(
        backend: &mut WgpuBackend,
        prepare: bool,
        defer_surface: bool,
    ) -> Result<Self, WgpuRenderError> {
        if defer_surface && !prepare {
            let size = wgpu::Extent3d {
                width: backend.config.width,
                height: backend.config.height,
                depth_or_array_layers: 1,
            };
            if backend
                .deferred_frame_texture
                .as_ref()
                .is_none_or(|texture| {
                    texture.size() != size || texture.format() != backend.render_format
                })
            {
                backend.deferred_frame_texture = Some(Self::owned_texture(backend, true));
            }
            return Ok(Self::DeferredSurface(
                backend
                    .deferred_frame_texture
                    .as_ref()
                    .expect("异步目标已按当前尺寸/格式准备")
                    .clone(),
            ));
        }
        if !prepare {
            return backend
                .acquire_frame()
                .map(|(frame, recovered)| Self::Surface(frame, recovered, backend.render_format));
        }
        Ok(Self::Prepared(Self::owned_texture(backend, false)))
    }

    fn owned_texture(backend: &WgpuBackend, blit_source: bool) -> wgpu::Texture {
        // 真实颜色视图格式单采样存储；Texture.clone 只保留句柄，不复制 CPU/GPU 像素。
        backend.device.create_texture(&wgpu::TextureDescriptor {
            label: Some(if blit_source {
                "Xor UI deferred asynchronous frame"
            } else {
                "Xor UI hidden-window first-frame preparation"
            }),
            size: wgpu::Extent3d {
                width: backend.config.width,
                height: backend.config.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: backend.render_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | if blit_source {
                    wgpu::TextureUsages::TEXTURE_BINDING
                } else {
                    wgpu::TextureUsages::empty()
                },
            view_formats: &[],
        })
    }

    pub(super) fn view(&self) -> wgpu::TextureView {
        let (texture, format) = match self {
            Self::Surface(frame, _, format) => (&frame.texture, *format),
            Self::Prepared(texture) => (texture, texture.format()),
            Self::DeferredSurface(texture) => (texture, texture.format()),
        };
        texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(format),
            ..Default::default()
        })
    }

    /// 原共同帧的最后同步步骤；全屏绘制后立即 submit/present，期间不 await。
    pub(super) fn prepare_submit(
        &mut self,
        backend: &mut WgpuBackend,
        encoder: &mut xor_gpu::GpuFrameEncoder,
    ) -> Result<(), WgpuRenderError> {
        if let Self::DeferredSurface(texture) = self {
            let (frame, recovered) = backend.acquire_frame()?;
            let source = texture.create_view(&Default::default());
            let target = frame.texture.create_view(&wgpu::TextureViewDescriptor {
                format: Some(backend.render_format),
                ..Default::default()
            });
            // 同一 shader Owner 处理逐像素传递；sRGB 视图读写自动解码/编码。
            // 仍是原共同 encoder 的一次提交，不改原 MSAA resolve 或 gamma。
            backend
                .deferred_frame_blit
                .encode(encoder, &source, &target);
            *self = Self::Surface(frame, recovered, backend.render_format);
        }
        Ok(())
    }

    pub(super) fn failed(self, backend: &WgpuBackend, color: [f32; 4]) {
        if let Self::Surface(frame, _, _) = self {
            backend.present_failed_frame(frame, color);
        }
    }

    pub(super) fn finish(self) -> FrameStatus {
        match self {
            Self::Surface(frame, recovered, _) => {
                frame.present();
                if recovered {
                    FrameStatus::RecoveredSurface
                } else {
                    FrameStatus::Presented
                }
            }
            Self::Prepared(_) => FrameStatus::PreparedOffscreen,
            Self::DeferredSurface(_) => unreachable!("呈现前必须完成同步 Surface 全屏绘制"),
        }
    }
}
