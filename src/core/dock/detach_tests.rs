//! 原Runtime/原Dock的两阶段寿命合同；未模拟领域作者代次。
use super::*;
use crate::core::UiRuntime;
fn root(runtime: &mut UiRuntime) -> &mut DockLayout {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn fixture() -> UiRuntime {
    let mut dock = DockLayout::new(Rect::new(0., 0., 900., 600.)).with_root(DockNode::new_split(
        "root".into(),
        SplitDirection::Horizontal,
        0.4,
        DockNode::new_panel("source".into(), PanelTab::new("original", "原页面")),
        DockNode::new_panel("other".into(), PanelTab::new("other", "其它页面")),
    ));
    dock.layout();
    UiRuntime::new(dock)
}
fn request(runtime: &mut UiRuntime) -> DockDetachRequest {
    let header = root(runtime).tab_header_rect("original").unwrap();
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(
        header.x + 8.,
        header.y + 12.,
    )));
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(1100., 400.)));
    runtime.dispatch_event(&UiEvent::pointer_up(Point::new(1100., 400.)));
    root(runtime)
        .take_detach_requests()
        .pop()
        .expect("原拖动请求")
}
fn snapshot(runtime: &mut UiRuntime) -> serde_json::Value {
    serde_json::to_value(&root(runtime).root).unwrap()
}
#[test]
fn dock_detach_cancel_or_native_failure_keeps_unknown_remove_source_exactly() {
    let mut runtime = fixture();
    if let Some(DockNode::Panel { container, .. }) = root(&mut runtime)
        .root
        .as_mut()
        .unwrap()
        .find_node_mut("source")
    {
        container.role = Some("plugin.unknown-origin".into());
    }
    let before = snapshot(&mut runtime);
    let request = request(&mut runtime);
    assert_eq!(snapshot(&mut runtime), before);
    assert!(root(&mut runtime).can_commit_detach_request(&request));
    root(&mut runtime).cancel_detach_request(request);
    assert_eq!(snapshot(&mut runtime), before);
    assert!(root(&mut runtime).contains_tab_key("original"));
}
#[test]
fn dock_detach_commit_preserves_later_splits_reorder_and_closes_only_original_instance() {
    let mut runtime = fixture();
    let request = request(&mut runtime);
    let original = request.tab.instance_id();
    assert!(root(&mut runtime).attach_tab_relative_to_key(
        PanelTab::new("new", "新页面"),
        "other",
        DockDirection::Right
    ));
    assert!(root(&mut runtime).attach_tab_relative_to_key(
        PanelTab::new("background", "后台页面"),
        "original",
        DockDirection::Center
    ));
    let header = root(&mut runtime).tab_header_rect("original").unwrap();
    let end = root(&mut runtime).panel_rect("source").unwrap();
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(
        header.x + 8.,
        header.y + 12.,
    )));
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
        end.right() - 10.,
        end.y + 12.,
    )));
    runtime.dispatch_event(&UiEvent::pointer_up(Point::new(
        end.right() - 10.,
        end.y + 12.,
    )));
    assert!(root(&mut runtime).can_commit_detach_request(&request));
    root(&mut runtime).commit_detach_request(request).unwrap();
    assert!(!root(&mut runtime).contains_tab_key("original"));
    assert!(root(&mut runtime).contains_tab_key("background"));
    assert!(root(&mut runtime).contains_tab_key("new"));
    assert!(
        !root(&mut runtime)
            .all_tabs()
            .iter()
            .any(|tab| tab.instance_id() == original)
    );
}
#[test]
fn dock_detach_same_key_reopen_or_source_rehome_revokes_old_request_without_reinsertion() {
    for rehome in [false, true] {
        let mut runtime = fixture();
        let request = request(&mut runtime);
        let old = request.tab.instance_id();
        let removed = root(&mut runtime)
            .take_tab_by_instance(&request.tab)
            .unwrap();
        let replacement = if rehome {
            removed
        } else {
            PanelTab::new("original", "新实例")
        };
        assert!(root(&mut runtime).attach_tab_relative_to_key(
            replacement,
            "other",
            DockDirection::Center
        ));
        let before = snapshot(&mut runtime);
        assert!(!root(&mut runtime).can_commit_detach_request(&request));
        let request = root(&mut runtime)
            .commit_detach_request(request)
            .unwrap_err();
        root(&mut runtime).cancel_detach_request(*request);
        assert_eq!(snapshot(&mut runtime), before);
        let current = root(&mut runtime)
            .all_tabs()
            .into_iter()
            .find(|tab| tab.key == "original")
            .unwrap();
        assert_eq!(current.instance_id() == old, rehome);
    }
}
#[test]
fn dock_detach_duplicate_pending_requests_can_commit_only_once() {
    let mut runtime = fixture();
    let first = request(&mut runtime);
    let second = request(&mut runtime);
    root(&mut runtime).commit_detach_request(first).unwrap();
    let before = snapshot(&mut runtime);
    let second = root(&mut runtime)
        .commit_detach_request(second)
        .unwrap_err();
    root(&mut runtime).cancel_detach_request(*second);
    assert_eq!(snapshot(&mut runtime), before);
}
#[test]
fn dock_tab_instance_is_stable_for_clones_and_mutations_but_not_reopen_or_restore() {
    let mut tab = PanelTab::new("same", "旧标题");
    let id = tab.instance_id();
    let clone = tab.clone();
    assert_eq!(clone.instance_id(), id);
    let serialized = serde_json::to_value(&tab).unwrap();
    tab.label = "新标题".into();
    tab.icon = Some("codicon:file".into());
    tab.disabled = true;
    assert_eq!(tab.instance_id(), id);
    assert_ne!(PanelTab::new("same", "旧标题").instance_id(), id);
    let restored: PanelTab = serde_json::from_value(serialized.clone()).unwrap();
    assert_ne!(restored.instance_id(), id);
    assert_eq!(serde_json::to_value(restored).unwrap(), serialized);
    assert!(serialized.get("instance_id").is_none());
}
#[test]
fn dock_detach_readonly_drag_receipt_uses_original_current_tab_and_never_enqueues_or_removes() {
    let mut runtime = fixture();
    let tab = root(&mut runtime)
        .all_tabs()
        .into_iter()
        .find(|tab| tab.key == "original")
        .unwrap();
    root(&mut runtime).set_tab_label("original", "最新原标题");
    let before = snapshot(&mut runtime);
    let request = root(&mut runtime)
        .prepare_panel_detach(&tab, Point::new(300., 300.))
        .unwrap();
    assert_eq!(request.tab.label, "最新原标题");
    assert!(root(&mut runtime).take_detach_requests().is_empty());
    assert_eq!(snapshot(&mut runtime), before);
    let removed = root(&mut runtime).take_tab_by_instance(&tab).unwrap();
    assert!(root(&mut runtime).attach_tab_relative_to_key(
        PanelTab::new("original", "重开"),
        "other",
        DockDirection::Center
    ));
    assert!(
        root(&mut runtime)
            .prepare_panel_detach(&removed, Point::new(300., 300.))
            .is_none()
    );
    assert!(!root(&mut runtime).can_commit_detach_request(&request));
}
