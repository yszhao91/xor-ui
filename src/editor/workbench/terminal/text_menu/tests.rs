//! 真实 Runtime 的终端正文/标签命中、剪贴板和会话隔离合同。
use super::*;
use crate::core::ClipboardEvent;
use crate::{ClipboardCommand, KeyCode, KeyboardEvent, KeyboardEventType, UiRuntime};

fn wb(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn key(code: KeyCode, shift: bool) -> UiEvent {
    let mut key = KeyboardEvent::new(code, KeyboardEventType::Down);
    key.ctrl = true;
    key.shift = shift;
    UiEvent::Keyboard(key)
}
fn runtime() -> (UiRuntime, crate::TerminalHandle, Point) {
    let profile = EditorWorkbenchProfile {
        compact_shell: true,
        terminal_enabled: true,
        ..Default::default()
    };
    let mut runtime = UiRuntime::new(EditorWorkbench::new_with_profile(1400.0, 900.0, profile));
    runtime.dispatch_event(&key(KeyCode::Backquote, false));
    let workbench = wb(&mut runtime);
    workbench.layout();
    let rect = workbench.terminal_rect().unwrap();
    let point = Point::new(rect.x + 10.0, rect.y + 10.0);
    let handle = workbench.terminal_handle();
    handle.set_status(true, "PowerShell");
    handle.take_requests();
    // 启用真实产品的动态菜单路径，正文菜单也必须优先于宿主面板菜单。
    workbench.set_host_managed_context_menu(true);
    (runtime, handle, point)
}
fn open(runtime: &mut UiRuntime, point: Point) {
    for phase in [crate::PointerPhase::Down, crate::PointerPhase::Up] {
        runtime.dispatch_event(&UiEvent::pointer(point, crate::PointerButton::Right, phase));
    }
    assert!(wb(runtime).context_menu.is_open());
}
fn choose(runtime: &mut UiRuntime, command: &str) -> crate::RuntimeOutcome {
    let rect = wb(runtime)
        .context_menu
        .command_rect(command)
        .expect(command);
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        rect.x + 8.0,
        rect.y + 8.0,
    )))
}

#[test]
fn menu_copy_is_disabled_without_selection_and_never_interrupts_shell() {
    let (mut runtime, handle, point) = runtime();
    handle.push_output("中文 terminal".as_bytes());
    open(&mut runtime, point);
    let copy = &wb(&mut runtime).context_menu.items[0];
    assert_eq!(copy.key, "terminal/copy");
    assert!(copy.disabled);
    assert_eq!(copy.icon, Some(SemanticIcon::Copy));
    assert!(wb(&mut runtime).take_context_menu_request().is_none());
    let paste = wb(&mut runtime)
        .context_menu
        .command_rect("terminal/paste")
        .unwrap();
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        paste.x + 8.0,
        paste.y - 12.0,
    )));
    assert!(wb(&mut runtime).context_menu.is_open());
    assert!(handle.take_requests().is_empty());
    assert!(wb(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn select_all_and_copy_keep_original_terminal_focus_and_paste_uses_pty_mode() {
    let (mut runtime, handle, point) = runtime();
    handle.push_output("hello 中文\r\nnext".as_bytes());
    open(&mut runtime, point);
    choose(&mut runtime, "terminal/select_all");
    assert!(!wb(&mut runtime).context_menu.is_open());
    assert_eq!(
        runtime.focused(),
        Some(wb(&mut runtime).read_state(|s| s.terminal.id()))
    );
    open(&mut runtime, point);
    let copied = choose(&mut runtime, "terminal/copy");
    assert_eq!(
        copied.clipboard_commands,
        vec![ClipboardCommand::Write("hello 中文\nnext".into())]
    );
    assert!(handle.take_requests().is_empty());
    handle.push_output(b"\x1b[?2004h");
    open(&mut runtime, point);
    assert_eq!(
        choose(&mut runtime, "terminal/paste").clipboard_commands,
        vec![ClipboardCommand::Read]
    );
    runtime.dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Paste(
        "中文\nnext".into(),
    )));
    assert_eq!(
        handle.take_requests(),
        vec![crate::TerminalRequest::Input(
            "\x1b[200~中文\rnext\x1b[201~".as_bytes().to_vec()
        )]
    );
}

#[test]
fn stale_menu_cannot_copy_or_paste_into_another_session() {
    let (mut runtime, first, point) = runtime();
    open(&mut runtime, point);
    wb(&mut runtime).with_state(|s| s.terminal.create());
    let second = wb(&mut runtime).terminal_handle();
    second.set_status(true, "second");
    second.take_requests();
    assert!(
        choose(&mut runtime, "terminal/paste")
            .clipboard_commands
            .is_empty()
    );
    assert!(first.take_requests().is_empty());
    assert!(
        second
            .take_requests()
            .iter()
            .all(|request| !matches!(request, crate::TerminalRequest::Input(_)))
    );
}

#[test]
fn terminal_header_preserves_dock_menu_and_ctrl_a_still_goes_to_powershell() {
    let (mut runtime, handle, point) = runtime();
    runtime.dispatch_event(&key(KeyCode::A, false));
    assert_eq!(
        handle.take_requests(),
        vec![crate::TerminalRequest::Input(vec![1])]
    );
    let (_, panel) = wb(&mut runtime)
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(id, _)| id == "terminal")
        .unwrap();
    for phase in [crate::PointerPhase::Down, crate::PointerPhase::Up] {
        runtime.dispatch_event(&UiEvent::pointer(
            Point::new(point.x, panel.y + 5.0),
            crate::PointerButton::Right,
            phase,
        ));
    }
    let request = wb(&mut runtime).take_context_menu_request().unwrap();
    assert_eq!(request.0, EditorContextArea::Panel);
}
