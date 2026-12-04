//! 原UiRuntime方向光标、捕获/世界坐标及取消，布局身份沿用真实Dock树。
use super::*;
use crate::core::{CursorIcon, Transform2D, UiRuntime, WindowEvent};
fn dock(direction: SplitDirection) -> DockLayout {
    let mut dock =
        DockLayout::new(Rect::new(0.0, 0.0, 800.0, 600.0)).with_root(DockNode::new_split(
            "split".into(),
            direction,
            0.5,
            DockNode::new_panel("a".into(), PanelTab::new("a", "A")),
            DockNode::new_panel("b".into(), PanelTab::new("b", "B")),
        ));
    dock.transform.set_position(45.0, 65.0);
    dock.layout();
    dock.update_transform(&Transform2D::identity());
    dock
}
fn root(runtime: &mut UiRuntime) -> &mut DockLayout {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
#[test]
fn actual_dock_resize_cursor_matches_axis_and_survives_captured_move_then_restores() {
    for direction in [SplitDirection::Horizontal, SplitDirection::Vertical] {
        let dock = dock(direction);
        let cursor = DockLayout::direction_cursor(direction);
        let handle = dock.split_handles["split"].rect;
        let point = Point::new(
            handle.x + handle.width / 2.0 + 45.0,
            handle.y + handle.height / 2.0 + 65.0,
        );
        let mut runtime = UiRuntime::new(dock);
        let hover = runtime.dispatch_event(&UiEvent::pointer_move(point));
        assert_eq!(hover.cursor, cursor);
        assert!(hover.consumed);
        let down = runtime.dispatch_event(&UiEvent::pointer_down(point));
        assert!(down.pointer_capture.is_some());
        assert_eq!(down.cursor, cursor);
        let outside = Point::new(2000.0, 2000.0);
        let moving = runtime.dispatch_event(&UiEvent::pointer_move(outside));
        assert_eq!(moving.cursor, cursor);
        assert!(root(&mut runtime).split_ratio("split").unwrap() > 0.5);
        let leave = runtime.dispatch_event(&UiEvent::pointer_leave());
        assert_eq!(leave.cursor, cursor, "捕获拖动离开客户区仍保方向");
        let up = runtime.dispatch_event(&UiEvent::pointer_up(outside));
        assert!(up.pointer_capture.is_none());
        assert_eq!(up.cursor, CursorIcon::Default);
        let body = runtime.dispatch_event(&UiEvent::pointer_move(Point::new(70.0, 130.0)));
        assert_eq!(body.cursor, CursorIcon::Default);
        let leave = runtime.dispatch_event(&UiEvent::pointer_leave());
        assert_eq!(leave.cursor, CursorIcon::Default);
    }
}
#[test]
fn actual_dock_escape_and_window_unfocused_release_resize_cursor_and_capture() {
    for cancel in [
        UiEvent::key_down(crate::KeyCode::Escape),
        UiEvent::Window(WindowEvent::Unfocused),
    ] {
        let mut dock = dock(SplitDirection::Horizontal);
        dock.preview_external_drag(
            PanelTab::new("external", "External"),
            Point::new(400.0, 100.0),
        );
        let mut runtime = UiRuntime::new(dock);
        runtime.dispatch_event(&UiEvent::pointer_down(Point::new(445.0, 200.0)));
        assert!(runtime.pointer_capture().is_some());
        let result = runtime.dispatch_event(&cancel);
        assert!(result.pointer_capture.is_none());
        assert_eq!(result.cursor, CursorIcon::Default);
        assert!(!root(&mut runtime).is_resizing_split());
        assert!(root(&mut runtime).external_drag_preview.is_none());
    }
}
