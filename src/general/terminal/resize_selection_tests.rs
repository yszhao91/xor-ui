//! 原 UiRuntime 网格变更与选区来源合同；不写入私有选区或捕获状态。
use super::*;
use crate::core::{ClipboardCommand, ClipboardEvent, Point, UiRuntime};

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

fn copy(runtime: &mut UiRuntime) -> Vec<ClipboardCommand> {
    runtime
        .dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Copy))
        .clipboard_commands
}

fn drag(runtime: &mut UiRuntime, start: Point, end: Point, finish: bool) {
    runtime.dispatch_event(&UiEvent::pointer_down(start));
    runtime.dispatch_event(&UiEvent::pointer_move(end));
    if finish {
        runtime.dispatch_event(&UiEvent::pointer_up(end));
    }
}

fn resize(runtime: &mut UiRuntime, rect: Rect) {
    let view = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<TerminalView>()
        .unwrap();
    view.set_bounds(rect);
    view.update_transform(&crate::Transform2D::identity());
    runtime.synchronize();
}

fn same_author(runtime: &mut UiRuntime, handle: &TerminalHandle) -> bool {
    let view = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<TerminalView>()
        .unwrap();
    Arc::ptr_eq(&handle.0, &view.handle().0)
}

#[test]
fn terminal_resize_revokes_cells_only_when_actual_vt_grid_changes() {
    let (mut runtime, handle) = runtime();
    handle.push_output(b"original-cells");
    let focus = runtime.focused();
    drag(
        &mut runtime,
        Point::new(9.0, 6.0),
        Point::new(67.0, 6.0),
        true,
    );
    let original = vec![ClipboardCommand::Write("original".into())];
    assert_eq!(copy(&mut runtime), original);
    assert_eq!(handle.size(), (11, 45));

    // 真实宿主逐帧设置 bounds；纯位置/同网格像素变化不能撤销选区。
    for rect in [
        Rect::new(0.0, 0.0, 400.0, 240.0),
        Rect::new(24.0, 12.0, 401.0, 241.0),
    ] {
        resize(&mut runtime, rect);
        assert_eq!(handle.size(), (11, 45));
        assert_eq!(copy(&mut runtime), original);
        assert!(handle.take_requests().is_empty());
    }

    resize(&mut runtime, Rect::new(24.0, 12.0, 50.0, 240.0));
    assert_eq!(handle.size(), (11, 4));
    assert!(handle.contents().starts_with("orig"));
    let actual = copy(&mut runtime);
    eprintln!(
        "TERMINAL_RESIZE_CELLS grid={:?} clipboard={actual:?}",
        handle.size()
    );
    assert!(actual.is_empty(), "旧 Cells 不能复制已改变的 VT 网格");
    assert_eq!(runtime.focused(), focus);
    assert!(same_author(&mut runtime, &handle));
    assert_eq!(
        handle.take_requests(),
        vec![TerminalRequest::Resize { rows: 11, cols: 4 }]
    );

    drag(
        &mut runtime,
        Point::new(33.0, 18.0),
        Point::new(58.0, 18.0),
        true,
    );
    assert_eq!(
        copy(&mut runtime),
        vec![ClipboardCommand::Write("orig".into())]
    );
    resize(&mut runtime, Rect::new(24.0, 12.0, 50.0, 259.0));
    assert_eq!(handle.size(), (12, 4));
    assert!(copy(&mut runtime).is_empty());
    assert_eq!(runtime.pointer_capture(), None);
    assert!(same_author(&mut runtime, &handle));
    assert_eq!(
        handle.take_requests(),
        vec![TerminalRequest::Resize { rows: 12, cols: 4 }]
    );
}

#[test]
fn terminal_resize_cancels_original_drag_capture_before_old_tail() {
    let (mut runtime, handle) = runtime();
    handle.push_output(b"original-cells");
    let focus = runtime.focused();
    drag(
        &mut runtime,
        Point::new(9.0, 6.0),
        Point::new(67.0, 6.0),
        false,
    );
    assert_eq!(
        copy(&mut runtime),
        vec![ClipboardCommand::Write("original".into())]
    );
    assert_eq!(runtime.pointer_capture(), focus);
    assert!(focus.is_some());
    resize(&mut runtime, Rect::new(0.0, 0.0, 50.0, 240.0));
    assert_eq!(handle.size(), (11, 4));
    eprintln!(
        "TERMINAL_RESIZE_CAPTURE capture={:?}",
        runtime.pointer_capture()
    );
    assert_eq!(runtime.pointer_capture(), None, "网格变更应释放原拖选捕获");
    assert!(copy(&mut runtime).is_empty());
    runtime.dispatch_event(&UiEvent::pointer_up(Point::new(34.0, 6.0)));
    assert!(copy(&mut runtime).is_empty());
    drag(
        &mut runtime,
        Point::new(9.0, 6.0),
        Point::new(34.0, 6.0),
        true,
    );
    assert_eq!(
        copy(&mut runtime),
        vec![ClipboardCommand::Write("orig".into())]
    );
    assert_eq!(runtime.pointer_capture(), None);
    assert_eq!(runtime.focused(), focus);
    assert!(same_author(&mut runtime, &handle));
    assert_eq!(
        handle.take_requests(),
        vec![TerminalRequest::Resize { rows: 11, cols: 4 }]
    );
}

#[test]
fn terminal_resize_preserves_all_selection_on_the_original_buffer() {
    let (mut runtime, handle) = runtime();
    handle.push_output(b"head\r\nmiddle\r\ntail");
    runtime.dispatch_event(&UiEvent::Edit(crate::core::EditCommand::SelectAll));
    let original = vec![ClipboardCommand::Write("head\nmiddle\ntail".into())];
    assert_eq!(copy(&mut runtime), original);
    let focus = runtime.focused();
    resize(&mut runtime, Rect::new(12.0, 24.0, 600.0, 278.0));
    assert_eq!(handle.size(), (13, 69));
    assert_eq!(copy(&mut runtime), original);
    assert_eq!(runtime.focused(), focus);
    assert_eq!(runtime.pointer_capture(), None);
    assert!(same_author(&mut runtime, &handle));
    assert_eq!(
        handle.take_requests(),
        vec![TerminalRequest::Resize { rows: 13, cols: 69 }]
    );
}
