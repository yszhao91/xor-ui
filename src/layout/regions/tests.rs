//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;

fn draggable_header() -> Header {
    Header::new(0.0, 0.0, 320.0).with_draggable(true)
}

#[test]
fn header_click_does_not_start_window_drag_until_pointer_moves_past_threshold() {
    let mut header = draggable_header();

    assert_eq!(
        header.window_drag_event(&UiEvent::pointer_down(Point::new(12.0, 16.0))),
        None
    );
    assert!(!header.is_dragging);
    let pending = header.pending_drag_start.expect("pending drag is recorded");
    assert_eq!(pending.x, 12.0);
    assert_eq!(pending.y, 16.0);

    assert_eq!(
        header.window_drag_event(&UiEvent::pointer_move(Point::new(14.0, 18.0))),
        None
    );
    assert!(!header.is_dragging);

    assert_eq!(
        header.window_drag_event(&UiEvent::pointer_move(Point::new(42.0, 40.0))),
        Some(WindowDragEvent::Start { x: 12.0, y: 16.0 })
    );
    assert!(header.is_dragging);
    assert!(header.pending_drag_start.is_none());

    assert_eq!(
        header.window_drag_event(&UiEvent::pointer_move(Point::new(46.0, 43.0))),
        Some(WindowDragEvent::Dragging { dx: 34.0, dy: 27.0 })
    );
    assert_eq!(
        header.window_drag_event(&UiEvent::pointer_up(Point::new(46.0, 43.0))),
        Some(WindowDragEvent::End)
    );
    assert!(!header.is_dragging);
}

#[test]
fn header_mouse_up_cancels_pending_drag_without_emitting_end() {
    let mut header = draggable_header();

    assert_eq!(
        header.window_drag_event(&UiEvent::pointer_down(Point::new(12.0, 16.0))),
        None
    );
    assert_eq!(
        header.window_drag_event(&UiEvent::pointer_up(Point::new(12.0, 16.0))),
        None
    );
    assert!(!header.is_dragging);
    assert!(header.pending_drag_start.is_none());
}
