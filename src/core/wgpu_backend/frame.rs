//! 同步与异步回调共用唯一帧事务；宿主独占 Surface 和提交/呈现。
use super::{FrameStatus, WgpuBackend, WgpuExternalFrameError, WgpuFrameTarget, WgpuRenderError};
use crate::core::renderer::UIRenderContext;
#[path = "frame/output.rs"]
mod output;
#[path = "frame/transaction.rs"]
mod transaction;
use transaction::FrameTransaction;

#[cfg(all(test, windows))]
#[path = "frame/async_tests.rs"]
mod async_tests;

impl WgpuBackend {
    /// 旧 String 外部入口保持原错误类型，同步回调不使用阻塞异步执行器。
    pub fn render_with_external<F>(
        &mut self,
        ctx: &mut UIRenderContext,
        render_external: F,
    ) -> Result<FrameStatus, WgpuRenderError>
    where
        F: FnOnce(&mut WgpuFrameTarget<'_>) -> Result<(), String>,
    {
        self.render_with_external_typed(ctx, render_external)
            .map_err(WgpuExternalFrameError::into_legacy)
    }

    /// 绘制并提交当前 UI 帧；无需外部异步准备时可直接用于原生或 Web。
    pub fn render(&mut self, ctx: &mut UIRenderContext) -> Result<FrameStatus, WgpuRenderError> {
        self.render_with_external(ctx, |_| Ok(()))
    }

    /// 隐藏窗口首帧准备；同设备离屏提交不代表 Surface 已呈现。
    pub fn prepare_with_external<F>(
        &mut self,
        ctx: &mut UIRenderContext,
        render_external: F,
    ) -> Result<FrameStatus, WgpuRenderError>
    where
        F: FnOnce(&mut WgpuFrameTarget<'_>) -> Result<(), String>,
    {
        self.render_frame_target(ctx, render_external, true)
            .map_err(WgpuExternalFrameError::into_legacy)
    }

    /// 在同一 Surface 帧内调用外部 Canvas，再按原层序叠加 UI。
    /// 外部只编码到借出的目标，不得自行提交、替换编码器或呈现 Surface。
    pub fn render_with_external_typed<F, E>(
        &mut self,
        ctx: &mut UIRenderContext,
        render_external: F,
    ) -> Result<FrameStatus, WgpuExternalFrameError<E>>
    where
        F: FnOnce(&mut WgpuFrameTarget<'_>) -> Result<(), E>,
    {
        self.render_frame_target(ctx, render_external, false)
    }

    fn render_frame_target<F, E>(
        &mut self,
        ctx: &mut UIRenderContext,
        render_external: F,
        prepare: bool,
    ) -> Result<FrameStatus, WgpuExternalFrameError<E>>
    where
        F: FnOnce(&mut WgpuFrameTarget<'_>) -> Result<(), E>,
    {
        let Some(mut frame) = FrameTransaction::begin(self, ctx, prepare, false)
            .map_err(WgpuExternalFrameError::Surface)?
        else {
            return Ok(FrameStatus::SkippedZeroSize);
        };
        let result = render_external(&mut frame.target());
        frame.finish(result)
    }

    /// 可等待外部 GPU 准备的 String 入口；Web 不同步阻塞事件循环。
    pub async fn render_with_external_async<F>(
        &mut self,
        ctx: &mut UIRenderContext,
        render_external: F,
    ) -> Result<FrameStatus, WgpuRenderError>
    where
        F: for<'frame> AsyncFnOnce(WgpuFrameTarget<'frame>) -> Result<(), String>,
    {
        self.render_with_external_typed_async(ctx, render_external)
            .await
            .map_err(WgpuExternalFrameError::into_legacy)
    }

    /// 同帧异步 Canvas 入口，按值传入仅在回调期间有效的借用目标，不要求 Send。
    ///
    /// 等待期间独占 backend/context；宿主应排队 resize/redraw，不能跨 await
    /// 保持会被事件回调再次借用的 RefCell 动态借用。取消或外部失败会先丢弃整个
    /// 共同帧，参与者不发布历史。所有平台跨 await 只持有自有纹理；成功后同步
    /// 获取当前 Surface 并全屏绘制、提交、呈现，取消时尚未取得 Surface。
    /// 自有目标按尺寸/格式复用，每 backend 一张；常用 RGBA/BGRA8 为 4 字节/像素。
    /// 该边界解决持 Surface 跨 await 遭遇失效，不宣称已取帧后任意设备竞态已关闭。
    pub async fn render_with_external_typed_async<F, E>(
        &mut self,
        ctx: &mut UIRenderContext,
        render_external: F,
    ) -> Result<FrameStatus, WgpuExternalFrameError<E>>
    where
        F: for<'frame> AsyncFnOnce(WgpuFrameTarget<'frame>) -> Result<(), E>,
    {
        self.render_frame_target_async(ctx, render_external, false)
            .await
    }

    /// 异步离屏首帧准备；不获取交换链，也不冒充真实呈现。
    pub async fn prepare_with_external_async<F>(
        &mut self,
        ctx: &mut UIRenderContext,
        render_external: F,
    ) -> Result<FrameStatus, WgpuRenderError>
    where
        F: for<'frame> AsyncFnOnce(WgpuFrameTarget<'frame>) -> Result<(), String>,
    {
        self.prepare_with_external_typed_async(ctx, render_external)
            .await
            .map_err(WgpuExternalFrameError::into_legacy)
    }

    /// 离屏准备保留外部错误类型，其取消与原共同帧回滚合同相同。
    pub async fn prepare_with_external_typed_async<F, E>(
        &mut self,
        ctx: &mut UIRenderContext,
        render_external: F,
    ) -> Result<FrameStatus, WgpuExternalFrameError<E>>
    where
        F: for<'frame> AsyncFnOnce(WgpuFrameTarget<'frame>) -> Result<(), E>,
    {
        self.render_frame_target_async(ctx, render_external, true)
            .await
    }

    async fn render_frame_target_async<F, E>(
        &mut self,
        ctx: &mut UIRenderContext,
        render_external: F,
        prepare: bool,
    ) -> Result<FrameStatus, WgpuExternalFrameError<E>>
    where
        F: for<'frame> AsyncFnOnce(WgpuFrameTarget<'frame>) -> Result<(), E>,
    {
        let Some(mut frame) = FrameTransaction::begin(self, ctx, prepare, true)
            .map_err(WgpuExternalFrameError::Surface)?
        else {
            return Ok(FrameStatus::SkippedZeroSize);
        };
        let result = render_external(frame.target()).await;
        frame.finish(result)
    }
}
