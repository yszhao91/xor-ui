//! 可独立挂原基线的两阶段Before：实际拖出请求不得提前移除原源。
use super::*;
use crate::core::UiRuntime;
fn root(runtime: &mut UiRuntime) -> &mut DockLayout {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
#[test]
fn dock_detach_before_pointer_request_preserves_source_until_native_acceptance() {
    let mut dock = DockLayout::new(Rect::new(0., 0., 800., 500.)).with_root(DockNode::new_panel(
        "source".into(),
        PanelTab::new("original", "原页面"),
    ));
    dock.attach_tab_relative_to_key(
        PanelTab::new("other", "其它页面"),
        "original",
        DockDirection::Center,
    );
    dock.activate_tab_by_key("original");
    dock.layout();
    let before = serde_json::to_value(&dock.root).unwrap();
    let header = dock.tab_header_rect("original").unwrap();
    let mut runtime = UiRuntime::new(dock);
    let point = Point::new(header.x + 8., header.y + 12.);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(1000., 300.)));
    runtime.dispatch_event(&UiEvent::pointer_up(Point::new(1000., 300.)));
    let request = root(&mut runtime)
        .take_detach_requests()
        .pop()
        .expect("真实拖出应产生原请求");
    assert_eq!(request.tab.key, "original");
    assert!(
        root(&mut runtime).contains_tab_key("original"),
        "目的原生窗口尚未接纳时必须保留原源"
    );
    assert_eq!(
        serde_json::to_value(&root(&mut runtime).root).unwrap(),
        before
    );
}
