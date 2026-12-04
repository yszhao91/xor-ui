//! 宿主创建命令的空配置、菜单与右键子对象行为合同。

use super::*;
use xor_ui::core::{EventCtx, KeyCode, PointerButton, PointerPhase};
use xor_ui::general::ContextMenuItem;

fn creation_workbench(command: &'static str) -> EditorWorkbench {
    let profile = EditorWorkbenchProfile {
        interaction: EditorWorkbenchInteractionProfile {
            create_object_command: command,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut workbench = EditorWorkbench::new_with_profile(980.0, 640.0, profile);
    assert!(
        workbench.replace_scene_model(
            EditorSceneModel::new(
                vec![
                    EditorEntity::new("parent", "父对象"),
                    EditorEntity::new("other", "另一个对象")
                ],
                vec![],
            )
            .selected(["other"]),
        )
    );
    assert!(workbench.set_object_catalog(EditorObjectCatalog {
        revision: 1,
        items: vec![EditorCatalogItem::new("host.template", "宿主模板", "测试")],
    }));
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    workbench
}

/// 经过真实右键目标解析和菜单命中，使确认载荷使用被右键选中的父对象。
fn click_parent_context_command(
    workbench: &mut EditorWorkbench,
    ctx: &mut EventCtx,
    command: &str,
) {
    workbench.set_context_menu_items(
        EditorContextArea::Hierarchy,
        vec![ContextMenuItem::new(command, "宿主操作")],
    );
    let panel = workbench.dock_layout.panel_rect("hierarchy").unwrap();
    let content = EditorWorkbench::dock_content_rect(panel);
    let tree =
        workbench.read_state(|state| EditorWorkbench::hierarchy_tree_for_state(content, state));
    let row = tree.row_rect_for_key("parent").unwrap();
    let anchor = Point::new(row.x + 12.0, row.y + row.height * 0.5);
    assert_eq!(
        workbench.dispatch_context_menu_event(
            ctx,
            &UiEvent::pointer(anchor, PointerButton::Right, PointerPhase::Click),
        ),
        EventPropagation::Stop,
    );
    assert!(workbench.context_menu.is_open());
    assert_eq!(workbench.selected_entity_id(), "parent");
    assert_eq!(
        workbench.dispatch_context_menu_event(
            ctx,
            &UiEvent::pointer_click(Point::new(anchor.x + 12.0, anchor.y + 18.0)),
        ),
        EventPropagation::Stop,
    );
    assert!(!workbench.context_menu.is_open());
}

#[test]
fn object_creation_empty_profile_never_opens_picker_or_emits_empty_command() {
    let mut workbench = creation_workbench("");
    let mut ctx = EventCtx::default();
    workbench.open_object_picker(&mut ctx);
    assert!(!workbench.picker.is_open());
    for key in ["game_object/create", "modeling_object/create", "_child"] {
        workbench.apply_menu_result(&mut ctx, Some(key.to_string()), None);
        assert!(!workbench.picker.is_open());
        let commands = workbench.take_host_commands();
        assert_eq!(commands.len(), 1);
        assert_eq!(commands[0].key, key);
    }
    assert_eq!(
        workbench.dispatch_picker_event(&mut ctx, &UiEvent::key_down(KeyCode::Enter)),
        EventPropagation::Continue,
    );
    assert!(workbench.take_host_commands().is_empty());
}

#[test]
fn object_creation_menu_uses_exact_generic_host_command_and_child_alias() {
    for key in ["building/create", "building/create_child"] {
        let mut workbench = creation_workbench("building/create");
        let mut ctx = EventCtx::default();
        workbench.apply_menu_result(&mut ctx, Some(key.to_string()), None);
        assert!(workbench.picker.is_open());
        assert!(workbench.take_host_commands().is_empty());
        assert_eq!(
            workbench.dispatch_picker_event(&mut ctx, &UiEvent::key_down(KeyCode::Enter)),
            EventPropagation::Stop,
        );
        assert!(!workbench.picker.is_open());
        let commands = workbench.take_host_commands();
        assert_eq!(commands.len(), 1);
        assert_eq!(commands[0].key, "building/create");
        let payload: serde_json::Value =
            serde_json::from_str(commands[0].payload.as_deref().unwrap()).unwrap();
        assert_eq!(payload["template_id"], "host.template");
        assert_eq!(payload["parent_id"], "other");
    }
}

#[test]
fn object_creation_menu_keeps_other_product_commands_on_host_route() {
    let mut workbench = creation_workbench("game_object/create");
    let mut ctx = EventCtx::default();
    for key in [
        "game_object/export",
        "game_object/create_copy",
        "modeling_object/create",
    ] {
        workbench.apply_menu_result(&mut ctx, Some(key.to_string()), None);
        assert!(!workbench.picker.is_open());
        let commands = workbench.take_host_commands();
        assert_eq!(commands.len(), 1);
        assert_eq!(commands[0].key, key);
    }
}

#[test]
fn object_creation_context_child_confirms_base_command_with_clicked_parent() {
    let mut workbench = creation_workbench("building/create");
    let mut ctx = EventCtx::default();
    click_parent_context_command(&mut workbench, &mut ctx, "building/create_child");
    assert!(workbench.picker.is_open());
    assert!(workbench.take_host_commands().is_empty());
    workbench.dispatch_picker_event(&mut ctx, &UiEvent::key_down(KeyCode::Enter));
    let commands = workbench.take_host_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].key, "building/create");
    let payload: serde_json::Value =
        serde_json::from_str(commands[0].payload.as_deref().unwrap()).unwrap();
    assert_eq!(payload["template_id"], "host.template");
    assert_eq!(payload["parent_id"], "parent");
}

#[test]
fn object_creation_empty_context_configuration_preserves_host_target_payload() {
    let mut workbench = creation_workbench("");
    let mut ctx = EventCtx::default();
    click_parent_context_command(&mut workbench, &mut ctx, "game_object/create_child");
    assert!(!workbench.picker.is_open());
    let commands = workbench.take_host_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].key, "game_object/create_child");
    let payload: serde_json::Value =
        serde_json::from_str(commands[0].payload.as_deref().unwrap()).unwrap();
    assert_eq!(payload["scope"], "hierarchy");
    assert_eq!(payload["entity_id"], "parent");
}
