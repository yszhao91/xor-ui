//! 显式设备验收入口；原测试和领域验收共享同一绘制/回读实现。
#[cfg(feature = "visual-test-support")]
use super::UIRenderContext;
#[cfg(feature = "visual-test-support")]
use std::path::Path;

#[path = "visual_capture/draw.rs"]
pub(crate) mod draw;
#[path = "visual_capture/pipeline.rs"]
mod pipeline;

/// 用现有设备与图集回读真实UI；不创建窗口、设备、业务状态或第二渲染器。
/// 输入宽高为原逻辑尺寸，只在组件绘制封口之后适配物理附件。
#[cfg(feature = "visual-test-support")]
pub fn capture_pixels(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    ctx: &mut UIRenderContext,
) -> Vec<u8> {
    let logical = (ctx.width, ctx.height);
    ctx.width = (logical.0 as f32 * ctx.scale_factor) as u32;
    ctx.height = (logical.1 as f32 * ctx.scale_factor) as u32;
    let pixels = draw::capture(device, queue, ctx);
    (ctx.width, ctx.height) = logical;
    pixels
}

/// 仅写本轮独占证据文件；覆写与目录选择由验收调用者检查。
#[cfg(feature = "visual-test-support")]
pub fn save_png(path: &Path, width: u32, height: u32, pixels: &[u8]) -> Result<(), String> {
    image::save_buffer(path, pixels, width, height, image::ColorType::Rgba8)
        .map_err(|error| error.to_string())
}
