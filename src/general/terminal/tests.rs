//! 终端真实 UiRuntime 输入、VT 分块解析和有界队列合同。
use super::*;
use crate::core::{
    ClipboardCommand, ClipboardEvent, KeyCode, KeyboardEvent, KeyboardEventType, Point, UiRuntime,
};
fn runtime() -> (UiRuntime, TerminalHandle) {
    let mut view = TerminalView::default();
    view.set_bounds(Rect::new(0.0, 0.0, 400.0, 240.0));
    view.update_transform(&crate::Transform2D::identity());
    let handle = view.handle();
    handle.take_requests();
    let mut runtime = UiRuntime::new(view);
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(12.0, 12.0)));
    runtime.dispatch_event(&UiEvent::pointer_up(Point::new(12.0, 12.0)));
    (runtime, handle)
}
fn key(key: KeyCode, ctrl: bool) -> UiEvent {
    let mut event = KeyboardEvent::new(key, KeyboardEventType::Down);
    event.ctrl = ctrl;
    UiEvent::Keyboard(event)
}
#[test]
fn vt_stream_preserves_utf8_boundaries_color_and_carriage_return() {
    let handle = TerminalHandle::default();
    let bytes = "\x1b[31m中文\x1b[0m".as_bytes();
    handle.push_output(&bytes[..7]);
    handle.push_output(&bytes[7..]);
    assert!(handle.contents().contains("中文"));
    assert_eq!(
        handle.lock().parser.screen().cell(0, 0).unwrap().fgcolor(),
        vt100::Color::Idx(1)
    );
    handle.push_output(b"\rOK");
    assert!(handle.contents().starts_with("OK"));
}
#[test]
fn input_uses_pty_bytes_and_tab_stays_inside_terminal() {
    let (mut runtime, handle) = runtime();
    let focus = runtime.focused();
    for event in [
        key(KeyCode::Up, false),
        key(KeyCode::Tab, false),
        key(KeyCode::Space, false),
        key(KeyCode::C, true),
    ] {
        assert!(runtime.dispatch_event(&event).consumed);
    }
    assert_eq!(runtime.focused(), focus);
    assert_eq!(
        handle.take_requests(),
        vec![
            TerminalRequest::Input(b"\x1b[A".to_vec()),
            TerminalRequest::Input(vec![9]),
            TerminalRequest::Input(vec![32]),
            TerminalRequest::Input(vec![3])
        ]
    );
}
#[test]
fn selected_output_copies_instead_of_interrupting_process_and_paste_obeys_terminal_mode() {
    let (mut runtime, handle) = runtime();
    handle.push_output(b"hello");
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(9.0, 6.0)));
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(43.0, 6.0)));
    runtime.dispatch_event(&UiEvent::pointer_up(Point::new(43.0, 6.0)));
    let outcome = runtime.dispatch_event(&key(KeyCode::C, true));
    assert_eq!(
        outcome.clipboard_commands,
        vec![ClipboardCommand::Write("hello".into())]
    );
    assert!(handle.take_requests().is_empty());
    handle.push_output(b"\x1b[?2004h");
    runtime.dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Paste(
        "中文\n下一行".into(),
    )));
    assert_eq!(
        handle.take_requests(),
        vec![TerminalRequest::Input(
            "\x1b[200~中文\r下一行\x1b[201~".as_bytes().to_vec()
        )]
    );
}
#[test]
fn queue_rejects_whole_oversized_input_and_resize_requests_coalesce() {
    let mut view = TerminalView::default();
    let handle = view.handle();
    assert!(handle.send_input(vec![0; MAX_INPUT_BYTES + 1]).is_err());
    assert!(handle.take_requests().is_empty());
    for width in [300.0, 500.0, 700.0] {
        view.set_bounds(Rect::new(0.0, 0.0, width, 250.0));
    }
    let requests = handle.take_requests();
    assert_eq!(requests.len(), 1);
    assert!(matches!(
        requests[0],
        TerminalRequest::Resize { rows: 11, cols: 81 }
    ));
}
#[test]
fn cursor_queries_reply_across_chunks_and_never_execute_osc_clipboard_requests() {
    let handle = TerminalHandle::default();
    handle.push_output(b"abc\x1b[");
    handle.push_output(b"6n");
    assert_eq!(
        handle.take_requests(),
        vec![TerminalRequest::Input(b"\x1b[1;4R".to_vec())]
    );
    handle.push_output(b"\x1b]52;c;c2VjcmV0\x07");
    assert!(handle.take_requests().is_empty());
}

#[test]
fn all_selection_includes_scrollback_once_preserves_wrap_and_scroll_position() {
    let mut view = TerminalView::default();
    let handle = view.handle();
    handle.resize(3, 8);
    handle.push_output("top\r\nabcdefghij\r\n中文\r\nbottom".as_bytes());
    handle.lock().parser.screen_mut().set_scrollback(1);
    view.selection = Some(TerminalSelection::All);
    assert_eq!(
        view.selected_text().as_deref(),
        Some("top\nabcdefghij\n中文\nbottom")
    );
    assert_eq!(handle.lock().parser.screen().scrollback(), 1);
    assert!(handle.lock().parser.screen().contents().contains("中文"));
}

#[test]
fn clipboard_copy_without_selection_never_sends_interrupt_or_command() {
    let (mut runtime, handle) = runtime();
    assert!(
        runtime
            .dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Copy))
            .consumed
    );
    assert!(handle.take_requests().is_empty());
}

#[path = "tests/scroll_selection.rs"]
mod scroll_selection;

#[path = "tests/output_source.rs"]
mod output_source;
#[path = "tests/output_witness.rs"]
mod output_witness;
