//! 宿主命令资格在菜单、普通工具与插件工具间一致，缓存随资格失效。

use super::super::super::*;
use crate::EventCtx;

#[test]
fn plugin_tool_availability_disables_real_hits_then_reenables_without_moving_rects() {
    let profile = EditorWorkbenchProfile {
        grouped_toolbar: true,
        sidebar_toolbar_keys: &["select"],
        ..Default::default()
    };
    let mut workbench = EditorWorkbench::new_with_profile(1280.0, 800.0, profile);
    let mode = SceneEditModeId::new("plugin.tool-mode");
    workbench.register_scene_edit_mode(
        SceneEditModeDescriptor::new(mode.clone(), "插件工具", crate::SemanticIcon::Inspector)
            .tools([SceneEditToolDescriptor::new(
                "commit",
                "完成",
                "plugin/apply",
                crate::SemanticIcon::Save,
            )]),
    );
    assert!(workbench.enter_scene_edit_mode(mode));
    workbench.update_transform(&Transform2D::identity());
    let state = |disabled| {
        vec![EditorMenuItemState {
            command: "plugin/apply".into(),
            disabled,
            checked: false,
        }]
    };
    workbench.set_menu_item_states(state(true));
    workbench.synchronize_toolbar_model();
    let rect = workbench
        .toolbar_item_rect("edit_tool/commit|plugin/apply")
        .unwrap();
    let point = Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
    Component::handle_event(
        &mut workbench,
        &mut EventCtx::default(),
        &UiEvent::pointer_click(point),
    );
    assert!(
        workbench.take_host_commands().is_empty(),
        "禁用工具不能仅换灰色仍执行"
    );
    let local = workbench
        .sidebar_toolbar
        .item_rect("edit_tool/commit|plugin/apply")
        .unwrap();
    let (x, y) = workbench
        .sidebar_toolbar
        .transform
        .local_to_world(local.x + 4.0, local.y + 4.0);
    let sidebar_point = Point::new(x, y);
    workbench.dispatch_toolbar_event(
        &mut EventCtx::default(),
        &UiEvent::pointer_click(sidebar_point),
    );
    assert!(
        workbench.take_host_commands().is_empty(),
        "同一资格必须阻止侧边插件工具执行"
    );
    let count = workbench.toolbar_model_rebuilds;
    assert!(!workbench.set_menu_item_states(state(true)));
    workbench.synchronize_toolbar_model();
    assert_eq!(workbench.toolbar_model_rebuilds, count);
    assert!(workbench.set_menu_item_states(state(false)));
    workbench.synchronize_toolbar_model();
    assert_eq!(
        workbench.toolbar_item_rect("edit_tool/commit|plugin/apply"),
        Some(rect)
    );
    workbench.dispatch_toolbar_event(
        &mut EventCtx::default(),
        &UiEvent::pointer_click(sidebar_point),
    );
    assert_eq!(
        workbench.take_host_commands().len(),
        1,
        "重新启用侧边插件工具应只派发一次原命令"
    );
    Component::handle_event(
        &mut workbench,
        &mut EventCtx::default(),
        &UiEvent::pointer_click(point),
    );
    assert_eq!(
        workbench.take_host_commands(),
        vec![EditorWorkbenchCommand::new("plugin/apply")]
    );
}
