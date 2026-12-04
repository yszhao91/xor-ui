//! 原窗口/DPI/Uniform更新及设备访问；没有改变附件或写入布局。
use super::WgpuBackend;
use crate::core::renderer::UIRenderContext;
use std::sync::Arc;

impl WgpuBackend {
    /// Create a render context backed by the unified font and glyph resources.
    pub fn create_render_context(&self) -> Result<UIRenderContext, crate::core::FontError> {
        let logical_width = (self.config.width as f64 / self.scale_factor).max(1.0) as u32;
        let logical_height = (self.config.height as f64 / self.scale_factor).max(1.0) as u32;
        UIRenderContext::new_with_scale_factor(
            logical_width,
            logical_height,
            self.scale_factor as f32,
            crate::core::current_theme(),
            Arc::clone(&self.device),
            Arc::clone(&self.queue),
        )
    }

    /// 调整窗口大小
    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            self.suspended = true;
            return;
        }

        self.suspended = false;

        self.config.width = width;
        self.config.height = height;
        if self.gpu_context.ensure_available().is_err() {
            return;
        }
        self.surface.configure(&self.device, &self.config);

        // 重新创建 MSAA 纹理
        self.msaa_texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("MSAA Texture"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: self.sample_count,
            dimension: wgpu::TextureDimension::D2,
            format: self.render_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });

        self.msaa_view = self
            .msaa_texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        self.update_viewport_uniform();
    }

    /// Update the logical-to-physical scale used by layout and rendering.
    pub fn set_scale_factor(&mut self, scale_factor: f64) {
        self.scale_factor = scale_factor.max(0.1);
        self.update_viewport_uniform();
    }

    pub fn scale_factor(&self) -> f64 {
        self.scale_factor
    }

    /// 将当前 Surface 的逻辑尺寸与 DPI 同步到既有渲染上下文。
    ///
    /// 该路径保留字体系统和纹理图集，避免窗口缩放期间反复发现字体与上传字形。
    pub fn sync_render_context_viewport(&self, context: &mut UIRenderContext) -> bool {
        let logical_width = (self.config.width as f64 / self.scale_factor).max(1.0) as u32;
        let logical_height = (self.config.height as f64 / self.scale_factor).max(1.0) as u32;
        context.resize_viewport(logical_width, logical_height, self.scale_factor as f32)
    }

    fn update_viewport_uniform(&self) {
        if self.gpu_context.ensure_available().is_err() {
            return;
        }
        let logical_width = self.config.width as f32 / self.scale_factor as f32;
        let logical_height = self.config.height as f32 / self.scale_factor as f32;
        self.queue.write_buffer(
            &self.uniform_buffer,
            0,
            bytemuck::cast_slice(&[
                logical_width,
                logical_height,
                0.0f32,
                0.0f32,
                1.0f32,
                0.0f32,
                0.0f32,
                1.0f32,
                0.0f32,
                0.0f32,
                0.0f32,
                0.0f32,
            ]),
        );
    }

    /// 获取 device 引用（用于高级用法）
    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    /// 当前宿主的真实共享设备来源，供场景渲染器在帧外准备资源。
    /// 设备恢复后必须重新取新 backend 的来源并重建依赖；持有旧 Arc 不会恢复旧设备。
    /// 这里只借出来源，不移交 Surface，也不授权另行提交 UI 的共同帧。
    pub fn gpu_context(&self) -> &Arc<xor_gpu::GpuContext> {
        &self.gpu_context
    }

    /// 当前 Surface 的渲染视图格式；Web 上可与 Canvas 存储格式的 sRGB 标记不同。
    /// 设备恢复后须与新来源一起重新取得；实际帧仍以 WgpuFrameTarget 的格式准入。
    pub fn surface_format(&self) -> wgpu::TextureFormat {
        self.render_format
    }

    /// 当前 UI 共享颜色附件的采样数，不是场景内部后处理或 MSAA 质量设置。
    /// 设备恢复后须重新取得；编码时仍须与当前帧目标匹配。
    pub fn sample_count(&self) -> u32 {
        self.sample_count
    }

    /// 获取 queue 引用（用于高级用法）
    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }
}
