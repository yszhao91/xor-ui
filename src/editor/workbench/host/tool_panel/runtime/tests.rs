//! 延迟注册不能改变默认分区、活动页或丢失工具模型。
use super::*;
use crate::{Component, Transform2D};

#[test]
fn deferred_panel_is_discoverable_without_stealing_sidebar_and_reopens_same_model() {
    let mut workbench = EditorWorkbench::new_with_profile(
        1440.0,
        900.0,
        crate::EditorWorkbenchProfile {
            compact_shell: true,
            sidebar_panel_keys: &["hierarchy", "project"],
            layout: crate::EditorWorkbenchLayoutProfile {
                sidebar_function_tabs: true,
                start_bottom_panel_open: false,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    workbench.layout();
    let before = serde_json::to_string(&workbench.dock_layout_snapshot()).unwrap();
    assert!(workbench.register_tool_panel_deferred(
        EditorPanelDescriptor {
            id: "diagnostics.test".into(),
            label: "诊断预算".into(),
            category: "diagnostics".into(),
            allow_close: true,
            allow_detach: false,
        },
        "scene",
        DockDirection::Bottom
    ));
    assert_eq!(
        before,
        serde_json::to_string(&workbench.dock_layout_snapshot()).unwrap()
    );
    let mut model = EditorToolPanelModel::new("diagnostics.test", "诊断预算");
    model.summary = "权威快照".into();
    assert!(workbench.set_tool_panel_model(model.clone()));
    workbench.synchronize_menu_model();
    assert!(
        workbench
            .editor_menu_items()
            .iter()
            .flat_map(|item| &item.children)
            .any(|item| item.key == "window/show/diagnostics.test")
    );
    assert!(workbench.show_panel_raw("diagnostics.test"));
    workbench.layout();
    workbench.update_transform(&Transform2D::identity());
    let bounds = workbench
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(key, _)| key == "diagnostics.test")
        .unwrap()
        .1;
    assert!(bounds.width > 600.0, "诊断表应进入宽底部区域");
    assert!(
        !workbench
            .sidebar_tabs_keys
            .iter()
            .any(|key| key == "diagnostics.test")
    );
    assert!(!workbench.is_host_panel("diagnostics.test"));
    assert!(workbench.is_tool_panel("diagnostics.test"));
    let id = workbench
        .dock_layout
        .panel_for_tab("diagnostics.test")
        .unwrap();
    let mut ctx = crate::EventCtx::default();
    assert!(workbench.apply_region_command(&mut ctx, "window/toggle_panel"));
    assert!(!workbench.dock_layout.is_panel_visible(&id));
    assert!(workbench.apply_region_command(&mut ctx, "window/toggle_panel"));
    assert!(workbench.show_panel_raw("console"));
    assert_eq!(
        workbench.dock_layout.panel_for_tab("console"),
        Some(id.clone())
    );
    assert!(workbench.apply_region_command(&mut ctx, "window/maximize_panel"));
    assert_eq!(workbench.dock_layout.maximized_panel(), Some(id.as_str()));
    let author_before = workbench.read_state(|state| {
        let session = &state.tool_panel_sessions["diagnostics.test"];
        (session.model.clone(), session.scroll_y)
    });
    workbench.reset_dock_layout();
    assert!(!workbench.dock_layout.contains_tab_key("diagnostics.test"));
    assert_eq!(
        workbench.read_state(|state| {
            let session = &state.tool_panel_sessions["diagnostics.test"];
            (session.model.clone(), session.scroll_y)
        }),
        author_before,
        "重置只关闭延迟面板视图，不丢原作者模型"
    );
    assert!(workbench.dock_layout.maximized_panel().is_none());
    assert!(workbench.show_panel_raw("diagnostics.test"));
    assert!(
        !workbench.set_tool_panel_model(model),
        "重新打开仍复用同一模型"
    );
}
