//! 一个真实隐藏窗口复用同一设备验证取消、错误、后续呈现和失效；没有无 GPU 跳过。
use std::sync::Arc;
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    platform::windows::EventLoopBuilderExtWindows,
    window::{Window, WindowId},
};

#[path = "async_tests/contracts.rs"]
mod contracts;
#[path = "async_tests/support.rs"]
mod support;

#[derive(Default)]
struct Host {
    result: Option<Result<(), Box<dyn std::any::Any + Send>>>,
}

impl ApplicationHandler for Host {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.result.is_some() {
            return;
        }
        // 回调内收集断言结果并正常退出，测试函数负责在窗口退出后报告失败。
        self.result = Some(std::panic::catch_unwind(std::panic::AssertUnwindSafe(
            || {
                let window = Arc::new(
                    event_loop
                        .create_window(
                            Window::default_attributes()
                                .with_title("Xor same-frame async GPU contract")
                                .with_visible(false)
                                .with_inner_size(LogicalSize::new(320.0, 240.0)),
                        )
                        .expect("创建真实隐藏窗口"),
                );
                contracts::run(&window);
            },
        )));
        event_loop.exit();
    }

    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}
}

#[test]
#[ignore = "真实隐藏 Win32 Surface/GPU；显式单线程运行，无设备或窗口失败不能视为通过"]
fn same_frame_async_cancel_error_and_device_loss_keep_surface_contract() {
    let mut builder = EventLoop::builder();
    builder.with_any_thread(true);
    let event_loop = builder.build().expect("创建原生事件循环");
    let mut host = Host::default();
    event_loop.run_app(&mut host).expect("事件循环退出");
    if let Err(error) = host.result.expect("真实 resumed 必须执行验收") {
        std::panic::resume_unwind(error);
    }
}
