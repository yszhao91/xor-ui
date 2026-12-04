//! 原Detached UiRuntime验收可见AI控件，确保隐藏主壳不截获点击或输入。
use super::*;
use crate::core::{
    DockPanelTab, KeyCode, KeyboardEvent, KeyboardEventType, Point, TextEvent, UiEvent, UiRuntime,
};
use crate::editor::workbench::{
    EditorAiConversationSummary, EditorAiModel, EditorAiSuggestion, EditorAiSuggestionKind,
    EditorWorkbench,
};
fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn click(runtime: &mut UiRuntime, rect: Rect) -> crate::core::RuntimeOutcome {
    let point = Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
    // 原宿主逐事件消费输出；测试必须保留 Up 已发出的设置/剪贴板动作。
    let down = runtime.dispatch_event(&UiEvent::pointer_down(point));
    let up = runtime.dispatch_event(&UiEvent::pointer_up(point));
    let mut click = runtime.dispatch_event(&UiEvent::pointer_click(point));
    click.consumed |= down.consumed || up.consumed;
    click.redraw_requested |= down.redraw_requested || up.redraw_requested;
    let mut actions = down.application_actions;
    actions.extend(up.application_actions);
    actions.append(&mut click.application_actions);
    click.application_actions = actions;
    let mut clipboard = down.clipboard_commands;
    clipboard.extend(up.clipboard_commands);
    clipboard.append(&mut click.clipboard_commands);
    click.clipboard_commands = clipboard;
    let mut closed = down.closed_overlays;
    for id in up.closed_overlays.into_iter().chain(click.closed_overlays) {
        if !closed.contains(&id) {
            closed.push(id);
        }
    }
    click.closed_overlays = closed;
    click
}
fn key(runtime: &mut UiRuntime, code: KeyCode) {
    runtime.dispatch_event(&UiEvent::Keyboard(KeyboardEvent::new(
        code,
        KeyboardEventType::Down,
    )));
}
#[test]
fn detached_ai_visible_controls_are_not_intercepted_by_hidden_main_shell() {
    let main = EditorWorkbench::new(1200.0, 760.0);
    main.set_ai_model(EditorAiModel {
        conversation_id: "one".into(),
        conversation_title: "会话一".into(),
        active_agent_id: "general".into(),
        active_agent_title: "通用助手".into(),
        messages: Vec::new(),
        conversations: vec![
            EditorAiConversationSummary {
                id: "one".into(),
                title: "会话一".into(),
                ..Default::default()
            },
            EditorAiConversationSummary {
                id: "two".into(),
                title: "会话二".into(),
                ..Default::default()
            },
        ],
        composer_catalog: [("general", "通用助手"), ("scene", "场景助手")]
            .into_iter()
            .map(|(id, label)| EditorAiSuggestion {
                kind: EditorAiSuggestionKind::Agent,
                id: id.into(),
                label: label.into(),
                description: "真实注册目录".into(),
                insert_text: format!("/agent {id}"),
            })
            .collect(),
        ..Default::default()
    });
    let mut detached =
        main.detached_from(DockPanelTab::new("ai_assistant", "AI助手"), 760.0, 580.0);
    detached.update_transform(&Transform2D::identity());
    detached.layout();
    let panel = detached.ai_panel_rect().unwrap();
    let plus = geometry::new_session_rect(panel);
    assert!(
        detached.toolbar_rect().contains(Point::new(
            plus.x + plus.width / 2.0,
            plus.y + plus.height / 2.0
        )),
        "测试必须覆盖旧隐藏toolbar位置，不能移控件避开阻断"
    );
    let mut runtime = UiRuntime::new(detached);
    let mut render = UIRenderContext::new_headless(760, 580, crate::Theme::light());
    runtime.render(&mut render);
    click(&mut runtime, plus);
    let commands = root(&mut runtime).take_host_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].key, "ai/new_session");
    assert!(!root(&mut runtime).command_palette.is_open());
    assert!(!root(&mut runtime).picker.is_open());
    let outcome = click(&mut runtime, geometry::settings_rect(panel));
    assert_eq!(
        outcome.application_actions.len(),
        1,
        "完整手势只能打开一次设置"
    );
    assert_eq!(
        outcome.application_actions[0].name,
        crate::EDITOR_SETTINGS_OPEN_ACTION
    );
    click(&mut runtime, geometry::session_rect(panel));
    key(&mut runtime, KeyCode::Down);
    key(&mut runtime, KeyCode::Enter);
    let commands = root(&mut runtime).take_host_commands();
    let command = commands
        .iter()
        .find(|command| command.key == "ai/switch_session")
        .unwrap();
    let payload: serde_json::Value =
        serde_json::from_str(command.payload.as_deref().unwrap()).unwrap();
    assert_eq!(payload["id"], "two");
    click(&mut runtime, geometry::agent_rect(panel));
    key(&mut runtime, KeyCode::Down);
    key(&mut runtime, KeyCode::Enter);
    assert!(
        root(&mut runtime)
            .take_host_commands()
            .iter()
            .any(|command| command.key == "ai/select_agent"
                && command.payload.as_deref() == Some("scene"))
    );
    click(&mut runtime, input_rect(panel));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("浮动窗口中文输入")));
    let mut newline = KeyboardEvent::new(KeyCode::Enter, KeyboardEventType::Down);
    newline.shift = true;
    runtime.dispatch_event(&UiEvent::Keyboard(newline));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("第二行")));
    key(&mut runtime, KeyCode::Enter);
    let commands = root(&mut runtime).take_host_commands();
    let command = commands
        .iter()
        .find(|command| command.key == "ai/submit")
        .unwrap();
    let payload: serde_json::Value =
        serde_json::from_str(command.payload.as_deref().unwrap()).unwrap();
    assert_eq!(payload["prompt"], "浮动窗口中文输入\n第二行");
    assert!(!root(&mut runtime).command_palette.is_open());
    assert!(!root(&mut runtime).picker.is_open());
}

#[test]
fn detached_resize_to_296px_keeps_long_copy_and_composer_inside_actual_window() {
    let main = EditorWorkbench::new(1200.0, 296.0);
    assert!(main.local_bounds().height >= 520.0, "主工作台原下限保持");
    let original = "缩短窗口仍完整保留原消息。\n".repeat(100);
    main.set_ai_model(EditorAiModel {
        messages: vec![crate::EditorAiMessage::new(
            "long",
            crate::EditorAiRole::Assistant,
            &original,
        )],
        ..Default::default()
    });
    let mut detached =
        main.detached_from(DockPanelTab::new("ai_assistant", "AI助手"), 760.0, 296.0);
    assert_eq!(
        detached.local_bounds().height,
        296.0,
        "构造使用同一浮动尺寸策略"
    );
    detached.update_transform(&Transform2D::identity());
    detached.set_size(760.0, 580.0);
    detached.layout();
    let mut runtime = UiRuntime::new(detached);
    let mut large_render = UIRenderContext::new_headless(760, 580, crate::Theme::light());
    runtime.render(&mut large_render);
    root(&mut runtime).set_size(442.0, 296.0);
    root(&mut runtime).layout();
    let panel = root(&mut runtime).ai_panel_rect().unwrap();
    assert_eq!(root(&mut runtime).local_bounds().height, 296.0);
    assert_eq!(root(&mut runtime).dock_layout.bounds.height, 296.0);
    for rect in [panel, input_rect(panel), geometry::send_rect(panel)] {
        assert!(
            rect.x >= 0.0 && rect.y >= 0.0 && rect.right() <= 442.0 && rect.bottom() <= 296.0,
            "真实窗口内的可见及命中几何必须一致：{rect:?}"
        );
    }
    let mut render = UIRenderContext::new_headless(442, 296, crate::Theme::light());
    runtime.render(&mut render);
    let bounds = transcript::rect(panel);
    assert!(root(&mut runtime).read_state(|state| state.ai_transcript.max_offset > 0.0));
    runtime.dispatch_event(&UiEvent::Wheel(crate::core::WheelEvent {
        modifiers: Default::default(),
        delta_x: 0.0,
        delta_y: 100.0,
        wheel_type: crate::core::WheelType::Page,
        position: Point::new(bounds.x + 2.0, bounds.y + 2.0),
    }));
    runtime.render(&mut render);
    let copy = root(&mut runtime).read_state(|state| state.ai_transcript.hits.iter().find_map(|hit| matches!(&hit.action, crate::editor::workbench::state::ai::AiPanelAction::Copy(id) if id == "long").then_some(hit.rect))).unwrap();
    assert!(bounds.contains(Point::new(
        copy.x + copy.width / 2.0,
        copy.y + copy.height / 2.0
    )));
    let outcome = click(&mut runtime, copy);
    assert!(outcome.clipboard_commands.iter().any(
        |command| matches!(command, crate::core::ClipboardCommand::Write(text) if text == &original)
    ));
    click(&mut runtime, input_rect(panel));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("缩短窗口发送")));
    key(&mut runtime, KeyCode::Enter);
    let commands = root(&mut runtime).take_host_commands();
    let command = commands
        .iter()
        .find(|command| command.key == "ai/submit")
        .unwrap();
    let payload: serde_json::Value =
        serde_json::from_str(command.payload.as_deref().unwrap()).unwrap();
    assert_eq!(payload["prompt"], "缩短窗口发送");
}
