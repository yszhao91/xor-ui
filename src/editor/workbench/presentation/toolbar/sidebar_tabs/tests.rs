//! 原面板身份、左侧内容切换和浮动窗口生命周期。
use super::*;
use crate::SemanticIcon;
use crate::core::UiRuntime;
fn profile() -> EditorWorkbenchProfile {
    EditorWorkbenchProfile {
        sidebar_panel_keys: &["hierarchy", "tools", "project", "ai_assistant", "console"],
        tool_shelf_menu_keys: &["scene"],
        grouped_toolbar: true,
        show_edit_mode_stack: true,
        layout: EditorWorkbenchLayoutProfile {
            show_tool_shelf: true,
            sidebar_function_tabs: true,
            start_bottom_panel_open: false,
            hierarchy_min_width: 304.0,
            hierarchy_max_width: 344.0,
            hierarchy_max_ratio: 0.36,
            ..Default::default()
        },
        ..Default::default()
    }
}

#[test]
fn builtin_sidebar_icons_match_the_feature_instead_of_a_generic_tool_glyph() {
    for (key, expected) in [
        ("explorer", SemanticIcon::Explorer),
        ("source_control", SemanticIcon::SourceControl),
        ("hierarchy", SemanticIcon::Hierarchy),
        ("scene", SemanticIcon::Scene),
        ("tools", SemanticIcon::Tools),
        ("project", SemanticIcon::ResourceLibrary),
        ("console", SemanticIcon::Console),
        ("output_log", SemanticIcon::OutputLog),
        ("ai_assistant", SemanticIcon::Chat),
        ("inspector", SemanticIcon::Inspector),
    ] {
        assert_eq!(
            EditorWorkbench::dock_panel_icon(key),
            Some(expected),
            "{key}"
        );
    }
}
#[test]
fn left_rail_switches_original_left_panel_and_keeps_right_inspector() {
    let mut workbench = EditorWorkbench::new_with_profile(1440.0, 900.0, profile());
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let tools = workbench
        .sidebar_tabs
        .item_rect("sidebar/panel/tools")
        .unwrap();
    assert!(tools.right() <= 60.0);
    let point = Point::new(tools.x + 20.0, tools.y + 20.0);
    let mut runtime = UiRuntime::new(workbench);
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        runtime.dispatch_event(&event);
    }
    let wb = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    let panels = wb.dock_layout.get_active_panel_rects();
    let tools = panels.iter().find(|(key, _)| key == "tools").unwrap().1;
    let inspector = panels
        .iter()
        .find(|(key, _)| key == "ai_assistant")
        .unwrap()
        .1;
    assert_eq!(tools.x, 60.0);
    assert!(inspector.x > tools.right());
    assert!(tools.width >= 304.0);
    assert!(wb.take_host_commands().is_empty());
    assert_eq!(
        wb.all_panels()
            .iter()
            .filter(|tab| tab.key == "tools")
            .count(),
        1
    );
}
#[test]
fn detached_sidebar_tab_cannot_be_recreated_and_reattach_restores_identity() {
    let mut wb = EditorWorkbench::new_with_profile(1440.0, 900.0, profile());
    let tools = wb.take_panel("tools").unwrap();
    assert!(!wb.activate_sidebar_panel("tools"));
    wb.reset_dock_layout();
    assert!(!wb.all_panels().iter().any(|tab| tab.key == "tools"));
    assert!(wb.reattach_panel(tools));
    assert!(wb.activate_sidebar_panel("tools"));
    assert_eq!(
        wb.all_panels()
            .iter()
            .filter(|tab| tab.key == "tools")
            .count(),
        1
    );
}
#[test]
fn sidebar_switch_keeps_ai_draft_and_tools_source_and_layout_round_trip() {
    let mut wb = EditorWorkbench::new_with_profile(1440.0, 900.0, profile());
    wb.with_state(|state| state.ai_input.set_value("保留输入草稿"));
    wb.activate_sidebar_panel("ai_assistant");
    wb.activate_sidebar_panel("tools");
    assert_eq!(
        wb.read_state(|state| state.ai_input.value().to_string()),
        "保留输入草稿"
    );
    let root = wb.dock_layout_snapshot().unwrap();
    wb.restore_dock_layout(root).unwrap();
    assert_eq!(
        wb.dock_layout
            .panel_tab_keys("hierarchy")
            .unwrap()
            .iter()
            .filter(|key| *key == "tools")
            .count(),
        1
    );
}

#[test]
fn workbench_routes_wheel_to_overflowing_plugin_navigation() {
    let mut wb = EditorWorkbench::new_with_profile(1440.0, 900.0, profile());
    for index in 0..25 {
        wb.dock_layout
            .attach_tab_to_first_panel(EditorWorkbench::dock_panel_tab(
                &format!("plugin/{index}"),
                &format!("扩展 {index}"),
                "",
            ));
    }
    wb.update_transform(&Transform2D::identity());
    wb.layout();
    let before = wb
        .sidebar_tabs
        .item_rect("sidebar/panel/plugin/15")
        .unwrap();
    let mut runtime = UiRuntime::new(wb);
    runtime.dispatch_event(&UiEvent::Wheel(crate::core::WheelEvent {
        modifiers: Default::default(),
        position: Point::new(25.0, before.y.min(250.0)),
        delta_x: 0.0,
        delta_y: -5.0,
        wheel_type: crate::core::WheelType::Line,
    }));
    let wb = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    let after = wb
        .sidebar_tabs
        .item_rect("sidebar/panel/plugin/15")
        .unwrap();
    assert!(after.y < before.y);
    assert!(wb.take_host_commands().is_empty());
}

#[path = "catalog_projection.rs"]
mod catalog_projection;
