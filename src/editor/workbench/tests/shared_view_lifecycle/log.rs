//! 原日志Down实际取得其独占身份；另一个已发布文本宿主不能取消它。
use super::{fixture::*, *};

const MESSAGE: &str = "A你e\u{301}👩‍💻BC\n下一行";
const SELECTED: &str = "你e\u{301}👩‍💻BC\n下一行";

fn fixture() -> (UiRuntime, UiRuntime, Rect, crate::ComponentId) {
    let mut workbench = EditorWorkbench::new(1200.0, 760.0);
    workbench.activate_panel_tab("output_log");
    workbench.with_state(|s| {
        s.output_log.clear();
        s.output_log.push(EditorConsoleEntry::new(
            "Engine",
            MESSAGE,
            EditorConsoleLevel::Info,
        ));
    });
    let (mut source, target) = pair(workbench);
    let rect = content(&mut source, "output_log");
    let view = panels::output_log::row_viewport(rect);
    let width = crate::core::FontSystem::shared()
        .unwrap()
        .shape_text("A", 11.0)
        .width;
    let down = source.dispatch_event(&UiEvent::pointer_down(Point::new(
        view.bounds.x + 74.0 + width,
        view.bounds.y + 10.0,
    )));
    let identity = root(&mut source).read_state(|s| s.output_log.edit_target_id());
    assert_eq!(down.focused, Some(identity));
    assert_eq!(down.pointer_capture, Some(identity));
    assert!(root(&mut source).read_state(|s| s.output_log.selection.dragging));
    (source, target, rect, identity)
}
fn finish(source: &mut UiRuntime, rect: Rect, identity: crate::ComponentId) {
    assert_eq!(source.focused(), Some(identity));
    assert_eq!(source.pointer_capture(), Some(identity));
    assert!(
        root(source).read_state(|s| s.output_log.selection.dragging),
        "另一宿主无权取消此原日志拖选"
    );
    let view = panels::output_log::row_viewport(rect);
    source.dispatch_event(&UiEvent::pointer_move(Point::new(
        view.bounds.right() + 60.0,
        view.bounds.y + 32.0,
    )));
    let up = source.dispatch_event(&UiEvent::pointer_up(Point::new(
        view.bounds.x + 74.0,
        view.bounds.y + 32.0,
    )));
    assert!(up.pointer_capture.is_none());
    assert_eq!(up.focused, Some(identity));
    assert_eq!(
        shortcut(source, KeyCode::C).clipboard_commands,
        vec![ClipboardCommand::Write(SELECTED.into())]
    );
    root(source).read_state(|s| {
        assert_eq!(s.output_log.entries()[0].message, MESSAGE);
        assert!(!s.output_log.selection.dragging);
    });
    assert!(root(source).take_host_commands().is_empty());
}
#[test]
fn before_foreign_text_window_move_keeps_original_log_drag_and_copy() {
    let (mut source, mut target, rect, identity) = fixture();
    foreign_move(&mut target);
    finish(&mut source, rect, identity);
}
#[test]
fn before_foreign_text_window_unfocus_keeps_original_log_drag_and_copy() {
    let (mut source, mut target, rect, identity) = fixture();
    target.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
    finish(&mut source, rect, identity);
}
#[test]
fn before_original_log_window_unfocus_still_cancels_original_drag() {
    let (mut source, _target, _, identity) = fixture();
    let unfocused = source.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
    assert!(unfocused.pointer_capture.is_none());
    assert!(!root(&mut source).read_state(|s| s.output_log.selection.dragging));
    assert_eq!(
        root(&mut source).read_state(|s| s.output_log.edit_target_id()),
        identity
    );
    assert!(root(&mut source).take_host_commands().is_empty());
}
