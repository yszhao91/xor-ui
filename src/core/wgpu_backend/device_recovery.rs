//! 设备失效后退休旧Surface/UI owner，再经原工厂闭合请求新Context。
use super::{WgpuBackend, WgpuInitError};
use crate::core::{FontError, UIRenderContext};
use std::{error::Error, fmt, future::Future, sync::Arc};
use winit::window::Window;
use xor_gpu::GpuDeviceLostInfo;

/// 同一宿主 GPU 槽的持久恢复状态；必须跨异步调用与取消保留，不能每次临时创建。
/// 只记录真实回调的首故障，不持有旧设备；恢复成功发布新 pair 后才清除。
#[derive(Debug, Default)]
pub struct WgpuDeviceRecoveryState {
    pending_loss: Option<GpuDeviceLostInfo>,
}
impl WgpuDeviceRecoveryState {
    /// 尚未恢复的原始首故障；取消或重建失败后仍可查看并重试。
    pub fn pending_loss(&self) -> Option<&GpuDeviceLostInfo> {
        self.pending_loss.as_ref()
    }
}

/// 失效设备不能回滚为有效；失败保持作者CPU数据，但GPU槽明确为空。
#[derive(Debug)]
pub enum WgpuDeviceRecoveryError {
    /// 新Adapter/Device/Surface/UI管线创建失败。
    Backend {
        loss: GpuDeviceLostInfo,
        source: WgpuInitError,
    },
    /// 新字体、图集和UI上下文创建失败，候选backend未发布。
    Context {
        loss: GpuDeviceLostInfo,
        source: FontError,
    },
}
impl WgpuDeviceRecoveryError {
    /// 原设备的首故障，与新设备重建失败分别保存。
    pub fn loss(&self) -> &GpuDeviceLostInfo {
        match self {
            Self::Backend { loss, .. } | Self::Context { loss, .. } => loss,
        }
    }
}
impl fmt::Display for WgpuDeviceRecoveryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Backend { loss, source } => write!(f, "{loss}；重建GPU宿主失败：{source}"),
            Self::Context { loss, source } => write!(f, "{loss}；重建UI资源失败：{source}"),
        }
    }
}
impl Error for WgpuDeviceRecoveryError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Backend { source, .. } => Some(source),
            Self::Context { source, .. } => Some(source),
        }
    }
}
impl WgpuBackend {
    /// 非阻塞轮询真实回调；不是等待GPU完成，也不执行恢复。
    pub fn device_loss(&self) -> Option<GpuDeviceLostInfo> {
        let _ = self.device.poll(wgpu::PollType::Poll);
        self.gpu_context.device_loss()
    }
    /// 原宿主在redraw开头调用。healthy不动任何owner；lost只重建GPU投影。
    ///
    /// retire_external必须丢弃同设备Canvas等owner；作者场景/资产/历史仍由原App持有。
    /// 先释放旧Surface后新建，避免同HWND两个DXGI swapchain；全部成功才发布pair。
    /// 成功只证明设备/UI创建，下一原Canvas入口仍须重新真实gate/装配，不代表已呈现。
    #[cfg(not(target_arch = "wasm32"))]
    pub fn recover_device_slot(
        window: &Arc<Window>,
        backend: &mut Option<Self>,
        render_context: &mut Option<UIRenderContext>,
        retire_external: impl FnOnce(),
    ) -> Result<Option<GpuDeviceLostInfo>, WgpuDeviceRecoveryError> {
        let mut recovery = WgpuDeviceRecoveryState::default();
        pollster::block_on(Self::recover_device_slot_async(
            window,
            backend,
            render_context,
            &mut recovery,
            retire_external,
        ))
    }

    /// 浏览器沿同一退休/重建事务异步恢复；原生同步入口只负责等待该正文。
    ///
    /// recovery 必须始终绑定同一组槽，pending 时宿主不得自行替换槽或丢弃状态。
    /// 首次失效仅退休一次外部 Owner；等待中取消或失败均保留首故障，重试继续重建。
    /// Ok(None) 表示没有检测到失效：健康槽、或尚未初始化且没有 pending 的空槽。
    /// 空槽初始化仍用 new_async；丢失状态后不能仅凭空槽推断或伪造设备故障。
    pub async fn recover_device_slot_async(
        window: &Arc<Window>,
        backend: &mut Option<Self>,
        render_context: &mut Option<UIRenderContext>,
        recovery: &mut WgpuDeviceRecoveryState,
        retire_external: impl FnOnce(),
    ) -> Result<Option<GpuDeviceLostInfo>, WgpuDeviceRecoveryError> {
        recover_slot_transaction(
            &mut recovery.pending_loss,
            backend,
            render_context,
            Self::device_loss,
            retire_external,
            |loss| Self::rebuild_device_slot(window, loss),
        )
        .await
    }

    /// 原设备工厂与 UI 构造正文；候选完整成功前不发布到宿主槽。
    async fn rebuild_device_slot(
        window: &Arc<Window>,
        loss: GpuDeviceLostInfo,
    ) -> Result<(Self, UIRenderContext), WgpuDeviceRecoveryError> {
        let candidate =
            Self::new_async(window)
                .await
                .map_err(|source| WgpuDeviceRecoveryError::Backend {
                    loss: loss.clone(),
                    source,
                })?;
        let scope = xor_gpu::GpuErrorScope::begin(&candidate.device);
        let context_result = candidate.create_render_context();
        // 即使UI构造返回Err，也先结束全部Guard，不能提前传播错误漏掉Scope。
        let preparation_error = scope.finish().await.err().map(|error| error.into_primary());
        let context = super::initialization::finish_preparation(
            preparation_error.map(|error| WgpuDeviceRecoveryError::Backend {
                loss: loss.clone(),
                source: WgpuInitError::GpuPreparation(error),
            }),
            context_result.map_err(|source| WgpuDeviceRecoveryError::Context {
                loss: loss.clone(),
                source,
            }),
            || {
                candidate.gpu_context.ensure_available().map_err(|info| {
                    WgpuDeviceRecoveryError::Backend {
                        loss: loss.clone(),
                        source: WgpuInitError::DeviceLost(info),
                    }
                })
            },
        )?;
        Ok((candidate, context))
    }
}

/// 唯一退休/发布事务；泛型只允许无 GPU 的取消顺序回归复用这份生产正文。
async fn recover_slot_transaction<B, C, L: Clone, E, F: Future<Output = Result<(B, C), E>>>(
    pending_loss: &mut Option<L>,
    backend: &mut Option<B>,
    render_context: &mut Option<C>,
    detect_loss: impl FnOnce(&B) -> Option<L>,
    retire_external: impl FnOnce(),
    rebuild: impl FnOnce(L) -> F,
) -> Result<Option<L>, E> {
    if pending_loss.is_none() {
        let Some(loss) = backend.as_ref().and_then(detect_loss) else {
            return Ok(None);
        };
        // 第一个 await 之前持久记录，保证旧槽清空后取消仍能找到恢复原因。
        *pending_loss = Some(loss);
        retire_external();
        *render_context = None;
        drop(backend.take());
    }
    let loss = pending_loss.as_ref().expect("恢复事务已记录首故障").clone();
    let (candidate, context) = rebuild(loss.clone()).await?;
    // 发布两槽与清状态之间没有 await，取消不会暴露只发布半边的 pair。
    *backend = Some(candidate);
    *render_context = Some(context);
    *pending_loss = None;
    Ok(Some(loss))
}

#[cfg(test)]
mod tests;
