//! 每次原显示/布局后读取真实菜单/正文命中范围，不能假设最小壳包含某个Tab。
use super::super::*;
use crate::{ComponentId, EditCommand, UiRuntime};

pub(super) fn wb(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn menus() -> Vec<MenuItem> {
    vec![
        MenuItem::new("edit", "编辑").children(
            [
                "undo",
                "redo",
                "cut",
                "copy",
                "paste",
                "select_all",
                "delete",
                "duplicate",
            ]
            .into_iter()
            .map(|key| MenuItem::new(key, key))
            .collect(),
        ),
    ]
}
pub(super) fn profile() -> EditorWorkbenchProfile {
    EditorWorkbenchProfile {
        compact_shell: true,
        menu_factory: Some(menus),
        sidebar_panel_keys: &["hierarchy", "ai_assistant"],
        layout: EditorWorkbenchLayoutProfile {
            sidebar_function_tabs: true,
            start_bottom_panel_open: false,
            ..Default::default()
        },
        ..Default::default()
    }
}
pub(super) fn render(runtime: &mut UiRuntime) {
    runtime.render(&mut UIRenderContext::new_headless(
        1440,
        900,
        crate::Theme::light(),
    ));
}
pub(super) fn root(profile: EditorWorkbenchProfile) -> UiRuntime {
    let mut runtime = UiRuntime::new(EditorWorkbench::new_with_profile(1440.0, 900.0, profile));
    render(&mut runtime);
    runtime
}
pub(super) fn native() -> UiRuntime {
    let mut runtime = root(profile());
    wb(&mut runtime).open_text_document("a.md", "原文档🧩".into());
    render(&mut runtime);
    let id = wb(&mut runtime)
        .text_document_surface_identity("a.md")
        .unwrap();
    runtime.synchronize_native_focus(id, true);
    assert_eq!(runtime.focused(), Some(id));
    runtime
}
pub(super) fn model(id: &str, text: &str) -> EditorAiModel {
    EditorAiModel {
        conversation_id: id.into(),
        messages: vec![EditorAiMessage::new(
            "answer",
            EditorAiRole::Assistant,
            text,
        )],
        ..Default::default()
    }
}
pub(super) fn chat() -> UiRuntime {
    let mut runtime = root(profile());
    wb(&mut runtime).open_chat_editor("chat:one", model("one", "原会话正文🧩"));
    select_chat(&mut runtime, "chat:one");
    runtime
}
pub(super) fn select_chat(runtime: &mut UiRuntime, key: &str) -> ComponentId {
    assert!(wb(runtime).show_panel_raw(key));
    render(runtime);
    let (id, point) = wb(runtime).read_state(|state| {
        let transcript = &state.chat_editors[key].transcript;
        let hit = transcript
            .markdown_hits
            .first()
            .expect("实际可见原Markdown命中");
        (
            transcript.edit_target_id(),
            Point::new(hit.viewport.x + 4.0, hit.viewport.y + 8.0),
        )
    });
    click(runtime, point);
    assert_eq!(runtime.focused(), Some(id));
    runtime.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
    id
}
pub(super) fn click(runtime: &mut UiRuntime, point: Point) -> crate::RuntimeOutcome {
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point))
}
pub(super) fn click_menu(runtime: &mut UiRuntime, command: &str) -> crate::RuntimeOutcome {
    let bounds = wb(runtime)
        .menu_command_rect(command)
        .expect("真实原菜单行");
    click(
        runtime,
        Point::new(bounds.x + 8.0, bounds.y + bounds.height / 2.0),
    )
}
pub(super) fn open(runtime: &mut UiRuntime) {
    click_menu(runtime, "edit");
    assert!(wb(runtime).visible_menu_open());
}
pub(super) fn disabled(runtime: &mut UiRuntime, key: &str) -> bool {
    wb(runtime)
        .menu
        .items
        .iter()
        .find(|item| item.key == "edit")
        .unwrap()
        .children
        .iter()
        .find(|item| item.key == key)
        .unwrap()
        .disabled
}
pub(super) fn assert_no_effect(runtime: &mut UiRuntime, command: &str) {
    assert!(click_menu(runtime, command).clipboard_commands.is_empty());
    assert!(
        wb(runtime).take_host_commands().is_empty(),
        "失效文字菜单不得回退领域"
    );
}
