use super::*;
use xor_ui::core::DockPanelTab;

#[test]
fn workbench_layout_round_trips_through_json() {
    let source = EditorWorkbench::new(1440.0, 900.0);
    let encoded = serde_json::to_vec(&source.dock_layout_snapshot()).expect("serialize dock tree");
    let restored_root: Option<DockNode> =
        serde_json::from_slice(&encoded).expect("deserialize dock tree");
    let mut target = EditorWorkbench::new(1000.0, 700.0);

    target
        .restore_dock_layout(restored_root.expect("layout root"))
        .expect("valid persisted layout");

    assert_eq!(target.all_panels().len(), source.all_panels().len());
}

#[test]
fn workbench_rejects_corrupted_layout() {
    let mut workbench = EditorWorkbench::new(1000.0, 700.0);
    let invalid = DockNode::Panel {
        id: "panel".to_string(),
        container: crate::core::DockContainerMetadata::default(),
        tabs: vec![DockPanelTab::new("scene", "Scene")],
        active_tab: 4,
    };

    assert!(workbench.restore_dock_layout(invalid).is_err());
}

#[test]
fn old_layouts_gain_icons_without_changing_custom_labels_or_icons() {
    let mut workbench = EditorWorkbench::new(1000.0, 700.0);
    let root = DockNode::Panel {
        id: "legacy".to_string(),
        container: crate::core::DockContainerMetadata::default(),
        active_tab: 0,
        tabs: vec![
            DockPanelTab::new("scene", "我的场景").with_icon("frame"),
            DockPanelTab::new("inspector", "自定义检查器").with_icon("plugin-inspector"),
            DockPanelTab::new("ai_assistant", "我的Chat").with_icon("assistant"),
            DockPanelTab::new("console", "我的终端"),
        ],
    };
    workbench
        .restore_dock_layout_with_policy(root, DockRestorePolicy::Legacy { revision: 2 })
        .unwrap();
    let DockNode::Panel { tabs, .. } = workbench.dock_layout_snapshot().unwrap() else {
        panic!("恢复后应保留面板树")
    };
    assert_eq!(tabs[0].label, "我的场景");
    assert_eq!(
        tabs[0].icon.as_deref(),
        Some(crate::SemanticIcon::Scene.key())
    );
    assert_eq!(tabs[1].icon.as_deref(), Some("plugin-inspector"));
    assert_eq!(
        tabs[2].icon.as_deref(),
        Some(crate::SemanticIcon::Chat.key())
    );
    assert_eq!(tabs[2].label, "我的Chat");
    assert_eq!(
        tabs[3].icon.as_deref(),
        Some(crate::SemanticIcon::Console.key())
    );
    assert_eq!(tabs[3].label, "我的终端");
}
