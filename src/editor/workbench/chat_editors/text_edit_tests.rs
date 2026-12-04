//! 真实工作台内中央 Chat/侧栏正文隔离，顶部菜单与命令面板复用原 Runtime。
use super::*;
use crate::core::{ClipboardCommand, ClipboardEvent, EditCommand, Point, UiRuntime};
mod cross_domain;

fn wb(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn menus() -> Vec<crate::MenuItem> {
    vec![
        crate::MenuItem::new("edit", "编辑").children(
            [
                "undo",
                "redo",
                "cut",
                "copy",
                "paste",
                "select_all",
                "delete",
            ]
            .into_iter()
            .map(|key| crate::MenuItem::new(key, key))
            .collect(),
        ),
    ]
}
fn model(id: &str, text: &str) -> EditorAiModel {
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
fn render(runtime: &mut UiRuntime) {
    runtime.render(&mut UIRenderContext::new_headless(
        1440,
        900,
        crate::Theme::light(),
    ));
}
fn runtime() -> UiRuntime {
    let mut root = EditorWorkbench::new_with_profile(
        1440.0,
        900.0,
        EditorWorkbenchProfile {
            compact_shell: true,
            menu_factory: Some(menus),
            sidebar_panel_keys: &["explorer", "hierarchy", "project", "tools", "ai_assistant"],
            layout: EditorWorkbenchLayoutProfile {
                sidebar_function_tabs: true,
                start_bottom_panel_open: false,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    // 与产品 Profile 一样显式装配 Explorer，不能让最小壳默认布局代替项目布局。
    root.enable_project_browser("AI 正文编辑验收");
    root.set_ai_model(model("sidebar", "侧栏正文🧩"));
    root.open_chat_editor("chat:one", model("one", "第一个正文🧩"));
    root.open_chat_editor("chat:two", model("two", "第二个正文🧩"));
    let mut runtime = UiRuntime::new(root);
    render(&mut runtime);
    wb(&mut runtime).take_host_commands();
    runtime
}
fn click(runtime: &mut UiRuntime, point: Point) -> crate::RuntimeOutcome {
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point))
}
fn select_message(runtime: &mut UiRuntime, key: &str) -> crate::ComponentId {
    // 每个 Chat 保留独立惰性布局；先经原面板入口显示，再读取真实绘制命中范围。
    assert!(
        wb(runtime).show_panel_raw(key),
        "原 Chat 面板无法显示：{key}"
    );
    render(runtime);
    assert!(
        wb(runtime)
            .visible_panel_keys()
            .iter()
            .any(|visible| visible == key)
    );
    let (id, point) = wb(runtime).read_state(|s| {
        let view = if key == "ai_assistant" {
            &s.ai_transcript
        } else {
            &s.chat_editors[key].transcript
        };
        let hit = view.markdown_hits.first().expect("真实绘制消息命中范围");
        (
            view.edit_target_id(),
            Point::new(hit.viewport.x + 4.0, hit.viewport.y + 8.0),
        )
    });
    click(runtime, point);
    assert_eq!(runtime.focused(), Some(id));
    runtime.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
    id
}
fn ctrl(runtime: &mut UiRuntime, code: crate::KeyCode) -> crate::RuntimeOutcome {
    let mut key = crate::KeyboardEvent::new(code, crate::KeyboardEventType::Down);
    key.ctrl = true;
    runtime.dispatch_event(&UiEvent::Keyboard(key))
}
fn menu(runtime: &mut UiRuntime, key: &str) -> crate::RuntimeOutcome {
    let rect = wb(runtime).menu.command_rect(key).expect("原菜单命中几何");
    click(
        runtime,
        Point::new(rect.x + 8.0, rect.y + rect.height / 2.0),
    )
}
fn palette(runtime: &mut UiRuntime, key: &str) -> crate::RuntimeOutcome {
    let mut event = crate::KeyboardEvent::new(crate::KeyCode::P, crate::KeyboardEventType::Down);
    event.ctrl = true;
    event.shift = true;
    runtime.dispatch_event(&UiEvent::Keyboard(event));
    assert!(wb(runtime).command_palette.is_open());
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new(key)));
    runtime.dispatch_event(&UiEvent::key_down(crate::KeyCode::Enter))
}

#[test]
fn central_chat_copy_keeps_original_view_after_pointer_release_and_menu_focus_roundtrip() {
    let mut runtime = runtime();
    let second = select_message(&mut runtime, "chat:two");
    let expected = vec![ClipboardCommand::Write("第二个正文🧩".into())];
    assert_eq!(
        ctrl(&mut runtime, crate::KeyCode::C).clipboard_commands,
        expected
    );
    assert_eq!(
        runtime
            .dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Copy))
            .clipboard_commands,
        expected
    );
    menu(&mut runtime, "edit");
    assert_eq!(menu(&mut runtime, "edit/copy").clipboard_commands, expected);
    assert_eq!(runtime.focused(), Some(second));
    assert_eq!(
        palette(&mut runtime, "edit/copy").clipboard_commands,
        expected
    );
    assert_eq!(runtime.focused(), Some(second));
    assert!(wb(&mut runtime).take_host_commands().is_empty());
    assert!(wb(&mut runtime).activate_panel_tab("chat:one"));
    render(&mut runtime);
    let first = select_message(&mut runtime, "chat:one");
    assert_ne!(first, second);
    assert_eq!(
        ctrl(&mut runtime, crate::KeyCode::C).clipboard_commands,
        vec![ClipboardCommand::Write("第一个正文🧩".into())]
    );
    let sidebar = select_message(&mut runtime, "ai_assistant");
    assert_ne!(sidebar, first);
    assert_ne!(sidebar, second);
    assert_eq!(
        palette(&mut runtime, "edit/copy").clipboard_commands,
        vec![ClipboardCommand::Write("侧栏正文🧩".into())]
    );
    assert!(wb(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn readonly_chat_menu_and_keyboard_cannot_mutate_domain_or_hidden_conversation() {
    let mut runtime = runtime();
    select_message(&mut runtime, "chat:two");
    menu(&mut runtime, "edit");
    let items = &wb(&mut runtime).menu.items[0].children;
    for key in ["undo", "redo", "cut", "paste", "delete"] {
        assert!(
            items.iter().find(|item| item.key == key).unwrap().disabled,
            "{key}"
        );
    }
    runtime.dispatch_event(&UiEvent::key_down(crate::KeyCode::Escape));
    for key in [
        crate::KeyCode::X,
        crate::KeyCode::V,
        crate::KeyCode::Z,
        crate::KeyCode::Y,
    ] {
        assert!(ctrl(&mut runtime, key).clipboard_commands.is_empty());
    }
    assert!(wb(&mut runtime).take_host_commands().is_empty());
    let mut open = crate::KeyboardEvent::new(crate::KeyCode::P, crate::KeyboardEventType::Down);
    open.ctrl = true;
    open.shift = true;
    runtime.dispatch_event(&UiEvent::Keyboard(open));
    wb(&mut runtime).set_chat_editor_model("chat:two", model("replacement", "新的会话正文"));
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("edit/copy")));
    assert!(
        runtime
            .dispatch_event(&UiEvent::key_down(crate::KeyCode::Enter))
            .clipboard_commands
            .is_empty()
    );
    assert!(wb(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn actual_transcript_pointer_capture_survives_drag_outside_dock_then_up_and_blur() {
    let mut runtime = runtime();
    select_message(&mut runtime, "chat:two");
    let (id, start) = wb(&mut runtime).read_state(|s| {
        let view = &s.chat_editors["chat:two"].transcript;
        let hit = &view.markdown_hits[0];
        (
            view.edit_target_id(),
            Point::new(hit.viewport.x + 4.0, hit.viewport.y + 8.0),
        )
    });
    runtime.dispatch_event(&UiEvent::pointer_down(start));
    assert_eq!(runtime.pointer_capture(), Some(id));
    let outside = Point::new(2.0, 2.0);
    runtime.dispatch_event(&UiEvent::pointer_move(outside));
    assert_eq!(runtime.pointer_capture(), Some(id));
    runtime.dispatch_event(&UiEvent::pointer_up(outside));
    assert_eq!(runtime.pointer_capture(), None);
    assert!(!wb(&mut runtime).read_state(|s| {
        s.chat_editors["chat:two"]
            .transcript
            .selection
            .as_ref()
            .unwrap()
            .dragging
    }));
    runtime.dispatch_event(&UiEvent::pointer_down(start));
    runtime.dispatch_event(&UiEvent::Window(crate::core::WindowEvent::Unfocused));
    assert_eq!(runtime.pointer_capture(), None);
    assert!(!wb(&mut runtime).read_state(|s| {
        s.chat_editors["chat:two"]
            .transcript
            .selection
            .as_ref()
            .unwrap()
            .dragging
    }));
}
