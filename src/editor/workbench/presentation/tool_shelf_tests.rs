//! 原 Dock、宿主命令和模式资格的产品工具库消费者验收。
use super::super::*;
use crate::core::UiRuntime;

fn menus() -> Vec<MenuItem> {
    vec![
        MenuItem::new("create", "创建").children(vec![
            MenuItem::new("cube", "立方体").icon(crate::SemanticIcon::Mesh),
        ]),
        MenuItem::new("modify", "修改").children(vec![
            MenuItem::new("scale", "缩放").icon(crate::SemanticIcon::Scale),
        ]),
    ]
}
fn profile() -> EditorWorkbenchProfile {
    EditorWorkbenchProfile {
        menu_factory: Some(menus),
        tool_shelf_menu_keys: &["create", "modify"],
        grouped_toolbar: true,
        show_edit_mode_stack: true,
        layout: EditorWorkbenchLayoutProfile {
            show_tool_shelf: true,
            ..Default::default()
        },
        ..Default::default()
    }
}
#[test]
fn right_tabs_keep_original_identity_and_tools_return_after_detach() {
    let mut workbench = EditorWorkbench::new_with_profile(1440.0, 900.0, profile());
    assert_eq!(
        workbench.dock_layout.panel_tab_keys("inspector").unwrap(),
        ["inspector", "tools", "ai_assistant"]
    );
    assert!(workbench.activate_panel_tab("tools"));
    let tools = workbench.take_panel("tools").unwrap();
    let detached = workbench.detached_from(tools.clone(), 400.0, 600.0);
    assert!(Arc::ptr_eq(&workbench.state, &detached.state));
    workbench.apply_workspace_command("window/workspace/scene");
    assert!(!workbench.dock_layout.contains_tab_key("tools"));
    assert!(workbench.reattach_panel(tools));
    assert_eq!(
        workbench.dock_layout.panel_tab_keys("inspector").unwrap(),
        ["inspector", "ai_assistant", "tools"]
    );
}
#[test]
fn ribbon_category_switch_is_ui_only_and_command_uses_original_host_queue_once() {
    let mut workbench = EditorWorkbench::new_with_profile(1440.0, 900.0, profile());
    workbench.update_transform(&Transform2D::identity());
    let rect = workbench
        .toolbar_item_rect("ribbon/category/modify")
        .unwrap();
    let point = Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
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
    assert_eq!(
        wb.read_state(|state| state.ribbon_category.clone()),
        "modify"
    );
    assert!(wb.take_host_commands().is_empty());
    let rect = wb.toolbar_item_rect("ribbon/command/modify/scale").unwrap();
    let point = Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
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
    let commands = wb.take_host_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].key, "modify/scale");
}
#[test]
fn host_disabled_projection_and_new_plugin_tool_reach_shared_catalog() {
    let mut workbench = EditorWorkbench::new_with_profile(1440.0, 900.0, profile());
    workbench.set_menu_item_states(vec![EditorMenuItemState {
        command: "modify/scale".into(),
        disabled: true,
        checked: false,
    }]);
    workbench.synchronize_toolbar_model();
    assert!(workbench.read_state(|state| {
        state
            .command_shelf
            .items()
            .iter()
            .find(|item| item.action_id == "modify/scale")
            .unwrap()
            .disabled
    }));
    workbench.register_scene_edit_mode(
        SceneEditModeDescriptor::new(
            SceneEditModeId::new("object"),
            "自定义工作区",
            crate::SemanticIcon::Pointer,
        )
        .tools([SceneEditToolDescriptor::new(
            "new",
            "新增工具",
            "plugin/new",
            crate::SemanticIcon::Plus,
        )
        .group("扩展工具")]),
    );
    workbench.synchronize_toolbar_model();
    assert!(workbench.read_state(|state| {
        state
            .command_shelf
            .items()
            .iter()
            .any(|item| item.action_id.ends_with("|plugin/new"))
    }));
}

#[test]
fn tools_search_enter_executes_original_command_and_tab_switch_releases_search_focus() {
    let mut workbench = EditorWorkbench::new_with_profile(1440.0, 900.0, profile());
    workbench.activate_panel_tab("tools");
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let rect = workbench.tool_shelf_rect().unwrap();
    let mut runtime = UiRuntime::new(workbench);
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        rect.x + 80.0,
        rect.y + 65.0,
    )));
    runtime.dispatch_event(&UiEvent::Text(crate::core::TextEvent::new("modify/scale")));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    let wb = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    let commands = wb.take_host_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].key, "modify/scale");
    wb.activate_panel_tab("inspector");
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    let wb = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    assert!(wb.take_host_commands().is_empty());
}

#[test]
fn ribbon_categories_remain_discoverable_when_removed_from_global_menu_bar() {
    let mut profile = profile();
    profile.menu_bar_keys = &["create"];
    let mut workbench = EditorWorkbench::new_with_profile(1440.0, 900.0, profile);
    assert_eq!(
        workbench
            .menu
            .items
            .iter()
            .map(|menu| menu.key.as_str())
            .collect::<Vec<_>>(),
        ["create"]
    );
    assert!(workbench.read_state(|state| {
        state
            .command_shelf
            .items()
            .iter()
            .any(|item| item.action_id == "modify/scale")
    }));
    assert!(
        workbench
            .toolbar
            .items
            .iter()
            .any(|item| item.key == "ribbon/category/modify")
    );
    workbench.with_state(|state| {
        state
            .scene_documents
            .recent_paths
            .push("new-project".into())
    });
    workbench.synchronize_menu_model();
    assert_eq!(workbench.menu.items.len(), 1);
}
