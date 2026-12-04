//! 原 Runtime、真实两 Chat 与侧栏，选区/输入由原控件真实事件形成。
use super::*;
pub(super) fn wb(runtime: &mut crate::UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn menus() -> Vec<MenuItem> {
    vec![MenuItem::new("ai", "AI").children(vec![
        MenuItem::new("move_left", "左移助手").icon(crate::SemanticIcon::SidebarLeft),
        MenuItem::new("move_right", "右移助手").icon(crate::SemanticIcon::SidebarRight),
    ])]
}
pub(super) fn model(id: &str) -> EditorAiModel {
    EditorAiModel {
        conversation_id: id.into(),
        draft: format!("{id}原草稿"),
        messages: vec![EditorAiMessage::new(
            "answer",
            EditorAiRole::Assistant,
            format!("{id}原正文🧩"),
        )],
        ..Default::default()
    }
}
pub(super) fn render(runtime: &mut crate::UiRuntime) {
    runtime.render(&mut UIRenderContext::new_headless(
        1440,
        900,
        crate::Theme::light(),
    ));
}
pub(super) fn fixture() -> crate::UiRuntime {
    let mut root = EditorWorkbench::new_with_profile(
        1440.,
        900.,
        EditorWorkbenchProfile {
            compact_shell: true,
            menu_factory: Some(menus),
            sidebar_panel_keys: &["explorer", "hierarchy", "tools", "ai_assistant"],
            layout: EditorWorkbenchLayoutProfile {
                sidebar_function_tabs: true,
                start_bottom_panel_open: false,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    root.enable_project_browser("Chat 移动来源验收");
    root.set_ai_model(model("side"));
    root.open_chat_editor("chat:one", model("one"));
    root.open_chat_editor("chat:two", model("two"));
    let mut runtime = crate::UiRuntime::new(root);
    for key in ["ai_assistant", "chat:two", "chat:one"] {
        assert!(wb(&mut runtime).show_panel_raw(key));
        render(&mut runtime);
        let input = panel(&mut runtime, key, false);
        click(&mut runtime, input);
        runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("·实际输入")));
        select_message(&mut runtime, key);
    }
    wb(&mut runtime).take_host_commands();
    runtime
}
pub(super) fn panel(runtime: &mut crate::UiRuntime, key: &str, more: bool) -> Rect {
    let (_, rect) = wb(runtime)
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(id, _)| id == key)
        .expect("真实可见原 Chat");
    let content = EditorWorkbench::dock_content_rect(rect);
    if more {
        panels::ai::geometry::more_rect(content)
    } else {
        panels::ai::input_rect(content)
    }
}
pub(super) fn click(runtime: &mut crate::UiRuntime, rect: Rect) {
    let point = crate::Point::new(rect.x + rect.width / 2., rect.y + rect.height / 2.);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
}
pub(super) fn select_message(runtime: &mut crate::UiRuntime, key: &str) {
    let bounds = wb(runtime).read_state(|state| {
        let transcript = if key == "ai_assistant" {
            &state.ai_transcript
        } else {
            &state.chat_editors[key].transcript
        };
        transcript
            .markdown_hits
            .first()
            .expect("原 Markdown 实际布局")
            .viewport
    });
    click(runtime, Rect::new(bounds.x + 2., bounds.y + 2., 4., 4.));
    runtime.dispatch_event(&UiEvent::Edit(crate::EditCommand::SelectAll));
}
pub(super) fn open_move(runtime: &mut crate::UiRuntime, key: &str, action: &str) -> Rect {
    assert!(wb(runtime).show_panel_raw(key));
    render(runtime);
    let more = panel(runtime, key, true);
    click(runtime, more);
    let workbench = wb(runtime);
    assert!(workbench.context_menu.is_open());
    assert!(
        matches!(workbench.context_target.as_ref(), Some(context::WorkbenchContextTarget::Panel(id)) if id == key)
    );
    let item = workbench
        .context_menu
        .items
        .iter()
        .find(|item| item.key == format!("chat/{action}"))
        .unwrap();
    let command = item.command.as_deref().unwrap_or(&item.key);
    workbench
        .context_menu
        .command_rect(command)
        .expect("原菜单真实命中行")
}
#[derive(Debug, PartialEq)]
pub(super) struct Snapshot {
    pub(super) input: crate::ComponentId,
    transcript: crate::ComponentId,
    pub(super) draft: String,
    selection: Option<String>,
}
pub(super) fn snapshot(runtime: &mut crate::UiRuntime, key: &str) -> Snapshot {
    wb(runtime).read_state(|state| {
        let (input, transcript) = if key == "ai_assistant" {
            (&state.ai_input, &state.ai_transcript)
        } else {
            let view = &state.chat_editors[key];
            (&view.input, &view.transcript)
        };
        Snapshot {
            input: input.id(),
            transcript: transcript.edit_target_id(),
            draft: input.value().to_owned(),
            selection: transcript.selected_text(),
        }
    })
}
pub(super) fn snapshots(runtime: &mut crate::UiRuntime) -> Vec<Snapshot> {
    ["ai_assistant", "chat:one", "chat:two"]
        .map(|key| snapshot(runtime, key))
        .into()
}
pub(super) fn group(runtime: &mut crate::UiRuntime, key: &str) -> String {
    wb(runtime)
        .dock_layout
        .panel_for_tab(key)
        .expect("原 Dock 标签组")
}
pub(super) fn menu(runtime: &mut crate::UiRuntime, command: &str) {
    let rect = wb(runtime)
        .menu_command_rect(command)
        .expect("原顶部菜单行");
    click(runtime, rect);
}
