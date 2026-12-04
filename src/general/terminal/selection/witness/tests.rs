//! 缓存资格/失效边界；Cells仍仅由原Runtime指针建立，不写selection造绿。
use super::*;
use crate::general::terminal::{TerminalHandle, TerminalSelection, TerminalView};
use crate::{ClipboardCommand, Component, EditCommand, Point, Rect, UiEvent, UiRuntime};

fn view(runtime: &mut UiRuntime) -> &mut TerminalView {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

fn cached(runtime: &mut UiRuntime) -> Option<usize> {
    match view(runtime).selection.as_ref() {
        Some(TerminalSelection::Cells { witness, .. }) => {
            Some(witness.last_checked.load(Ordering::Relaxed))
        }
        _ => None,
    }
}

fn copy(runtime: &mut UiRuntime) -> Vec<ClipboardCommand> {
    runtime
        .dispatch_event(&UiEvent::Edit(EditCommand::Copy))
        .clipboard_commands
}

fn drag(runtime: &mut UiRuntime) {
    let last = Point::new(
        8.0 + 6.5 * crate::general::terminal::TERMINAL_CELL_WIDTH,
        6.0,
    );
    for event in [
        UiEvent::pointer_down(Point::new(9.0, 6.0)),
        UiEvent::pointer_move(last),
        UiEvent::pointer_up(last),
    ] {
        assert!(runtime.dispatch_event(&event).consumed);
    }
    assert_eq!(runtime.pointer_capture(), None);
}

fn runtime(text: &str) -> (UiRuntime, TerminalHandle) {
    let mut view = TerminalView::default();
    view.set_bounds(Rect::new(0.0, 0.0, 400.0, 240.0));
    view.update_transform(&crate::Transform2D::identity());
    let handle = view.handle();
    handle.take_requests();
    let mut runtime = UiRuntime::new(view);
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(12.0, 12.0)));
    runtime.dispatch_event(&UiEvent::pointer_up(Point::new(12.0, 12.0)));
    handle.push_output(text.as_bytes());
    drag(&mut runtime);
    (runtime, handle)
}

fn fixture() -> (UiRuntime, TerminalHandle) {
    let (mut runtime, handle) = runtime("row-003\r\nrow-004");
    assert_eq!(
        copy(&mut runtime),
        vec![ClipboardCommand::Write("row-003".into())]
    );
    (runtime, handle)
}

#[test]
fn terminal_stamp_preserves_public_send_sync_and_clone() {
    fn require_send_sync<T: Send + Sync>() {}
    require_send_sync::<TerminalView>();
    let (mut runtime, handle) = fixture();
    let clone = view(&mut runtime).clone();
    assert!(std::sync::Arc::ptr_eq(&clone.handle.0, &handle.0));
    assert_eq!(clone.handle.size(), (11, 45));
    assert!(!format!("{clone:?}").contains("row-003"));
}

#[test]
fn terminal_stamp_stable_empty_status_and_requests_keep_one_validated_key() {
    let (mut runtime, handle) = fixture();
    let stamp = handle.lock().screen_stamp.unwrap();
    let key = usize::try_from(stamp).unwrap();
    assert_eq!(cached(&mut runtime), Some(key));
    handle.push_output(b"");
    handle.set_status(true, "连接状态不改VT正文");
    handle.send_input(b"x".to_vec()).unwrap();
    assert_eq!(handle.take_requests().len(), 1);
    assert_eq!(handle.lock().screen_stamp, Some(stamp));
    for _ in 0..8 {
        runtime.synchronize();
    }
    assert_eq!(cached(&mut runtime), Some(key));
    assert_eq!(
        copy(&mut runtime),
        vec![ClipboardCommand::Write("row-003".into())]
    );
    assert_eq!(handle.lock().screen_stamp, Some(stamp));
}

#[test]
fn terminal_stamp_dirty_sgr_rechecks_exact_text_then_changed_cells_revoke() {
    let (mut runtime, handle) = fixture();
    let old_key = cached(&mut runtime);
    handle.push_output(b"\x1b[0m");
    let stamp = handle.lock().screen_stamp.unwrap();
    assert_ne!(old_key, Some(usize::try_from(stamp).unwrap()));
    assert_eq!(cached(&mut runtime), old_key);
    assert_eq!(
        copy(&mut runtime),
        vec![ClipboardCommand::Write("row-003".into())]
    );
    assert_eq!(cached(&mut runtime), Some(usize::try_from(stamp).unwrap()));
    handle.push_output(b"\x1b[1;1Hnew-007");
    assert!(copy(&mut runtime).is_empty());
    assert_eq!(cached(&mut runtime), None);
    assert!(handle.take_requests().is_empty());
}

#[test]
fn terminal_stamp_actual_resize_invalidates_other_view_of_shared_handle() {
    let (mut runtime, handle) = fixture();
    let mut other = UiRuntime::new(view(&mut runtime).clone());
    let stamp = handle.lock().screen_stamp;
    view(&mut runtime).set_bounds(Rect::new(0.0, 0.0, 400.0, 240.0));
    assert_eq!(handle.lock().screen_stamp, stamp);
    assert!(other.root().text_edit_state().unwrap().copy);
    view(&mut runtime).set_bounds(Rect::new(0.0, 0.0, 420.0, 240.0));
    assert_eq!(handle.size(), (11, 48));
    assert_ne!(handle.lock().screen_stamp, stamp);
    other.synchronize();
    assert!(!other.root().text_edit_state().unwrap().copy);
    assert_eq!(cached(&mut other), None);
}

#[test]
fn terminal_stamp_all_copy_and_persistent_scrollback_cover_shared_clone() {
    let text = (0..24)
        .map(|n| format!("row-{n:03}"))
        .collect::<Vec<_>>()
        .join("\r\n");
    let (mut runtime, handle) = runtime(&text);
    let first = handle.contents().lines().next().unwrap().to_owned();
    assert_eq!(copy(&mut runtime), vec![ClipboardCommand::Write(first)]);
    let mut other = UiRuntime::new(view(&mut runtime).clone());
    let before = handle.lock().screen_stamp;
    runtime.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
    assert_eq!(
        copy(&mut runtime),
        vec![ClipboardCommand::Write(text.replace("\r\n", "\n"))]
    );
    assert_ne!(handle.lock().screen_stamp, before);
    assert_eq!(handle.lock().parser.screen().scrollback(), 0);
    other.synchronize();
    assert!(other.root().text_edit_state().unwrap().copy);
    assert_eq!(
        cached(&mut other),
        Some(usize::try_from(handle.lock().screen_stamp.unwrap()).unwrap())
    );
    let mut key = crate::KeyboardEvent::new(crate::KeyCode::PageUp, crate::KeyboardEventType::Down);
    key.shift = true;
    runtime.dispatch_event(&UiEvent::Keyboard(key));
    assert!(handle.lock().parser.screen().scrollback() > 0);
    other.synchronize();
    assert!(!other.root().text_edit_state().unwrap().copy);
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("")));
    assert_eq!(handle.lock().parser.screen().scrollback(), 0);
    handle.take_requests();
    assert_eq!(cached(&mut other), None);
}

#[test]
fn terminal_stamp_overflow_and_unrepresentable_key_never_allow_none_fast_path() {
    let (mut runtime, handle) = fixture();
    // 仅为不可实际遍历2^64次的边界布置clock，不直接写选区或正文。
    {
        let mut buffer = handle.lock();
        buffer.screen_stamp = Some(u64::try_from(usize::MAX).unwrap());
        assert_eq!(cache_key(&buffer), None);
        buffer.screen_stamp = Some(u64::MAX);
        assert_eq!(cache_key(&buffer), None);
    }
    drag(&mut runtime);
    assert_eq!(cached(&mut runtime), Some(usize::MAX));
    handle.push_output(b"\x1b[1;1Hnew-007");
    assert_eq!(handle.lock().screen_stamp, None);
    assert!(copy(&mut runtime).is_empty());
    handle.push_output(b"\x1b[1;1Hrow-003");
    drag(&mut runtime);
    assert_eq!(cached(&mut runtime), Some(usize::MAX));
    handle.push_output(b"\x1b[1;1Hnew-007");
    assert_eq!(handle.lock().screen_stamp, None);
    assert!(copy(&mut runtime).is_empty());
}

#[test]
fn terminal_stamp_advances_before_mutable_borrow_even_when_guard_is_poisoned() {
    let (mut runtime, handle) = fixture();
    let old = handle.lock().screen_stamp.unwrap();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut buffer = handle.lock();
        let _screen = buffer.screen_mut();
        panic!("仅验证原poison恢复不能沿用修改前stamp");
    }));
    assert!(result.is_err());
    assert_eq!(handle.lock().screen_stamp, old.checked_add(1));
    assert_eq!(
        copy(&mut runtime),
        vec![ClipboardCommand::Write("row-003".into())]
    );
    handle.push_output(b"\x1b[1;1Hnew-007");
    assert!(copy(&mut runtime).is_empty());
}
