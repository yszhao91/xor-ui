//! 经原拖动/跨窗/恢复入口验证侧栏只有一个视图容器，编辑器和终端可继续分组。
use super::*;
fn ready() -> EditorWorkbench {
    let profile = EditorWorkbenchProfile {
        compact_shell: true,
        sidebar_panel_keys: &["hierarchy", "tools", "project", "ai_assistant"],
        layout: EditorWorkbenchLayoutProfile {
            sidebar_function_tabs: true,
            show_tool_shelf: true,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut workbench = EditorWorkbench::new_with_profile(1440., 900., profile);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    workbench
}

#[test]
fn sidebar_drop_body_border_and_activity_bar_all_merge_the_original_ai_tab() {
    for offset in [-24., 1., 100.] {
        let mut w = ready();
        let target = w.dock_layout.panel_for_tab("hierarchy").unwrap();
        let bounds = w.dock_layout.panel_rect(&target).unwrap();
        let source = w.dock_layout.panel_for_tab("ai_assistant").unwrap();
        let index = w
            .dock_layout
            .panel_tab_keys(&source)
            .unwrap()
            .iter()
            .position(|key| key == "ai_assistant")
            .unwrap();
        let p = Point::new(bounds.x + offset, bounds.y + bounds.height * 0.5);
        w.dock_layout.start_drag(source, index, p);
        w.dock_layout.update_drag(p);
        assert_eq!(w.dock_layout.highlighted_drop_zone_count(), 1);
        w.dock_layout.end_drag();
        assert_eq!(w.dock_layout.panel_for_tab("ai_assistant"), Some(target));
        assert_eq!(
            w.all_panels()
                .iter()
                .filter(|tab| tab.key == "ai_assistant")
                .count(),
            1
        );
    }
}

#[test]
fn external_and_relative_insertions_use_same_sidebar_merge_policy() {
    let mut w = ready();
    let target = w.dock_layout.panel_for_tab("hierarchy").unwrap();
    let bounds = w.dock_layout.panel_rect(&target).unwrap();
    let tab = w.take_panel("ai_assistant").unwrap();
    assert!(w.dock_external_panel(tab, Point::new(bounds.x + 1., bounds.y + 150.)));
    assert_eq!(
        w.dock_layout.panel_for_tab("ai_assistant"),
        Some(target.clone())
    );
    let tab = w.dock_layout.take_tab_by_key("ai_assistant").unwrap();
    w.dock_layout
        .attach_tab_relative_to_key(tab, "hierarchy", crate::DockDirection::Right);
    assert_eq!(w.dock_layout.panel_for_tab("ai_assistant"), Some(target));
}

#[test]
fn restore_repairs_horizontal_sidebar_without_resetting_document_or_terminal_groups() {
    use crate::core::SplitDirection::{Horizontal, Vertical};
    let mut w = ready();
    let panel = |id: &str, key: &str| DockNode::new_panel(id.into(), DockPanelTab::new(key, key));
    let side = DockNode::new_split(
        "bad-side".into(),
        Horizontal,
        0.5,
        panel("hierarchy", "hierarchy"),
        panel("tools", "tools"),
    );
    let editors = DockNode::new_split(
        "editor-groups".into(),
        Horizontal,
        0.65,
        panel("scene", "scene"),
        panel("notes", "text:notes.md"),
    );
    let terminals = DockNode::new_split(
        "terminal-groups".into(),
        Horizontal,
        0.4,
        panel("console", "console"),
        panel("logs", "output_log"),
    );
    let center = DockNode::new_split("center".into(), Vertical, 0.72, editors, terminals);
    let root = DockNode::new_split("left_right".into(), Horizontal, 0.25, side, center);
    w.restore_dock_layout_with_policy(root, DockRestorePolicy::Legacy { revision: 2 })
        .unwrap();
    assert_eq!(
        w.dock_layout.panel_for_tab("hierarchy"),
        w.dock_layout.panel_for_tab("tools")
    );
    for (id, ratio) in [
        ("left_right", 0.25),
        ("editor-groups", 0.65),
        ("terminal-groups", 0.4),
        ("center", 0.72),
    ] {
        assert_eq!(w.dock_layout.split_ratio(id), Some(ratio));
    }
    assert_eq!(w.all_panels().len(), 6);
    let saved = w.dock_layout_snapshot().unwrap();
    w.restore_dock_layout(saved.clone()).unwrap();
    assert_eq!(
        serde_json::to_value(w.dock_layout_snapshot().unwrap()).unwrap(),
        serde_json::to_value(saved).unwrap()
    );
}
