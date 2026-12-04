//! 浏览器真实跨事件轮次验收；独占原backend/context，不新建渲染循环或GPU来源。
use super::{
    App, UserEvent,
    observation::{self, report},
};
use wasm_bindgen::JsValue;
use xor_ui::{FrameStatus, UIRenderContext, WgpuBackend};

#[wasm_bindgen::prelude::wasm_bindgen(inline_js = "
export function xorAsyncFrameRequested() {
    return new URLSearchParams(globalThis.location.search).get('async-frame') === '1';
}
export async function xorNextBrowserTask() {
    await new Promise(resolve => setTimeout(resolve, 0));
}
")]
extern "C" {
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = xorAsyncFrameRequested)]
    fn requested() -> bool;
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = xorNextBrowserTask)]
    async fn next_browser_task();
}

pub(super) struct State {
    requested: bool,
    pub pending: bool,
    completed: bool,
    followup_reported: bool,
}
impl State {
    pub fn new() -> Self {
        Self {
            requested: requested(),
            pending: false,
            completed: false,
            followup_reported: false,
        }
    }
    pub fn should_start(&self) -> bool {
        self.requested && !self.pending && !self.completed
    }
}

pub struct Completed {
    backend: WgpuBackend,
    context: UIRenderContext,
    result: Result<FrameStatus, String>,
}

impl App {
    pub(super) fn begin_async_frame(&mut self) {
        let Some(mut backend) = self.backend.take() else {
            return;
        };
        let mut context = self.context.take().expect("后端与UI上下文成对持有");
        self.async_frame.pending = true;
        let proxy = self.proxy.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let result = backend
                .render_with_external_async(&mut context, async |_target| {
                    next_browser_task().await;
                    // 标记由真正跨setTimeout的Rust回调产生，不能用Promise.resolve替代。
                    report("XOR_UI_ASYNC_TASK_RESUMED:setTimeout");
                    Ok(())
                })
                .await
                .map_err(|error| error.to_string());
            // 窗口已关闭时send_event返回持有事件的Err，pair随其Drop自然释放。
            let _ = proxy.send_event(UserEvent::AsyncReady(Box::new(Completed {
                backend,
                context,
                result,
            })));
        });
    }

    pub(super) fn complete_async_frame(&mut self, completed: Completed) {
        let Completed {
            mut backend,
            context,
            result,
        } = completed;
        self.async_frame.pending = false;
        self.async_frame.completed = true;
        match result {
            Ok(FrameStatus::Presented) => {
                report("XOR_UI_ASYNC_PRESENTED:setTimeout");
                if !self.presented {
                    self.presented = true;
                    observation::presented(self.runtime.root_mut(), &context);
                }
            }
            Ok(status) => report(&format!("异步绘制失败：首帧未呈现 {status:?}")),
            Err(error) => report(&format!("异步绘制失败：{error}")),
        }
        if let Some(window) = &self.window {
            // pending期间事件不重入GPU；归还后按当前窗口事实合并最新resize/DPI。
            let size = window.inner_size();
            backend.set_scale_factor(window.scale_factor());
            backend.resize(size.width, size.height);
            window.request_redraw();
        }
        self.backend = Some(backend);
        self.context = Some(context);
    }

    pub(super) fn report_followup_frame(&mut self) {
        if self.async_frame.completed && !self.async_frame.followup_reported {
            self.async_frame.followup_reported = true;
            report("XOR_UI_ASYNC_FOLLOWUP_PRESENTED");
        }
    }
}
