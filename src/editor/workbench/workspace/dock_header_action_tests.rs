//! 原工作台捕获后的Up即时消费原终端命令，合成Click不重复。
use super::*;
use crate::core::UiRuntime;

fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn ready() -> UiRuntime {
    let profile = EditorWorkbenchProfile {
        compact_shell: true,
        terminal_enabled: true,
        layout: EditorWorkbenchLayoutProfile {
            sidebar_function_tabs: true,
            start_bottom_panel_open: false,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut workbench = EditorWorkbench::new_with_profile(1440., 900., profile);
    workbench.update_transform(&Transform2D::identity());
    workbench.show_panel_raw("terminal");
    workbench.layout();
    UiRuntime::new(workbench)
}
fn point(runtime: &mut UiRuntime, from_right: f32) -> Point {
    let workbench = root(runtime);
    let group = workbench.dock_layout.panel_for_tab("terminal").unwrap();
    let rect = workbench.dock_layout.panel_rect(&group).unwrap();
    Point::new(rect.right() - from_right, rect.y + 16.)
}

#[test]
fn terminal_header_capture_executes_on_up_without_waiting_for_click_or_next_event() {
    let mut runtime = ready();
    let new = point(&mut runtime, 110.);
    let first = root(&mut runtime).terminal_handle();
    first.push_output(b"original-buffer");
    runtime.dispatch_event(&UiEvent::pointer_move(new));
    runtime.dispatch_event(&UiEvent::pointer_down(new));
    assert_eq!(root(&mut runtime).terminal_handles().len(), 1);
    assert!(runtime.pointer_capture().is_some());
    runtime.dispatch_event(&UiEvent::pointer_up(new));
    assert_eq!(root(&mut runtime).terminal_handles().len(), 2);
    assert_eq!(runtime.pointer_capture(), None);
    runtime.dispatch_event(&UiEvent::pointer_click(new));
    assert_eq!(root(&mut runtime).terminal_handles().len(), 2);
    assert!(first.contents().contains("original-buffer"));
    assert!(
        !first
            .take_requests()
            .contains(&crate::TerminalRequest::Stop)
    );

    let close = point(&mut runtime, 80.);
    let second = root(&mut runtime).terminal_handle();
    second.take_requests();
    runtime.dispatch_event(&UiEvent::pointer_down(close));
    assert!(second.take_requests().is_empty());
    assert_eq!(root(&mut runtime).terminal_handles().len(), 2);
    runtime.dispatch_event(&UiEvent::pointer_up(close));
    assert_eq!(root(&mut runtime).terminal_handles().len(), 1);
    assert_eq!(second.take_requests(), [crate::TerminalRequest::Stop]);
    runtime.dispatch_event(&UiEvent::pointer_click(close));
    assert!(second.take_requests().is_empty());
    assert_eq!(root(&mut runtime).terminal_handles().len(), 1);
}

#[test]
fn terminal_header_escape_and_drag_out_cancel_before_original_terminal_command() {
    for escape in [false, true] {
        let mut runtime = ready();
        let new = point(&mut runtime, 110.);
        runtime.dispatch_event(&UiEvent::pointer_down(new));
        if escape {
            runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
        } else {
            runtime.dispatch_event(&UiEvent::pointer_move(Point::new(new.x, new.y + 60.)));
        }
        runtime.dispatch_event(&UiEvent::pointer_up(new));
        runtime.dispatch_event(&UiEvent::pointer_click(new));
        assert_eq!(
            root(&mut runtime).terminal_handles().len(),
            1,
            "escape={escape}"
        );
        assert!(
            root(&mut runtime)
                .dock_layout
                .take_detach_requests()
                .is_empty()
        );
        assert_eq!(runtime.pointer_capture(), None);
    }
}

#[test]
fn terminal_header_close_rejects_session_switch_between_down_and_up() {
    let mut runtime = ready();
    root(&mut runtime).with_state(|s| s.terminal.create());
    let handles = root(&mut runtime).terminal_handles();
    for (_, handle) in &handles {
        handle.take_requests();
    }
    let close = point(&mut runtime, 80.);
    runtime.dispatch_event(&UiEvent::pointer_down(close));
    // 原会话集合内切换活动项，不改变Dock几何，必须靠来源身份拒绝旧按压。
    root(&mut runtime).with_state(|s| s.terminal.cycle(false));
    runtime.dispatch_event(&UiEvent::pointer_up(close));
    runtime.dispatch_event(&UiEvent::pointer_click(close));
    assert_eq!(root(&mut runtime).terminal_handles().len(), 2);
    for (_, handle) in handles {
        assert!(
            !handle
                .take_requests()
                .contains(&crate::TerminalRequest::Stop),
            "旧标题意图不能关闭切换后的会话"
        );
    }
    assert_eq!(runtime.pointer_capture(), None);
}

#[test]
fn terminal_header_close_rejects_closed_and_replaced_source_session() {
    let mut runtime = ready();
    root(&mut runtime).with_state(|s| s.terminal.create());
    let removed = root(&mut runtime).terminal_handle();
    removed.take_requests();
    let close = point(&mut runtime, 80.);
    runtime.dispatch_event(&UiEvent::pointer_down(close));
    root(&mut runtime).with_state(|s| {
        s.terminal.close();
        s.terminal.create();
    });
    assert_eq!(removed.take_requests(), [crate::TerminalRequest::Stop]);
    let remaining = root(&mut runtime).terminal_handles();
    for (_, handle) in &remaining {
        handle.take_requests();
    }
    runtime.dispatch_event(&UiEvent::pointer_up(close));
    runtime.dispatch_event(&UiEvent::pointer_click(close));
    assert_eq!(root(&mut runtime).terminal_handles().len(), 2);
    for (_, handle) in remaining {
        assert!(
            !handle
                .take_requests()
                .contains(&crate::TerminalRequest::Stop),
            "原会话被替换后，新会话不能接收旧关闭意图"
        );
    }
    assert_eq!(runtime.pointer_capture(), None);
}

#[test]
fn queued_terminal_header_close_revalidates_source_in_original_executor() {
    let mut runtime = ready();
    let close = point(&mut runtime, 80.);
    let workbench = root(&mut runtime);
    workbench.with_state(|s| s.terminal.create());
    let handles = workbench.terminal_handles();
    for (_, handle) in &handles {
        handle.take_requests();
    }
    let mut ctx = crate::EventCtx::default();
    workbench
        .dock_layout
        .handle_event(&mut ctx, &UiEvent::pointer_down(close));
    workbench
        .dock_layout
        .handle_event(&mut ctx, &UiEvent::pointer_up(close));
    // Core已释放并入原队列后，消费前仍可能切换；原执行器必须再次校验同一来源。
    workbench.with_state(|s| s.terminal.cycle(false));
    workbench.consume_dock_header_commands(&mut ctx);
    assert_eq!(workbench.terminal_handles().len(), 2);
    for (_, handle) in handles {
        assert!(
            !handle
                .take_requests()
                .contains(&crate::TerminalRequest::Stop)
        );
    }
    assert!(workbench.dock_layout.take_header_commands().is_empty());
}
