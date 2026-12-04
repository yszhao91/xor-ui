//! 原UI Pass回读的逻辑区域比较，不增加渲染实现。
use super::*;
pub(super) fn frame(
    runtime: &mut crate::UiRuntime,
    ctx: &mut UIRenderContext,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
) -> Vec<u8> {
    // 原144/44入口的附件尺寸保持不变；仅布局阶段沿原App合同使用逻辑窗口。
    let physical = (ctx.width, ctx.height);
    let logical = (
        (physical.0 as f32 / ctx.scale_factor).round().max(1.0) as u32,
        (physical.1 as f32 / ctx.scale_factor).round().max(1.0) as u32,
    );
    ctx.resize_viewport(logical.0, logical.1, ctx.scale_factor);
    ctx.clear();
    runtime.render(ctx);
    let tooltip = super::tooltip_edges::assert_geometry(ctx);
    ctx.resize_viewport(physical.0, physical.1, ctx.scale_factor);
    let pixels = crate::core::renderer::capture_test_pixels(device, queue, ctx);
    if let Some(bounds) = tooltip {
        super::tooltip_edges::assert_pixels(ctx, &pixels, bounds);
    }
    pixels
}
pub(super) fn changed(a: &[u8], b: &[u8], ctx: &UIRenderContext, bounds: Rect) -> usize {
    let scale = ctx.scale_factor;
    let x0 = (bounds.x * scale).floor().max(0.) as u32;
    let x1 = (bounds.right() * scale).ceil().min(ctx.width as f32) as u32;
    let y0 = (bounds.y * scale).floor().max(0.) as u32;
    let y1 = (bounds.bottom() * scale).ceil().min(ctx.height as f32) as u32;
    let mut count = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            let index = ((y * ctx.width + x) * 4) as usize;
            count += usize::from(a[index..index + 4] != b[index..index + 4]);
        }
    }
    count
}
pub(super) fn save(output: &std::path::Path, name: &str, ctx: &UIRenderContext, pixels: &[u8]) {
    image::save_buffer(
        output.join(name),
        pixels,
        ctx.width,
        ctx.height,
        image::ColorType::Rgba8,
    )
    .unwrap();
}
