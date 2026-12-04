//! 数据层最小候选的原所有者合同，不冒充工作台/浮窗验收。
use super::*;

fn meta(role: &str, empty: DockEmptyBehavior) -> DockContainerMetadata {
    DockContainerMetadata {
        role: Some(role.into()),
        empty,
    }
}
fn panel(id: &str, key: &str, empty: DockEmptyBehavior) -> DockNode {
    DockNode::Panel {
        id: id.into(),
        tabs: vec![PanelTab::new(key, key)],
        active_tab: 0,
        container: meta("plugin.example.container", empty),
    }
}

#[test]
fn dock_container_legacy_default_and_unknown_plugin_role_round_trip() {
    let generic = DockNode::new_panel("generic".into(), PanelTab::new("file", "文件"));
    let mut value = serde_json::to_value(&generic).unwrap();
    value["Panel"].as_object_mut().unwrap().remove("container");
    let restored: DockNode = serde_json::from_value(value).unwrap();
    assert_eq!(
        restored.panel_ref().unwrap().container,
        &DockContainerMetadata::default()
    );
    let source = panel("side", "arbitrary", DockEmptyBehavior::KeepHidden);
    let restored: DockNode =
        serde_json::from_str(&serde_json::to_string(&source).unwrap()).unwrap();
    assert_eq!(
        source.panel_ref().unwrap().container,
        restored.panel_ref().unwrap().container
    );
    assert!(restored.panel_ref().unwrap().container.validate().is_ok());
}

#[test]
fn dock_container_bounded_role_does_not_interpret_domain_names() {
    for role in ["plugin:test/part-1", &"a".repeat(128)] {
        assert!(meta(role, DockEmptyBehavior::Remove).validate().is_ok());
    }
    for role in ["", " role", "role ", "a\nb", "未知", &"a".repeat(129)] {
        assert!(meta(role, DockEmptyBehavior::Remove).validate().is_err());
    }
    assert!(DockContainerMetadata::default().validate().is_ok());
}

#[test]
fn dock_container_generic_remove_and_split_destination_contracts_stay_distinct() {
    let mut generic = DockLayout::new(Rect::new(0., 0., 800., 500.)).with_root(
        DockNode::new_panel("old".into(), PanelTab::new("file", "file")),
    );
    assert!(generic.close_tab_by_key("file"));
    assert!(generic.root.is_none());
    let mut dock = DockLayout::new(Rect::new(0., 0., 800., 500.)).with_root(panel(
        "editor",
        "file",
        DockEmptyBehavior::KeepVisible,
    ));
    assert!(dock.attach_tab_relative_to_key(
        PanelTab::new("other", "other"),
        "file",
        DockDirection::Right
    ));
    let original = dock
        .root
        .as_ref()
        .unwrap()
        .find_node("editor")
        .unwrap()
        .panel_ref()
        .unwrap();
    let split = dock
        .root
        .as_ref()
        .unwrap()
        .find_node("other")
        .unwrap()
        .panel_ref()
        .unwrap();
    assert_eq!(original.container.empty, DockEmptyBehavior::KeepVisible);
    assert_eq!(split.container.role, original.container.role);
    assert_eq!(split.container.empty, DockEmptyBehavior::Remove);
}

#[test]
fn dock_container_empty_hidden_maximized_group_does_not_blank_the_remaining_tree() {
    let mut dock = DockLayout::new(Rect::new(0., 0., 800., 500.)).with_root(DockNode::new_split(
        "root".into(),
        SplitDirection::Horizontal,
        0.25,
        panel("side", "side-tab", DockEmptyBehavior::KeepHidden),
        panel("editor", "file", DockEmptyBehavior::KeepVisible),
    ));
    dock.layout();
    assert!(dock.set_maximized_panel(Some("side")));
    assert!(dock.close_tab_by_key("side-tab"));
    assert_eq!(dock.maximized_panel(), None);
    assert_eq!(dock.panel_rect("editor").unwrap().width, 800.);
    assert!(dock.panel_rect("side").is_none());
    assert!(!dock.set_maximized_panel(Some("side")));
    assert_eq!(dock.split_ratio("root"), Some(0.25));
}
