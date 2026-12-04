//! 原阻挡层消费Down后只通知其真实owner，不普通派发、不广播到底层。
use super::*;
use crate::{ComponentTransform, LayoutProps, OverlayController, Point, Rect, Theme};
#[path = "overlay_down_tests/probe.rs"]
mod probe;
use probe::*;

#[test]
fn runtime_overlay_down_notifies_only_top_inside_owner_without_normal_dispatch() {
    let mut runtime = runtime();
    let top = tree(&mut runtime).top.overlay.owner();
    let bottom = tree(&mut runtime).bottom.overlay.owner();
    assert_ne!(top, bottom);
    let outcome = runtime.dispatch_event(&UiEvent::pointer_down(Point::new(40., 40.)));
    assert!(outcome.consumed);
    assert!(outcome.application_actions.is_empty());
    let root = tree(&mut runtime);
    assert_eq!(root.top.notices, 1);
    assert_eq!(root.bottom.notices, 0);
    assert_eq!(
        root.normal_events, 0,
        "不能让原阻挡Down穿透普通Workbench事件"
    );
    let outcome = runtime.dispatch_event(&UiEvent::pointer_down(Point::new(400., 300.)));
    assert!(outcome.consumed);
    assert_eq!(
        tree(&mut runtime).top.notices,
        1,
        "outside关闭不能冒充菜单内新Down"
    );
    assert_eq!(tree(&mut runtime).bottom.notices, 0);
}

#[test]
fn runtime_overlay_down_missing_hidden_owner_does_not_fall_through_to_visible_peer() {
    let mut runtime = runtime();
    let original = tree(&mut runtime).top.overlay.owner();
    assert!(
        runtime
            .overlays()
            .iter()
            .any(|overlay| overlay.owner == original)
    );
    tree(&mut runtime).show_top = false;
    // 原组件退出可见树，但其已注册旧Overlay仍可阻挡；不能改认另一个可见owner。
    let outcome = runtime.dispatch_event(&UiEvent::pointer_down(Point::new(40., 40.)));
    assert!(outcome.consumed);
    assert!(outcome.application_actions.is_empty());
    let root = tree(&mut runtime);
    assert_eq!(root.top.notices, 0);
    assert_eq!(root.bottom.notices, 0);
    assert_eq!(root.normal_events, 0);
}
