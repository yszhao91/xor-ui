//! 工具原手势在源Tab失效时撤销；目的接纳前不得消费源捕获。
use super::{fixture::*, tool::tool_pair, *};

fn start() -> (UiRuntime, UiRuntime, Point, f32) {
    let (mut source, target, _model) = tool_pair();
    let bounds = content(&mut source, "long-tool");
    let layout = root(&mut source)
        .read_state(|s| panels::tool_panel::layout_for_state("long-tool", bounds, s).unwrap());
    let metrics = panels::tool_panel::scrollbar::metrics(&layout, 0.0).unwrap();
    let point = Point::new(metrics.thumb.x + 3.0, metrics.thumb.y + 3.0);
    let identity = root(&mut source).component_id;
    assert_eq!(
        source
            .dispatch_event(&UiEvent::pointer_down(point))
            .pointer_capture,
        Some(identity)
    );
    assert!(
        root(&mut source).read_state(|s| s.tool_panel_sessions["long-tool"].scroll_drag.is_some())
    );
    (source, target, point, metrics.track.bottom() + 100.0)
}
fn assert_cancelled(source: &mut UiRuntime) {
    assert!(source.pointer_capture().is_none());
    assert!(root(source).read_state(|s| s.tool_panel_sessions["long-tool"].scroll_drag.is_none()));
    assert!(root(source).take_tool_panel_requests().is_empty());
}
#[test]
fn tool_close_reopen_same_key_rejects_old_tab_scroll_gesture() {
    let (mut source, _target, start, bottom) = start();
    let original = root(&mut source).panel_tab_instance("long-tool").unwrap();
    assert!(root(&mut source).dock_layout.close_tab_by_key("long-tool"));
    assert!(root(&mut source).show_panel_raw("long-tool"));
    assert_ne!(
        root(&mut source).panel_tab_instance("long-tool"),
        Some(original)
    );
    source.synchronize();
    assert_cancelled(&mut source);
    source.dispatch_event(&UiEvent::pointer_move(Point::new(start.x, bottom)));
    assert_eq!(
        root(&mut source).read_state(|s| s.tool_panel_sessions["long-tool"].scroll_y),
        0.0
    );
}
#[test]
fn tool_becoming_inactive_cancels_original_capture_without_late_scroll() {
    let (mut source, _target, _, _) = start();
    assert!(root(&mut source).activate_panel_tab("inspector"));
    source.synchronize();
    assert_cancelled(&mut source);
    assert_eq!(
        root(&mut source).read_state(|s| s.tool_panel_sessions["long-tool"].scroll_y),
        0.0
    );
}
#[test]
fn tool_pending_then_commit_cancels_only_source_gesture_and_destination_can_start_fresh() {
    let (mut source, _text_window, _, _) = start();
    let tab = root(&mut source)
        .all_panels()
        .into_iter()
        .find(|tab| tab.key == "long-tool")
        .unwrap();
    let original = tab.instance_id();
    let container = root(&mut source).panel_container_for_tab(&tab.key).unwrap();
    let request = root(&mut source)
        .prepare_panel_detach(&tab, Point::new(20.0, 20.0))
        .unwrap();
    let pending = root(&mut source)
        .detached_from_container(tab, container, 640.0, 480.0)
        .unwrap();
    let mut target = UiRuntime::new(pending);
    target.synchronize();
    assert!(
        root(&mut source).read_state(|s| s.tool_panel_sessions["long-tool"].scroll_drag.is_some())
    );
    assert_eq!(
        source.pointer_capture(),
        Some(root(&mut source).component_id)
    );
    root(&mut source).commit_detach_request(request).unwrap();
    source.synchronize();
    assert_cancelled(&mut source);
    root(&mut target).activate_detached_host();
    render(&mut target, 640, 480);
    assert_eq!(
        root(&mut target).panel_tab_instance("long-tool"),
        Some(original)
    );
    let bounds = content(&mut target, "long-tool");
    let layout = root(&mut target)
        .read_state(|s| panels::tool_panel::layout_for_state("long-tool", bounds, s).unwrap());
    let metrics = panels::tool_panel::scrollbar::metrics(&layout, 0.0).unwrap();
    let point = Point::new(metrics.thumb.x + 3.0, metrics.thumb.y + 3.0);
    let identity = root(&mut target).component_id;
    assert_eq!(
        target
            .dispatch_event(&UiEvent::pointer_down(point))
            .pointer_capture,
        Some(identity)
    );
    target.dispatch_event(&UiEvent::pointer_move(Point::new(
        point.x,
        metrics.track.bottom() + 100.0,
    )));
    assert_eq!(
        root(&mut target).read_state(|s| s.tool_panel_sessions["long-tool"].scroll_y),
        layout.max_scroll
    );
    source.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
    assert!(
        root(&mut target).read_state(|s| s.tool_panel_sessions["long-tool"].scroll_drag.is_some())
    );
    target.dispatch_event(&UiEvent::pointer_up(point));
    assert_cancelled(&mut target);
}
