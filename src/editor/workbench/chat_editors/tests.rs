//! 在真实运行时中验证中央Chat与侧栏输入隔离、菜单位置和重置后归属。
use super::*;
use crate::core::{KeyCode, KeyboardEvent, KeyboardEventType, TextEvent, UiRuntime};
fn wb(rt: &mut UiRuntime) -> &mut EditorWorkbench {
    rt.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn click(rt: &mut UiRuntime, rect: Rect) {
    let p = crate::Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
    for e in [
        UiEvent::pointer_down(p),
        UiEvent::pointer_up(p),
        UiEvent::pointer_click(p),
    ] {
        rt.dispatch_event(&e);
    }
}
#[test]
fn chat_editor_uses_independent_input_and_routes_enter_to_its_original_session() {
    let mut root = EditorWorkbench::new(1440.0, 900.0);
    root.with_state(|s| s.ai_input.set_value("侧栏草稿"));
    root.open_chat_editor(
        "chat:one",
        EditorAiModel {
            conversation_id: "one".into(),
            ..Default::default()
        },
    );
    root.open_chat_editor(
        "chat:two",
        EditorAiModel {
            conversation_id: "two".into(),
            ..Default::default()
        },
    );
    root.update_transform(&Transform2D::identity());
    root.layout();
    let mut rt = UiRuntime::new(root);
    let mut render = UIRenderContext::new_headless(1440, 900, crate::Theme::light());
    rt.render(&mut render);
    let panel = wb(&mut rt)
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(id, _)| id == "chat:two")
        .unwrap()
        .1;
    click(
        &mut rt,
        panels::ai::input_rect(EditorWorkbench::dock_content_rect(panel)),
    );
    rt.dispatch_event(&UiEvent::Text(TextEvent::new("第二个会话")));
    assert_eq!(
        wb(&mut rt).read_state(|s| s.chat_editors["chat:two"].input.value().to_owned()),
        "第二个会话"
    );
    rt.dispatch_event(&UiEvent::Keyboard(KeyboardEvent::new(
        KeyCode::Enter,
        KeyboardEventType::Down,
    )));
    let commands = wb(&mut rt).take_host_commands();
    let command = commands
        .iter()
        .find(|c| c.key == "ai/editor_command")
        .expect("真实Enter经独立作用域提交");
    let value: serde_json::Value =
        serde_json::from_str(command.payload.as_deref().unwrap()).unwrap();
    assert_eq!(value["view_id"], "chat:two");
    assert_eq!(value["key"], "ai/submit");
    assert_eq!(wb(&mut rt).ai_input_draft(), "侧栏草稿");
    assert_eq!(
        wb(&mut rt).read_state(|s| s.chat_editors["chat:one"].input.value().to_owned()),
        ""
    );
    wb(&mut rt).reset_dock_layout();
    assert_eq!(
        wb(&mut rt).dock_layout.panel_for_tab("chat:two"),
        wb(&mut rt).dock_layout.panel_for_tab("scene")
    );
    let mut close = KeyboardEvent::new(KeyCode::W, KeyboardEventType::Down);
    close.ctrl = true;
    rt.dispatch_event(&UiEvent::Keyboard(close));
    assert!(!wb(&mut rt).dock_layout.contains_tab_key("chat:two"));
    assert!(
        wb(&mut rt)
            .take_host_commands()
            .iter()
            .all(|c| !c.key.starts_with("document/"))
    );
}
#[test]
fn compact_regions_keep_chat_right_and_resources_left_even_below_old_breakpoint() {
    let profile = EditorWorkbenchProfile {
        compact_shell: true,
        layout: EditorWorkbenchLayoutProfile {
            sidebar_function_tabs: true,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut root = EditorWorkbench::new_with_profile(800.0, 700.0, profile);
    root.enable_project_browser("Mixed");
    root.update_transform(&Transform2D::identity());
    root.layout();
    let panels = root.dock_layout.get_active_panel_rects();
    let explorer = panels.iter().find(|(id, _)| id == "explorer").unwrap().1;
    let scene = panels.iter().find(|(id, _)| id == "scene").unwrap().1;
    let chat = panels
        .iter()
        .find(|(id, _)| id == "ai_assistant")
        .unwrap()
        .1;
    assert!(explorer.right() <= scene.x && scene.right() <= chat.x);
    assert_ne!(
        root.dock_layout.panel_for_tab("project"),
        root.dock_layout.panel_for_tab("scene")
    );
    root.migrate_workbench_regions();
    root.synchronize_project_document_shell(false);
    assert!(
        root.dock_layout
            .get_active_panel_rects()
            .iter()
            .any(|(id, _)| id == "ai_assistant")
    );
}
