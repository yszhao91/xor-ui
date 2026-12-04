//! 原 GPU 来源、初始化和同帧编码接线；无第二提交者。
use std::sync::Arc;
use xor_gpu::GpuContext;
use xor_render::{
    canvas::RenderCanvasRequest,
    canvas_wgpu::{CanvasRenderError, WgpuCanvasAttachments, WgpuCanvasRenderer},
    production::ProductionRendererConfig,
};
use xor_ui::{FrameStatus, UIRenderContext, WgpuBackend, WgpuExternalFrameError};

/// 在首次绘制之前异步准备场景渲染器，设备/格式/采样数均来自已有 UI backend。
///
/// 借用期间 backend 不得替换；完成后宿主持久保存 renderer，而非每帧重建。
/// 设备恢复后须丢弃旧设备依赖，再对新的 backend 调用此函数；错误原样返回。
/// 此函数只准备资源；随后调用 draw_scene_and_ui。浏览器由原事件循环调度 Future。
pub async fn prepare_scene_renderer(
    backend: &WgpuBackend,
    config: ProductionRendererConfig,
) -> Result<WgpuCanvasRenderer, CanvasRenderError> {
    // 显式类型约束证明 UI、Renderer 和独立消费者解析到同一个 xor-gpu 类型。
    let shared_context: &Arc<GpuContext> = backend.gpu_context();
    let format = backend.surface_format();
    let sample_count = backend.sample_count();
    let renderer =
        WgpuCanvasRenderer::try_with_context_async(shared_context, format, sample_count, config)
            .await?;
    // 沿原 Owner 验证 Arc 身份和附件配置；没有第二设备或伪造来源。
    if !renderer.matches_frame_target(shared_context, format, sample_count) {
        return Err(CanvasRenderError::GpuContextMismatch);
    }
    Ok(renderer)
}

/// 把真实 Renderer 场景与 UI 编码到同一帧，再由 UI 唯一提交、呈现。
///
/// 调用前宿主完成 UI 的 layout/render，并按当前物理像素尺寸生成 requests。
/// Renderer 在原入口核对设备 Arc、格式、采样数和视口；错误不吞掉。
/// 等待期间独占三个可变对象，宿主排队 resize/redraw；取消时整个 UI 事务回滚。
pub async fn draw_scene_and_ui(
    backend: &mut WgpuBackend,
    ui: &mut UIRenderContext,
    renderer: &mut WgpuCanvasRenderer,
    requests: &[RenderCanvasRequest],
) -> Result<FrameStatus, WgpuExternalFrameError<CanvasRenderError>> {
    backend
        .render_with_external_typed_async(ui, async |target| {
            renderer
                .render_frame_async(
                    target.encoder,
                    WgpuCanvasAttachments {
                        color_view: target.color_view,
                        resolve_target: target.resolve_target,
                        format: target.format,
                        width: target.width,
                        height: target.height,
                        sample_count: target.sample_count,
                    },
                    requests,
                )
                .await
        })
        .await
}
