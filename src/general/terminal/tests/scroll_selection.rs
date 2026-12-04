//! 原UiRuntime与原VT屏幕合同；键盘滚屏不得把旧Cells坐标投向别的行。
use super::*;

fn scroll(runtime: &mut UiRuntime, key: KeyCode) {
    let mut event = KeyboardEvent::new(key, KeyboardEventType::Down);
    event.shift = true;
    assert!(runtime.dispatch_event(&UiEvent::Keyboard(event)).consumed);
}

fn copy(runtime: &mut UiRuntime) -> Vec<ClipboardCommand> {
    runtime
        .dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Copy))
        .clipboard_commands
}

fn fixture() -> (UiRuntime, TerminalHandle) {
    let (runtime, handle) = runtime();
    let output = (0..40)
        .map(|row| format!("row-{row:03}\r\n"))
        .collect::<String>();
    handle.push_output(output.as_bytes());
    assert_eq!(handle.lock().parser.screen().scrollback(), 0);
    assert!(handle.take_requests().is_empty());
    (runtime, handle)
}

fn select_first_row(runtime: &mut UiRuntime) -> Vec<ClipboardCommand> {
    let from = Point::new(9.0, 6.0);
    let to = Point::new(8.0 + 6.5 * TERMINAL_CELL_WIDTH, 6.0);
    for event in [
        UiEvent::pointer_down(from),
        UiEvent::pointer_move(to),
        UiEvent::pointer_up(to),
    ] {
        assert!(runtime.dispatch_event(&event).consumed);
    }
    let copied = copy(runtime);
    assert!(matches!(copied.as_slice(), [ClipboardCommand::Write(text)]
        if text.starts_with("row-") && text.len() == 7));
    copied
}

#[test]
fn terminal_cells_selection_is_revoked_only_when_keyboard_scroll_changes_source() {
    let (mut runtime, handle) = fixture();
    let focus = runtime.focused();
    assert!(focus.is_some());
    let visible_before = handle.contents();
    let copied_before = select_first_row(&mut runtime);
    // 已在底部的PageDown不改变来源，不能无条件丢掉仍有效选区。
    scroll(&mut runtime, KeyCode::PageDown);
    assert_eq!(handle.lock().parser.screen().scrollback(), 0);
    assert_eq!(copy(&mut runtime), copied_before);

    scroll(&mut runtime, KeyCode::PageUp);
    let offset = handle.lock().parser.screen().scrollback();
    assert!(offset > 0, "必须实际移动原VT viewport，不能只证明发了按键");
    assert_ne!(handle.contents(), visible_before);
    let copied_after = copy(&mut runtime);
    eprintln!(
        "TERMINAL_SCROLL_SELECTION actual_offset={offset} before={copied_before:?} after={copied_after:?}"
    );
    assert!(
        copied_after.is_empty(),
        "旧Cells坐标不能复制滚屏后另一行正文"
    );

    let fresh = select_first_row(&mut runtime);
    assert_ne!(fresh, copied_before, "新手势应取得现在可见的真实不同日志行");
    scroll(&mut runtime, KeyCode::PageDown);
    assert_eq!(handle.lock().parser.screen().scrollback(), 0);
    assert!(copy(&mut runtime).is_empty());
    assert_eq!(select_first_row(&mut runtime), copied_before);
    assert_eq!(runtime.focused(), focus);
    assert!(
        handle.take_requests().is_empty(),
        "平台Copy/滚屏不能给PTY发送命令或ETX"
    );
}

#[test]
fn terminal_all_selection_keeps_buffer_identity_while_keyboard_viewport_moves() {
    let (mut runtime, handle) = fixture();
    let focus = runtime.focused();
    runtime.dispatch_event(&UiEvent::Edit(crate::EditCommand::SelectAll));
    let expected = copy(&mut runtime);
    assert!(
        matches!(expected.as_slice(), [ClipboardCommand::Write(text)]
        if text.contains("row-000") && text.contains("row-039"))
    );
    scroll(&mut runtime, KeyCode::PageUp);
    assert!(handle.lock().parser.screen().scrollback() > 0);
    assert_eq!(
        copy(&mut runtime),
        expected,
        "All归整个原缓冲，不依赖viewport坐标"
    );
    scroll(&mut runtime, KeyCode::PageDown);
    assert_eq!(handle.lock().parser.screen().scrollback(), 0);
    assert_eq!(copy(&mut runtime), expected);
    assert_eq!(runtime.focused(), focus);
    assert!(handle.take_requests().is_empty());
}
