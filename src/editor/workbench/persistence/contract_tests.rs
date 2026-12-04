//! 显式/旧式纯恢复、跨窗口唯一性及不修改原作者的失败合同。
use super::*;
use workspace::{containers::metadata, view_regions::ViewRegion};
fn old_panel(id: &str, key: &str) -> DockNode {
    DockNode::new_panel(id.into(), DockPanelTab::new(key, key))
}
fn old_default() -> DockNode {
    DockNode::new_split(
        "root".into(),
        crate::SplitDirection::Horizontal,
        0.8,
        DockNode::new_split(
            "left_right".into(),
            crate::SplitDirection::Horizontal,
            0.25,
            old_panel("hierarchy", "any-page-left"),
            DockNode::new_split(
                "center".into(),
                crate::SplitDirection::Vertical,
                0.7,
                old_panel("scene", "any-page-editor"),
                old_panel("console", "any-page-bottom"),
            ),
        ),
        old_panel("inspector", "any-page-right"),
    )
}
#[test]
fn dock_regions_legacy_uses_original_container_skeleton_and_v3_is_idempotent() {
    let prepared = EditorWorkbench::prepare_dock_layout(
        old_default(),
        DockRestorePolicy::Legacy { revision: 2 },
    )
    .unwrap();
    assert!(prepared.diagnostics.is_empty());
    for (id, region) in [
        ("hierarchy", ViewRegion::PrimarySidebar),
        ("scene", ViewRegion::Editor),
        ("console", ViewRegion::Panel),
        ("inspector", ViewRegion::SecondarySidebar),
    ] {
        assert_eq!(
            prepared
                .root
                .find_node(id)
                .unwrap()
                .panel_ref()
                .unwrap()
                .container
                .role
                .as_deref(),
            Some(region.role())
        );
    }
    let json = serde_json::to_value(&prepared.root).unwrap();
    let explicit =
        EditorWorkbench::prepare_dock_layout(prepared.root, DockRestorePolicy::ExplicitRegions)
            .unwrap();
    assert!(explicit.diagnostics.is_empty());
    assert!(explicit.node_redirects.is_empty());
    assert_eq!(serde_json::to_value(explicit.root).unwrap(), json);
}
#[test]
fn dock_regions_unknown_legacy_preserves_all_tabs_ratios_and_marks_unassigned() {
    let root = DockNode::new_split(
        "custom".into(),
        crate::SplitDirection::Horizontal,
        0.37,
        old_panel("generated-one", "chat:one"),
        old_panel("generated-two", "unrecognized-resource"),
    );
    let prepared =
        EditorWorkbench::prepare_dock_layout(root, DockRestorePolicy::Legacy { revision: 2 })
            .unwrap();
    assert_eq!(prepared.diagnostics.len(), 2);
    let DockNode::Split {
        ratio,
        first,
        second,
        ..
    } = prepared.root
    else {
        panic!("未知树不能被重建");
    };
    assert_eq!(ratio, 0.37);
    assert_eq!(first.panel_ref().unwrap().tabs[0].key, "chat:one");
    assert_eq!(
        second.panel_ref().unwrap().tabs[0].key,
        "unrecognized-resource"
    );
    assert_eq!(
        first.panel_ref().unwrap().container.role.as_deref(),
        Some(ViewRegion::Unassigned.role())
    );
}
#[test]
fn dock_regions_explicit_metadata_wins_and_explicit_install_error_is_before_mutation() {
    let mut workbench = EditorWorkbench::new(1200., 800.);
    let before = serde_json::to_value(workbench.dock_layout_snapshot()).unwrap();
    let input = workbench.read_state(|s| s.ai_input.id());
    assert!(workbench.restore_dock_layout(old_default()).is_err());
    assert_eq!(
        serde_json::to_value(workbench.dock_layout_snapshot()).unwrap(),
        before
    );
    assert_eq!(workbench.read_state(|s| s.ai_input.id()), input);
    let mut root = old_default();
    if let Some(DockNode::Panel { container, .. }) = root.find_node_mut("hierarchy") {
        *container = metadata(ViewRegion::Panel);
    }
    let prepared =
        EditorWorkbench::prepare_dock_layout(root, DockRestorePolicy::Legacy { revision: 2 })
            .unwrap();
    assert_eq!(
        prepared
            .root
            .find_node("hierarchy")
            .unwrap()
            .panel_ref()
            .unwrap()
            .container
            .role
            .as_deref(),
        Some(ViewRegion::Panel.role())
    );
}
#[test]
fn dock_regions_cross_window_duplicate_tab_and_malformed_empty_are_rejected_purely() {
    let root = EditorWorkbench::prepare_dock_layout(
        old_panel("scene", "same"),
        DockRestorePolicy::Legacy { revision: 2 },
    )
    .unwrap()
    .root;
    let other = root.clone();
    assert!(EditorWorkbench::validate_dock_layouts([&root, &other]).is_err());
    let empty = DockNode::Panel {
        id: "empty".into(),
        tabs: vec![],
        active_tab: 1,
        container: metadata(ViewRegion::Editor),
    };
    assert!(EditorWorkbench::validate_dock_layouts([&empty]).is_err());
    let empty = DockNode::Panel {
        id: "empty".into(),
        tabs: vec![],
        active_tab: 0,
        container: metadata(ViewRegion::Editor),
    };
    assert!(EditorWorkbench::validate_dock_layouts([&empty]).is_ok());
}
#[test]
fn dock_regions_batch_return_failure_keeps_original_main_and_both_pending_sources() {
    let mut workbench = EditorWorkbench::new(1200., 800.);
    let before = serde_json::to_value(workbench.dock_layout_snapshot()).unwrap();
    let unknown = crate::DockContainerMetadata {
        role: Some("plugin.missing-slot".into()),
        empty: crate::DockEmptyBehavior::Remove,
    };
    let result = workbench.reattach_panels_in_containers(vec![
        (
            DockPanelTab::new("first", "first"),
            metadata(ViewRegion::Editor),
        ),
        (DockPanelTab::new("second", "second"), unknown),
    ]);
    assert!(result.is_err());
    assert_eq!(
        serde_json::to_value(workbench.dock_layout_snapshot()).unwrap(),
        before
    );
    assert!(!workbench.dock_layout.contains_tab_key("first"));
}
#[test]
fn dock_regions_reset_receipt_only_follows_explicit_ui_action() {
    let mut workbench = EditorWorkbench::new(1200., 800.);
    assert!(!workbench.take_dock_layout_reset_requested());
    workbench.reset_dock_layout();
    assert!(!workbench.take_dock_layout_reset_requested());
    workbench.apply_ui_command(&EditorWorkbenchCommand::new("window/reset_layout"));
    assert!(workbench.take_dock_layout_reset_requested());
    assert!(!workbench.take_dock_layout_reset_requested());
}
#[test]
fn dock_regions_host_preparation_uses_original_terminal_alias_before_cross_root_validation() {
    let workbench = EditorWorkbench::new_with_profile(
        1200.,
        800.,
        EditorWorkbenchProfile {
            terminal_enabled: true,
            ..Default::default()
        },
    );
    let id = workbench.read_state(|s| s.terminal.id());
    let original = serde_json::to_value(workbench.dock_layout_snapshot()).unwrap();
    let main = workbench
        .prepare_dock_layout_for_host(
            old_panel("scene", "console"),
            DockRestorePolicy::Legacy { revision: 2 },
        )
        .unwrap();
    let floating = workbench
        .prepare_dock_layout_for_host(
            old_panel("detached:terminal", "terminal"),
            DockRestorePolicy::Legacy { revision: 2 },
        )
        .unwrap();
    assert!(EditorWorkbench::validate_dock_layouts([&main.root, &floating.root]).is_err());
    assert_eq!(workbench.read_state(|s| s.terminal.id()), id);
    assert_eq!(
        serde_json::to_value(workbench.dock_layout_snapshot()).unwrap(),
        original
    );
}
