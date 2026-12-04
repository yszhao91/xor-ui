//! 原UiRuntime验收引导、会话草稿与真实执行全文，不模拟宿主执行。
use super::*;
use crate::core::{
    KeyCode, KeyboardEvent, KeyboardEventType, Point, TextEvent, UiEvent, UiRuntime,
};
use crate::editor::workbench::{
    EditorAiConversationSummary, EditorAiMessage, EditorAiModel, EditorAiRole,
    EditorAiToolActivity, EditorAiToolState, EditorWorkbench,
};
fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn fixture(model: EditorAiModel) -> (UiRuntime, UIRenderContext, Rect) {
    let mut workbench = EditorWorkbench::new(1200.0, 760.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    assert!(workbench.activate_panel_tab("ai_assistant"));
    workbench.set_ai_model(model);
    let panel = workbench.ai_panel_rect().unwrap();
    let mut runtime = UiRuntime::new(workbench);
    let mut render = UIRenderContext::new_headless(1200, 760, crate::Theme::light());
    runtime.render(&mut render);
    (runtime, render, panel)
}
fn click(runtime: &mut UiRuntime, rect: Rect) -> crate::core::RuntimeOutcome {
    let point = Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point))
}
fn key(runtime: &mut UiRuntime, code: KeyCode) {
    runtime.dispatch_event(&UiEvent::Keyboard(KeyboardEvent::new(
        code,
        KeyboardEventType::Down,
    )));
}
#[test]
fn real_session_select_preserves_draft_and_polling_never_overwrites_input() {
    let mut model = EditorAiModel {
        conversation_id: "one".into(),
        conversation_title: "场景工作".into(),
        model_label: "实际模型".into(),
        messages: Vec::new(),
        conversations: vec![
            EditorAiConversationSummary {
                id: "one".into(),
                title: "场景工作".into(),
                ..Default::default()
            },
            EditorAiConversationSummary {
                id: "two".into(),
                title: "资源工作".into(),
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    let (mut runtime, mut render, panel) = fixture(model.clone());
    click(&mut runtime, input_rect(panel));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("尚未发送的草稿")));
    click(&mut runtime, geometry::session_rect(panel));
    key(&mut runtime, KeyCode::Down);
    key(&mut runtime, KeyCode::Enter);
    let command = root(&mut runtime)
        .take_host_commands()
        .into_iter()
        .find(|command| command.key == "ai/switch_session")
        .expect("原Select提交真实会话命令");
    let payload: serde_json::Value =
        serde_json::from_str(command.payload.as_deref().unwrap()).unwrap();
    assert_eq!(payload["id"], "two");
    assert_eq!(payload["draft"], "尚未发送的草稿");
    assert_eq!(
        root(&mut runtime).read_state(|state| state.ai_input.value().to_string()),
        "尚未发送的草稿"
    );
    model.draft = "服务轮询不能覆盖".into();
    root(&mut runtime).set_ai_model(model.clone());
    runtime.render(&mut render);
    assert_eq!(
        root(&mut runtime).read_state(|state| state.ai_input.value().to_string()),
        "尚未发送的草稿"
    );
    model.conversation_id = "two".into();
    model.conversation_title = "资源工作".into();
    model.draft = "目标会话草稿".into();
    root(&mut runtime).set_ai_model(model.clone());
    runtime.render(&mut render);
    assert_eq!(
        root(&mut runtime).read_state(|state| state.ai_input.value().to_string()),
        "目标会话草稿"
    );
    model.draft = "后续轮询".into();
    root(&mut runtime).set_ai_model(model);
    runtime.render(&mut render);
    assert_eq!(
        root(&mut runtime).read_state(|state| state.ai_input.value().to_string()),
        "目标会话草稿"
    );
}
#[test]
fn timeline_expands_linked_original_result_and_empty_prompt_only_fills_input() {
    let full_result = "{\"actual\":\"完整工具输出\"}";
    let (mut runtime, mut render, panel) = fixture(EditorAiModel {
        messages: vec![
            EditorAiMessage::new("answer", EditorAiRole::Assistant, "已完成查询。"),
            EditorAiMessage::new("result", EditorAiRole::Tool, full_result),
        ],
        tools: vec![EditorAiToolActivity {
            id: "call".into(),
            title: "查询场景".into(),
            detail: "仅摘要".into(),
            status: EditorAiToolState::Succeeded,
            arguments: "{\"scope\":\"scene\"}".into(),
            result_message_id: Some("result".into()),
            risk: "ReadOnly".into(),
            before_revision: Some(2),
            after_revision: None,
            historical: false,
        }],
        ..Default::default()
    });
    assert!(
        !root(&mut runtime).read_state(|state| state.ai_transcript.cache.contains_key("m:result")),
        "完整工具输出不重复在聊天中出现"
    );
    let expand = root(&mut runtime).read_state(|state| state.ai_transcript.hits.iter().find_map(|hit| matches!(&hit.action, crate::editor::workbench::state::ai::AiPanelAction::ExpandTool(id) if id == "call").then_some(hit.rect))).unwrap();
    assert!(
        transcript::rect(panel).contains(Point::new(
            expand.x + expand.width / 2.0,
            expand.y + expand.height / 2.0
        )),
        "工具标题行展开入口必须真实可见"
    );
    click(&mut runtime, expand);
    runtime.render(&mut render);
    assert!(
        root(&mut runtime).read_state(|state| state.ai_transcript.cache.contains_key("a:call")
            && state.ai_transcript.cache.contains_key("m:result"))
    );
    let bounds = transcript::rect(panel);
    let mut argument_copy = None;
    for _ in 0..8 {
        argument_copy=root(&mut runtime).read_state(|state|state.ai_transcript.hits.iter().find_map(|hit|
            (matches!(&hit.action,crate::editor::workbench::state::ai::AiPanelAction::CopyArguments(id) if id=="call")
                && bounds.contains(Point::new(hit.rect.x+hit.rect.width*0.5,hit.rect.y+hit.rect.height*0.5))).then_some(hit.rect)));
        if argument_copy.is_some() {
            break;
        }
        runtime.dispatch_event(&UiEvent::Wheel(crate::core::WheelEvent {
            modifiers: Default::default(),
            delta_x: 0.0,
            delta_y: -1.0,
            wheel_type: crate::core::WheelType::Line,
            position: Point::new(bounds.x + 2.0, bounds.y + 2.0),
        }));
        runtime.render(&mut render);
    }
    let copied = click(
        &mut runtime,
        argument_copy.expect("实际参数卡通过同一时间线滚动可复制"),
    );
    assert!(copied.clipboard_commands.iter().any(|command|matches!(command,crate::core::ClipboardCommand::Write(text) if text=="{\"scope\":\"scene\"}")));
    runtime.dispatch_event(&UiEvent::Wheel(crate::core::WheelEvent {
        modifiers: Default::default(),
        delta_x: 0.0,
        delta_y: -100.0,
        wheel_type: crate::core::WheelType::Page,
        position: Point::new(bounds.x + 2.0, bounds.y + 2.0),
    }));
    runtime.render(&mut render);
    let copy = root(&mut runtime).read_state(|state| state.ai_transcript.hits.iter().find_map(|hit| matches!(&hit.action, crate::editor::workbench::state::ai::AiPanelAction::Copy(id) if id == "result").then_some(hit.rect))).unwrap();
    assert!(
        bounds.contains(Point::new(
            copy.x + copy.width / 2.0,
            copy.y + copy.height / 2.0
        )),
        "复制必须先通过真实滚动进入可见结果"
    );
    let outcome = click(&mut runtime, copy);
    assert!(outcome.clipboard_commands.iter().any(|command| matches!(command, crate::core::ClipboardCommand::Write(text) if text == full_result)));
    root(&mut runtime).set_ai_model(EditorAiModel {
        conversation_id: "empty".into(),
        messages: Vec::new(),
        ..Default::default()
    });
    runtime.render(&mut render);
    assert!(
        root(&mut runtime).read_state(|state| state
            .ai_transcript
            .workbench
            .expanded_tools
            .is_empty()),
        "新会话不继承前工具展开状态"
    );
    // 矮面板引导也走原滚动条，不要求所有内容同时挤进正文。
    let bounds = transcript::rect(panel);
    runtime.dispatch_event(&UiEvent::Wheel(crate::core::WheelEvent {
        modifiers: Default::default(),
        delta_x: 0.0,
        delta_y: 100.0,
        wheel_type: crate::core::WheelType::Page,
        position: Point::new(bounds.x + 2.0, bounds.y + 2.0),
    }));
    runtime.render(&mut render);
    let prompt = root(&mut runtime)
        .read_state(|state| {
            state.ai_transcript.hits.iter().find_map(|hit| {
                matches!(
                    hit.action,
                    crate::editor::workbench::state::ai::AiPanelAction::Prompt(0)
                )
                .then_some(hit.rect)
            })
        })
        .unwrap();
    click(&mut runtime, prompt);
    assert_eq!(
        root(&mut runtime).read_state(|state| state.ai_input.value().to_string()),
        empty::prompt(0)
    );
    assert!(
        root(&mut runtime).take_host_commands().is_empty(),
        "引导只填输入，不伪造执行"
    );
}
