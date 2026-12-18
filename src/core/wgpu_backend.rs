//! 原生WGPU宿主轻装配；PSO、帧编码、附件和错误各归独立职责叶。
use std::sync::Arc;
mod acquisition;
mod device_recovery;
mod draw;
pub use device_recovery::{WgpuDeviceRecoveryError, WgpuDeviceRecoveryState};
#[cfg(test)]
mod error_tests;
mod errors;
mod failure_frame;
mod frame;
mod initialization;
mod pipelines;
mod shape_pipeline;
mod surface_format;
#[cfg(test)]
mod tests;
mod texture_pipelines;
mod types;
mod viewport;
pub use errors::{WgpuExternalFrameError, WgpuInitError, WgpuRenderError};
pub use types::{FrameStatus, WgpuFrameTarget};

pub struct WgpuBackend {
    surface_instance: wgpu::Instance,
    surface: wgpu::Surface<'static>,
    gpu_context: Arc<xor_gpu::GpuContext>,
    device: Arc<wgpu::Device>,
    queue: Arc<wgpu::Queue>,
    config: wgpu::SurfaceConfiguration,
    /// 实际颜色附件视图格式；Web Canvas 的存储格式仍由 config.format 保存。
    render_format: wgpu::TextureFormat,
    /// 异步帧等待时使用的自有单采样目标；同尺寸/格式复用，无 CPU 副本。
    /// 不跨 await 持有 Surface；每 backend 最多一张，实际字节数取决于颜色格式。
    deferred_frame_texture: Option<wgpu::Texture>,
    /// 在原初始化作用域内准备，异步帧末以一次全屏绘制传递到 Surface。
    deferred_frame_blit: xor_gpu::GpuTextureBlit,
    pipeline: wgpu::RenderPipeline,
    text_pipeline: wgpu::RenderPipeline,
    image_pipeline: wgpu::RenderPipeline,
    uniform_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    msaa_texture: wgpu::Texture,
    msaa_view: wgpu::TextureView,
    sample_count: u32,
    scale_factor: f64,
    suspended: bool,
}
