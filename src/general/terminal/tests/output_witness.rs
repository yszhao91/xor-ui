//! 仅原Runtime、VT发布及绘制入口；选区必须由真实指针建立。
use super::*;

fn copy_now(runtime: &mut UiRuntime) -> Vec<ClipboardCommand> {
    runtime
        .dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Copy))
        .clipboard_commands
}

fn drag(runtime: &mut UiRuntime, last_col: f32, finish: bool) {
    let end = Point::new(8.0 + last_col * TERMINAL_CELL_WIDTH, 6.0);
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(Point::new(9.0, 6.0)))
            .consumed
    );
    assert!(runtime.dispatch_event(&UiEvent::pointer_move(end)).consumed);
    if finish {
        assert!(runtime.dispatch_event(&UiEvent::pointer_up(end)).consumed);
    }
}

fn fixture() -> (UiRuntime, TerminalHandle) {
    let (mut runtime, handle) = runtime();
    handle.push_output(b"row-003\r\nrow-004");
    drag(&mut runtime, 6.5, true);
    assert_eq!(
        copy_now(&mut runtime),
        vec![ClipboardCommand::Write("row-003".into())]
    );
    (runtime, handle)
}

fn highlights(runtime: &mut UiRuntime) -> usize {
    let theme = crate::Theme::light();
    let selected = theme.colors.primary_bg;
    assert_ne!(selected, theme.colors.bg_container);
    assert_ne!(selected, theme.colors.text_primary);
    let mut render = UIRenderContext::new_headless(400, 240, theme);
    runtime.render(&mut render);
    render
        .shape_renderer
        .debug_fill_rects()
        .iter()
        .filter(|r| r.color == selected)
        .count()
}

#[test]
fn terminal_witness_unrelated_row_and_sgr_do_not_revoke_cells() {
    let (mut runtime, handle) = fixture();
    let focus = runtime.focused();
    let selected = copy_now(&mut runtime);
    let before = handle.contents();
    handle.push_output(b"\x1b[2;1Hnew-004\x1b[31m");
    assert_ne!(handle.contents(), before);
    assert_eq!(handle.contents().lines().next(), Some("row-003"));
    runtime.synchronize();
    assert_eq!(copy_now(&mut runtime), selected);
    assert_eq!(highlights(&mut runtime), 7);
    let same_text = handle.contents();
    handle.push_output(b"\x1b[1;1H\x1b[32mrow-003\x1b[0m");
    assert_eq!(handle.contents(), same_text);
    assert_eq!(
        copy_now(&mut runtime),
        selected,
        "同正文仅attrs不同不能按Cell Eq撤回"
    );
    assert_eq!(highlights(&mut runtime), 7);
    assert_eq!(runtime.focused(), focus);
    assert!(handle.take_requests().is_empty());
}

#[test]
fn terminal_witness_in_place_text_change_revokes_and_fresh_gesture_works() {
    let (mut runtime, handle) = fixture();
    handle.push_output(b"\x1b[1;1Hnew-007");
    assert_eq!(handle.contents().lines().next(), Some("new-007"));
    // 不先synchronize，Copy的真实dispatch本身须沿原协调/同锁校验。
    assert!(copy_now(&mut runtime).is_empty());
    assert_eq!(highlights(&mut runtime), 0);
    drag(&mut runtime, 6.5, true);
    assert_eq!(
        copy_now(&mut runtime),
        vec![ClipboardCommand::Write("new-007".into())]
    );
    assert!(handle.take_requests().is_empty());
}

#[test]
fn terminal_witness_output_during_drag_releases_capture_and_blocks_old_tail() {
    let (mut runtime, handle) = fixture();
    drag(&mut runtime, 6.5, false);
    let focus = runtime.focused();
    assert!(focus.is_some());
    assert_eq!(runtime.pointer_capture(), focus);
    handle.push_output(b"\x1b[1;1Hnew-007");
    assert!(handle.contents().starts_with("new-007"));
    runtime.synchronize();
    assert_eq!(runtime.pointer_capture(), None);
    let end = Point::new(8.0 + 6.5 * TERMINAL_CELL_WIDTH, 6.0);
    runtime.dispatch_event(&UiEvent::pointer_up(end));
    runtime.dispatch_event(&UiEvent::pointer_click(end));
    assert!(copy_now(&mut runtime).is_empty());
    drag(&mut runtime, 6.5, true);
    assert_eq!(
        copy_now(&mut runtime),
        vec![ClipboardCommand::Write("new-007".into())]
    );
    assert_eq!(runtime.focused(), focus);
    assert!(handle.take_requests().is_empty());
}

#[test]
fn terminal_witness_wide_combining_text_and_partial_utf8_keep_exact_source() {
    let (mut runtime, handle) = runtime();
    handle.push_output("中e\u{301}文".as_bytes());
    drag(&mut runtime, 4.5, true);
    let expected = vec![ClipboardCommand::Write("中e\u{301}文".into())];
    assert_eq!(copy_now(&mut runtime), expected);
    handle.push_output(b"\x1b[1;1H");
    let replacement = "新".as_bytes();
    handle.push_output(&replacement[..2]);
    assert_eq!(handle.contents(), "中e\u{301}文");
    runtime.synchronize();
    assert_eq!(copy_now(&mut runtime), expected);
    handle.push_output(&replacement[2..]);
    assert_eq!(handle.contents(), "新e\u{301}文");
    assert!(copy_now(&mut runtime).is_empty());
    drag(&mut runtime, 4.5, true);
    assert_eq!(
        copy_now(&mut runtime),
        vec![ClipboardCommand::Write("新e\u{301}文".into())]
    );
    assert!(handle.take_requests().is_empty());
}

#[test]
fn terminal_witness_direct_render_rejects_stale_cells_and_cannot_revive_them() {
    let (mut runtime, handle) = fixture();
    assert_eq!(highlights(&mut runtime), 7);
    handle.push_output(b"\x1b[1;1Hnew-007");
    handle.push_output(b"\x1b[0m");
    assert!(handle.contents().starts_with("new-007"));
    // UiRuntime::render不自动synchronize；必须由绘制Owner同锁拒旧高亮。
    assert_eq!(highlights(&mut runtime), 0);
    handle.push_output(b"\x1b[1;1Hrow-003");
    assert!(handle.contents().starts_with("row-003"));
    assert!(
        copy_now(&mut runtime).is_empty(),
        "已观察失效后旧内容返回不能复活"
    );
    drag(&mut runtime, 6.5, true);
    assert_eq!(
        copy_now(&mut runtime),
        vec![ClipboardCommand::Write("row-003".into())]
    );
    assert!(handle.take_requests().is_empty());
}

#[test]
fn terminal_witness_observation_before_aba_is_explicitly_content_only() {
    let (mut runtime, handle) = fixture();
    let selected = copy_now(&mut runtime);
    handle.push_output(b"\x1b[1;1Hnew-007");
    handle.push_output(b"\x1b[1;1Hrow-003");
    assert!(handle.contents().starts_with("row-003"));
    // 两块间没有UI观察；同样文字并不证明旧RowID，限定合同明确允许内容相等。
    assert_eq!(copy_now(&mut runtime), selected);
    assert_eq!(highlights(&mut runtime), 7);
    assert!(handle.take_requests().is_empty());
}

#[test]
fn terminal_witness_alternate_screen_change_rejects_equal_text() {
    let (mut runtime, handle) = fixture();
    handle.push_output(b"\x1b[?1049hrow-003");
    assert_eq!(handle.contents(), "row-003");
    assert!(copy_now(&mut runtime).is_empty());
    drag(&mut runtime, 6.5, true);
    assert_eq!(
        copy_now(&mut runtime),
        vec![ClipboardCommand::Write("row-003".into())]
    );
    handle.push_output(b"\x1b[?1049l");
    assert_eq!(handle.contents(), "row-003\nrow-004");
    assert!(copy_now(&mut runtime).is_empty());
    assert!(handle.take_requests().is_empty());
}
