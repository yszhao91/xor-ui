//! 独立真实Win32验收：原winit重入队列保留完整滚轮，不创建GPU或第二消息泵。
#![cfg(windows)]

#[path = "native_wheel_order/host.rs"]
mod host;
#[path = "native_wheel_order/native.rs"]
mod native;

use std::{sync::mpsc, time::Duration};
use winit::{event_loop::EventLoop, platform::windows::EventLoopBuilderExtWindows};

#[test]
#[ignore = "真实隐藏Win32窗口；主线串行运行，不需要GPU"]
fn native_wheel_keeps_reentrant_order_payload_and_restored_window() {
    let mut builder = EventLoop::<host::Step>::with_user_event();
    builder.with_any_thread(true);
    let event_loop = builder.build().expect("创建唯一原生事件循环");
    let proxy = event_loop.create_proxy();
    let watchdog_proxy = proxy.clone();
    let (stop, receiver) = mpsc::channel();
    let watchdog = std::thread::spawn(move || {
        if matches!(
            receiver.recv_timeout(Duration::from_secs(10)),
            Err(mpsc::RecvTimeoutError::Timeout)
        ) {
            let _ = watchdog_proxy.send_event(host::Step::Timeout);
        }
    });
    let mut app = host::Host::new(proxy);
    let result = event_loop.run_app(&mut app);
    let _ = stop.send(());
    watchdog.join().expect("回收验收超时线程");
    // 回调内部只记录错误并退出；断言放在run_app之后，避免事件回调panic留下窗口。
    result.expect("原生事件循环正常退出");
    assert!(app.failure.is_none(), "{:?}", app.failure);
    assert_eq!(app.completed, 3, "两个原窗口与一个销毁后恢复窗口必须都实测");
    assert_eq!(app.destroyed, 3, "三个HWND必须全部收到真实Destroyed");
}
