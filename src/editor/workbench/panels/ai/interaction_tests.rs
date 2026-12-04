//! 真实运行时验收多行发送、取消/继续/新会话和完整复制，不模拟宿主执行。
use super::*;
use crate::core::{
    KeyCode, KeyboardEvent, KeyboardEventType, Point, TextEvent, UiEvent, UiRuntime, WheelEvent,
    WheelType,
};
use crate::editor::workbench::{EditorAiMessage, EditorAiModel, EditorAiRole, EditorWorkbench};
fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn fixture(model: EditorAiModel) -> (UiRuntime, UIRenderContext, Rect) {
    let mut workbench = EditorWorkbench::new(1200.0, 760.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    assert!(workbench.activate_panel_tab("ai_assistant"));
    let rect = workbench.ai_panel_rect().unwrap();
    workbench.set_ai_model(model);
    let mut runtime = UiRuntime::new(workbench);
    let mut render = UIRenderContext::new_headless(1200, 760, crate::Theme::light());
    runtime.render(&mut render);
    (runtime, render, rect)
}
fn click(runtime: &mut UiRuntime, rect: Rect) {
    let point = Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
}
#[test]
fn ai_composer_shift_enter_adds_real_newline_and_enter_sends_complete_prompt() {
    let (mut runtime, _render, panel) = fixture(Default::default());
    click(&mut runtime, input_rect(panel));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("第一行")));
    let mut enter = KeyboardEvent::new(KeyCode::Enter, KeyboardEventType::Down);
    enter.shift = true;
    runtime.dispatch_event(&UiEvent::Keyboard(enter));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("第二行")));
    assert_eq!(
        root(&mut runtime).read_state(|s| s.ai_input.value().to_string()),
        "第一行\n第二行"
    );
    assert!(root(&mut runtime).take_host_commands().is_empty());
    runtime.dispatch_event(&UiEvent::Keyboard(KeyboardEvent::new(
        KeyCode::Enter,
        KeyboardEventType::Down,
    )));
    let commands = root(&mut runtime).take_host_commands();
    let prompt: serde_json::Value = serde_json::from_str(
        commands
            .iter()
            .find(|c| c.key == "ai/submit")
            .unwrap()
            .payload
            .as_deref()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(prompt["prompt"], "第一行\n第二行");
}
#[test]
fn ai_stop_continue_and_new_session_route_the_original_host_commands() {
    let (mut runtime, mut render, panel) = fixture(EditorAiModel {
        busy: true,
        ..Default::default()
    });
    click(&mut runtime, geometry::stop_rect(panel));
    assert!(
        root(&mut runtime)
            .take_host_commands()
            .iter()
            .any(|c| c.key == "ai/cancel")
    );
    root(&mut runtime).set_ai_model(EditorAiModel {
        can_continue: true,
        ..Default::default()
    });
    runtime.render(&mut render);
    click(&mut runtime, geometry::continue_rect(panel));
    assert!(
        root(&mut runtime)
            .take_host_commands()
            .iter()
            .any(|c| c.key == "ai/continue_response")
    );
    click(&mut runtime, geometry::new_session_rect(panel));
    assert!(
        root(&mut runtime)
            .take_host_commands()
            .iter()
            .any(|c| c.key == "ai/new_session")
    );
}
#[test]
fn ai_million_character_message_caches_visible_rows_and_copies_full_original() {
    let original = format!("{}\n完整终止标记", "abcdef ".repeat(145_000));
    let mut message = EditorAiMessage::new("long", EditorAiRole::Assistant, &original);
    message.revision = 1;
    message.streaming = true;
    let (mut runtime, mut render, panel) = fixture(EditorAiModel {
        messages: vec![message.clone()],
        ..Default::default()
    });
    runtime.render(&mut render);
    assert_eq!(
        root(&mut runtime).read_state(|s| s.ai_transcript.cache["m:long"].stats().reflow_count),
        1
    );
    let bounds = transcript::rect(panel);
    runtime.dispatch_event(&UiEvent::Wheel(WheelEvent {
        modifiers: Default::default(),
        delta_x: 0.0,
        delta_y: 100_000.0,
        wheel_type: WheelType::Page,
        position: Point::new(bounds.x + 10.0, bounds.y + 3.0),
    }));
    runtime.render(&mut render);
    let before = root(&mut runtime)
        .read_state(|s| s.ai_transcript.max_offset - s.ai_transcript.offset_from_bottom);
    message.text.push_str("\n继续完整追加");
    message.revision += 1;
    root(&mut runtime).set_ai_model(EditorAiModel {
        messages: vec![message],
        ..Default::default()
    });
    runtime.render(&mut render);
    let after = root(&mut runtime)
        .read_state(|s| s.ai_transcript.max_offset - s.ai_transcript.offset_from_bottom);
    assert!((after - before).abs() < 0.1, "流式追加不能抢用户滚动");
    let button = root(&mut runtime).read_state(|s| {
        s.ai_transcript
            .hits
            .iter()
            .find_map(|hit| match &hit.action {
                crate::editor::workbench::state::ai::AiPanelAction::Copy(id) if id == "long" => {
                    Some(hit.rect)
                }
                _ => None,
            })
            .unwrap()
    });
    let point = Point::new(button.x + 8.0, button.y + 10.0);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    let result = runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert!(result.clipboard_commands.iter().any(|command|matches!(command,crate::core::ClipboardCommand::Write(text) if text==&format!("{original}\n继续完整追加"))));
}

#[test]
fn history_file_job_locks_composer_and_rejects_send_without_losing_draft() {
    let (mut runtime, mut render, panel) = fixture(Default::default());
    click(&mut runtime, input_rect(panel));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("需要保全的原草稿")));
    root(&mut runtime).set_ai_model(EditorAiModel {
        history_busy: true,
        ..Default::default()
    });
    runtime.render(&mut render);
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("不能在切换中修改")));
    runtime.dispatch_event(&UiEvent::Keyboard(KeyboardEvent::new(
        KeyCode::Enter,
        KeyboardEventType::Down,
    )));
    click(&mut runtime, send_rect(panel));
    click(&mut runtime, geometry::stop_rect(panel));
    assert_eq!(
        root(&mut runtime).read_state(|state| state.ai_input.value().to_string()),
        "需要保全的原草稿"
    );
    assert!(root(&mut runtime).read_state(|state| state.ai_input.config.disabled));
    assert!(
        root(&mut runtime).take_host_commands().is_empty(),
        "文件任务不能冒充生成或提前清空待发草稿"
    );
    root(&mut runtime).set_ai_model(EditorAiModel {
        history_busy: true,
        history_error: Some("原会话文件读取失败".into()),
        ..Default::default()
    });
    runtime.render(&mut render);
    click(&mut runtime, geometry::new_session_rect(panel));
    let commands = root(&mut runtime).take_host_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].key, "ai/retry_history");
    assert!(commands[0].payload.is_none());
    assert_eq!(
        root(&mut runtime).read_state(|state| state.ai_input.value().to_string()),
        "需要保全的原草稿"
    );
}
