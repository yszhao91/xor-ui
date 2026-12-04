//! 原Runtime选区先成立，再沿实际PTY发布API推进原VT；不写私有selection。
use super::*;

fn copy_now(runtime: &mut UiRuntime) -> Vec<ClipboardCommand> {
    runtime
        .dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Copy))
        .clipboard_commands
}

fn select_first(runtime: &mut UiRuntime) -> Vec<ClipboardCommand> {
    let from = Point::new(9.0, 6.0);
    let to = Point::new(8.0 + 6.5 * TERMINAL_CELL_WIDTH, 6.0);
    for event in [
        UiEvent::pointer_down(from),
        UiEvent::pointer_move(to),
        UiEvent::pointer_up(to),
    ] {
        assert!(runtime.dispatch_event(&event).consumed);
    }
    assert_eq!(runtime.pointer_capture(), None);
    copy_now(runtime)
}

fn filled() -> (UiRuntime, TerminalHandle, String) {
    let (runtime, handle) = runtime();
    assert_eq!(handle.size(), (11, 45));
    let output = (0..14)
        .map(|row| format!("row-{row:03}"))
        .collect::<Vec<_>>()
        .join("\r\n");
    handle.push_output(output.as_bytes());
    assert_eq!(handle.contents().lines().next(), Some("row-003"));
    assert!(handle.take_requests().is_empty());
    (runtime, handle, output.replace("\r\n", "\n"))
}

#[test]
fn terminal_cells_output_scroll_does_not_retarget_another_log_row() {
    let (mut runtime, handle, _) = filled();
    let focus = runtime.focused();
    assert!(focus.is_some());
    let selected = select_first(&mut runtime);
    assert_eq!(selected, vec![ClipboardCommand::Write("row-003".into())]);
    let before = handle.contents();

    // 同一原handle发布一条真实VT输出；没有Wheel/Resize/键盘来代替输出滚屏。
    handle.push_output(b"\r\nrow-999");
    let after = handle.contents();
    assert_ne!(after, before);
    assert_eq!(after.lines().next(), Some("row-004"));
    runtime.synchronize();
    let actual = copy_now(&mut runtime);
    eprintln!("TERMINAL_OUTPUT_SCROLL before={selected:?} after={actual:?}");
    assert!(
        actual.is_empty() || actual == selected,
        "旧Cells只能保留原缓冲行或撤销，不能复制新viewport另一条日志"
    );

    assert_eq!(
        select_first(&mut runtime),
        vec![ClipboardCommand::Write("row-004".into())],
        "fresh手势必须可选当前真实可见行"
    );
    assert_eq!(runtime.focused(), focus);
    assert!(
        handle.take_requests().is_empty(),
        "Copy不得向PTY发送ETX或命令"
    );
}

#[test]
fn terminal_cells_no_text_delta_output_preserves_original_copy() {
    let (mut runtime, handle) = runtime();
    handle.push_output(b"row-003");
    let focus = runtime.focused();
    let selected = select_first(&mut runtime);
    assert_eq!(selected, vec![ClipboardCommand::Write("row-003".into())]);
    let before = handle.contents();
    for bytes in [b"".as_slice(), b"\x1b[0m".as_slice()] {
        handle.push_output(bytes);
        assert_eq!(handle.contents(), before);
        runtime.synchronize();
        assert_eq!(copy_now(&mut runtime), selected);
    }
    handle.set_status(true, "原会话连接状态");
    runtime.synchronize();
    assert_eq!(copy_now(&mut runtime), selected);
    assert_eq!(runtime.focused(), focus);
    assert!(handle.take_requests().is_empty());
}

#[test]
fn terminal_all_output_keeps_original_buffer_and_includes_new_rows() {
    let (mut runtime, handle, expected) = filled();
    let focus = runtime.focused();
    runtime.dispatch_event(&UiEvent::Edit(crate::EditCommand::SelectAll));
    assert_eq!(
        copy_now(&mut runtime),
        vec![ClipboardCommand::Write(expected.clone())]
    );
    handle.push_output(b"\r\nrow-999");
    assert_eq!(handle.contents().lines().next(), Some("row-004"));
    runtime.synchronize();
    assert_eq!(
        copy_now(&mut runtime),
        vec![ClipboardCommand::Write(format!("{expected}\nrow-999"))]
    );
    assert_eq!(runtime.focused(), focus);
    assert_eq!(runtime.pointer_capture(), None);
    assert!(handle.take_requests().is_empty());
}
