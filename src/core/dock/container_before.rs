//! 原 JSON/UiRuntime 的前置合同；不依赖候选 API，可在原生产基线编译。
use super::*;
use crate::core::UiRuntime;
use serde_json::{Value, json};

fn panel(id: &str, key: &str, role: &str, empty: &str) -> DockNode {
    let mut value =
        serde_json::to_value(DockNode::new_panel(id.into(), PanelTab::new(key, key))).unwrap();
    value["Panel"]["container"] = json!({"role":role,"empty":empty});
    serde_json::from_value(value).unwrap()
}
fn root(runtime: &mut UiRuntime) -> &mut DockLayout {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn ready(side_empty: &str) -> UiRuntime {
    let node = DockNode::new_split(
        "root".into(),
        SplitDirection::Horizontal,
        0.25,
        panel("left", "side", "test.sidebar", side_empty),
        panel("right", "editor", "test.editor", "keep-visible"),
    );
    let mut dock = DockLayout::new(Rect::new(0., 0., 1000., 600.)).with_root(node);
    dock.layout();
    UiRuntime::new(dock)
}
fn metadata(dock: &DockLayout, id: &str) -> Value {
    let node = dock.root.as_ref().unwrap().find_node(id).unwrap();
    serde_json::to_value(node).unwrap()["Panel"]["container"].clone()
}

#[test]
fn dock_container_before_json_keeps_original_metadata_without_content_key_inference() {
    let mut runtime = ready("keep-hidden");
    assert_eq!(
        metadata(root(&mut runtime), "left"),
        json!({"role":"test.sidebar","empty":"keep-hidden"})
    );
    assert_eq!(
        metadata(root(&mut runtime), "right"),
        json!({"role":"test.editor","empty":"keep-visible"})
    );
}

#[test]
fn dock_container_before_last_tab_keep_hidden_retains_tree_and_restores_original_ratio() {
    let mut runtime = ready("keep-hidden");
    let before = root(&mut runtime).panel_rect("left").unwrap();
    let tab = root(&mut runtime).take_tab_by_key("side").unwrap();
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(10., 100.)));
    assert!(
        root(&mut runtime)
            .root
            .as_ref()
            .unwrap()
            .find_node("left")
            .is_some(),
        "空的隐藏保留组必须仍在唯一原树中"
    );
    assert!(root(&mut runtime).panel_rect("left").is_none());
    assert_eq!(root(&mut runtime).panel_rect("right").unwrap().width, 1000.);
    assert_eq!(root(&mut runtime).split_ratio("root"), Some(0.25));
    let node = root(&mut runtime).root.as_mut().unwrap();
    assert!(DockLayout::add_tab_to_panel(node, "left", tab));
    root(&mut runtime).layout();
    assert_eq!(root(&mut runtime).panel_rect("left"), Some(before));
}

#[test]
fn dock_container_before_empty_editor_is_real_drop_target_without_fake_tab() {
    let mut dock = DockLayout::new(Rect::new(0., 0., 1000., 600.)).with_root(panel(
        "editor",
        "old-file",
        "test.editor",
        "keep-visible",
    ));
    dock.layout();
    let mut runtime = UiRuntime::new(dock);
    assert!(root(&mut runtime).close_tab_by_key("old-file"));
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(500., 300.)));
    runtime.dispatch_event(&UiEvent::pointer_up(Point::new(500., 300.)));
    assert_eq!(root(&mut runtime).panel_tab_keys("editor"), Some(vec![]));
    assert_eq!(
        root(&mut runtime).panel_rect("editor"),
        Some(Rect::new(0., 0., 1000., 600.))
    );
    assert!(root(&mut runtime).get_active_tab_rects().is_empty());
    assert_eq!(runtime.pointer_capture(), None);
    assert!(root(&mut runtime).dock_external_tab(
        PanelTab::new("next-file", "next-file"),
        Point::new(500., 300.)
    ));
    assert_eq!(
        root(&mut runtime).panel_for_tab("next-file").as_deref(),
        Some("editor")
    );
    assert_eq!(
        metadata(root(&mut runtime), "editor")["role"],
        "test.editor"
    );
}

#[test]
fn dock_container_before_center_merge_keeps_destination_role_then_anchor_can_close() {
    let mut runtime = ready("keep-hidden");
    assert!(root(&mut runtime).attach_tab_relative_to_key(
        PanelTab::new("arbitrary-page", "页面"),
        "side",
        DockDirection::Center
    ));
    assert!(root(&mut runtime).close_tab_by_key("side"));
    let header = root(&mut runtime)
        .tab_header_rect("arbitrary-page")
        .unwrap();
    let point = Point::new(header.x + 8., header.y + 8.);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert_eq!(metadata(root(&mut runtime), "left")["role"], "test.sidebar");
    assert_eq!(
        root(&mut runtime)
            .panel_for_tab("arbitrary-page")
            .as_deref(),
        Some("left")
    );
    assert_eq!(root(&mut runtime).all_tabs().len(), 2);
}
