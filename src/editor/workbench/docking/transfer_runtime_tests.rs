//! 原UI实例转移与原作者的双Runtime合同；不创建另一份文件/会话/PTY作者。
use super::*;
use crate::{ClipboardCommand, EditCommand, UiRuntime};
mod fixture;
use fixture::*;
mod chat;
mod lifecycle;
mod owner_runtime;
mod terminal;
mod text;

fn request(runtime: &mut UiRuntime, key: &str) -> crate::DockDetachRequest {
    assert!(
        wb(runtime)
            .dock_layout
            .detach_tab_by_key(key, Point::new(1600., 100.))
    );
    wb(runtime).take_detach_requests().pop().unwrap()
}
fn pending(runtime: &mut UiRuntime, request: &crate::DockDetachRequest) -> UiRuntime {
    UiRuntime::new(
        wb(runtime)
            .detached_from_container(request.tab.clone(), request.container.clone(), 640., 480.)
            .unwrap(),
    )
}
fn disturb_pending(runtime: &mut UiRuntime) {
    wb(runtime).set_size(720., 520.);
    wb(runtime).update_transform(&Transform2D::identity());
    runtime.dispatch_event(&UiEvent::Window(crate::WindowEvent::Resized {
        width: 720,
        height: 520,
    }));
    runtime.dispatch_event(&UiEvent::Window(crate::WindowEvent::Focused));
    runtime.dispatch_event(&UiEvent::Window(crate::WindowEvent::Unfocused));
    runtime.synchronize();
    render(runtime);
    assert_eq!(runtime.focused(), None);
    assert_eq!(runtime.pointer_capture(), None);
}

mod redraw;

mod keyboard_actions;
