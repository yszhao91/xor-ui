//! 原有帧状态与共享附件；真实设备Context随宿主帧出口传递。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameStatus {
    Presented,
    SkippedZeroSize,
    RecoveredSurface,
    /// 同设备离屏准备已提交，不代表窗口已经呈现。
    PreparedOffscreen,
}

/// 共享给外部渲染引擎的当前帧目标。
///
/// Xor UI 仍然拥有窗口、Surface 和提交/呈现时序；游戏或编辑器渲染器只向
/// `color_view` 编码命令，不得自行呈现 Surface。`sample_count` 必须用于外部
/// 管线创建，确保场景画布与 UI 使用同一附件配置。
pub struct WgpuFrameTarget<'a> {
    /// 真实宿主创建本帧编码器/附件的来源；场景入口须与自身持有的Arc核对。
    /// 此开放旧结构不是任意裸附件的身份认证器，不能手工拼装其他设备资源。
    pub gpu_context: &'a std::sync::Arc<xor_gpu::GpuContext>,
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
    /// 原宿主共同帧封套；外部只编码，不替换encoder或自行submit。
    pub encoder: &'a mut xor_gpu::GpuFrameEncoder,
    pub color_view: &'a wgpu::TextureView,
    pub resolve_target: Option<&'a wgpu::TextureView>,
    /// 实际颜色附件/resolve 视图的格式；Web Canvas 底层存储可以是对应 Unorm。
    pub format: wgpu::TextureFormat,
    pub width: u32,
    pub height: u32,
    pub sample_count: u32,
    pub scale_factor: f64,
}
