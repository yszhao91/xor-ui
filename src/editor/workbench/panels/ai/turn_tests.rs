//! 原UI运行时合同：一个用户请求、多个模型/工具续轮仍只有一条助手回复。
use super::super::{execution, input_rect, transcript};
use super::*;
use crate::core::component::Component;
use crate::core::{KeyCode, KeyboardEvent, KeyboardEventType, Point, UiEvent, UiRuntime};
use crate::editor::workbench::state::ai::AiPanelAction;
use crate::{EditorAiToolActivity, EditorAiToolState, EditorWorkbench};
use crate::{Rect, Transform2D, UIRenderContext};
fn fixture() -> (UiRuntime, UIRenderContext) {
    let mut profile = crate::EditorWorkbenchProfile::default();
    let available = crate::editor::workbench::layout::dock_bounds_for_size(1280.0, 920.0).height;
    profile.layout.scene_ratio =
        1.0 - (500.0 + crate::core::dock::DOCK_SPLIT_GAP / 2.0) / available;
    let mut workbench = EditorWorkbench::new_with_profile(1280.0, 920.0, profile);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    workbench.activate_panel_tab("ai_assistant");
    let mut anchor = EditorAiMessage::new(
        "step-one",
        EditorAiRole::Assistant,
        "已找到 Cube。\n\n接下来统一修改缩放。",
    );
    anchor.tool_call_ids = vec!["inspect".into()];
    let mut second = EditorAiMessage::new("step-two", EditorAiRole::Assistant, "");
    second.tool_call_ids = vec!["scale".into()];
    workbench.set_ai_model(EditorAiModel {
        messages: vec![
            EditorAiMessage::new("question", EditorAiRole::User, "放大两倍"),
            anchor,
            EditorAiMessage::new("inspect-result", EditorAiRole::Tool, "{\"revision\":78}"),
            second,
            EditorAiMessage::new("scale-result", EditorAiRole::Tool, "{\"scale\":[2,2,2]}"),
            EditorAiMessage::new(
                "answer",
                EditorAiRole::Assistant,
                "Cube 已放大两倍，三个轴都为 2。",
            ),
        ],
        tools: vec![
            EditorAiToolActivity {
                id: "inspect".into(),
                title: "读取 Cube".into(),
                status: EditorAiToolState::Succeeded,
                result_message_id: Some("inspect-result".into()),
                before_revision: Some(78),
                after_revision: Some(78),
                ..Default::default()
            },
            EditorAiToolActivity {
                id: "scale".into(),
                title: "修改整体缩放".into(),
                status: EditorAiToolState::Succeeded,
                arguments: "{\"value\":[2,2,2]}".into(),
                result_message_id: Some("scale-result".into()),
                before_revision: Some(78),
                after_revision: Some(79),
                ..Default::default()
            },
        ],
        ..Default::default()
    });
    let mut runtime = UiRuntime::new(workbench);
    let mut ctx = UIRenderContext::new_headless(1280, 920, crate::Theme::light());
    runtime.render(&mut ctx);
    (runtime, ctx)
}
fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn click(runtime: &mut UiRuntime, rect: Rect) -> crate::core::RuntimeOutcome {
    let point = Point::new(rect.x + 6.0, rect.y + rect.height * 0.5);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point))
}
#[test]
fn tool_rounds_render_one_answer_and_copy_all_without_audit_noise() {
    let (mut runtime, ctx) = fixture();
    let answer = text(
        &root(&mut runtime).read_state(|state| state.ai_model.clone()),
        0,
        false,
    );
    root(&mut runtime).read_state(|state| {
        assert!(state.ai_transcript.cache.contains_key("turn:question"));
        assert!(!state.ai_transcript.cache.contains_key("m:inspect-result"));
        assert!(!state.ai_transcript.cache.contains_key("m:scale-result"));
        let summary = execution::summary(&state.ai_model.tools[0]);
        assert!(!summary.contains("r78"));
        assert_eq!(state.ai_model.messages.len(), 6);
    });
    let button = root(&mut runtime).read_state(|state| {
        state
            .ai_transcript
            .hits
            .iter()
            .find_map(|hit| {
                matches!(&hit.action, AiPanelAction::Copy(id) if id == "turn:question")
                    .then_some(hit.rect)
            })
            .unwrap()
    });
    let outcome = click(&mut runtime, button);
    assert!(outcome.clipboard_commands.iter().any(
        |command| matches!(command, crate::core::ClipboardCommand::Write(text) if text == &answer)
    ));
    let _ = ctx;
}
#[test]
fn unified_activity_expands_original_results_inside_same_turn() {
    let (mut runtime, mut ctx) = fixture();
    let button = root(&mut runtime).read_state(|state| {
        state
            .ai_transcript
            .hits
            .iter()
            .find_map(|hit| {
                matches!(&hit.action, AiPanelAction::ExpandTool(id) if id == "turn:question")
                    .then_some(hit.rect)
            })
            .unwrap()
    });
    click(&mut runtime, button);
    runtime.render(&mut ctx);
    // 展开不能抢用户阅读位置；第二项可能在原视口之外，必须沿真实滚动入口访问。
    let panel = root(&mut runtime).ai_panel_rect().unwrap();
    let bounds = transcript::rect(panel);
    runtime.dispatch_event(&UiEvent::Wheel(crate::core::WheelEvent {
        modifiers: Default::default(),
        delta_x: 0.0,
        delta_y: -100.0,
        wheel_type: crate::core::WheelType::Page,
        position: Point::new(bounds.x + 8.0, bounds.y + 8.0),
    }));
    runtime.render(&mut ctx);
    let button = root(&mut runtime).read_state(|state| {
        state
            .ai_transcript
            .hits
            .iter()
            .find_map(|hit| {
                matches!(&hit.action, AiPanelAction::ExpandTool(id) if id == "scale")
                    .then_some(hit.rect)
            })
            .unwrap()
    });
    assert!(
        bounds.contains(Point::new(button.x + 6.0, button.y + button.height * 0.5)),
        "只操作真实可见行，不能直接点击离屏缓存命中"
    );
    click(&mut runtime, button);
    runtime.render(&mut ctx);
    root(&mut runtime).read_state(|state| {
        assert!(
            state.ai_transcript.cache.contains_key("m:scale-result"),
            "展开状态={:?}，命中={:?}",
            state.ai_transcript.workbench.expanded_tools,
            state.ai_transcript.hits
        );
        assert!(state.ai_transcript.cache.contains_key("a:scale"));
        assert_eq!(state.ai_model.messages[4].text, "{\"scale\":[2,2,2]}");
    });
}
#[test]
fn real_drag_selects_cross_paragraph_and_ctrl_c_then_input_selection_stays_owned() {
    let (mut runtime, mut ctx) = fixture();
    let hit = root(&mut runtime).read_state(|state| {
        state
            .ai_transcript
            .markdown_hits
            .iter()
            .find(|hit| hit.cache_key == "turn:question")
            .cloned()
            .unwrap()
    });
    let start = Point::new(hit.origin.x, hit.origin.y + 2.0);
    let finish = Point::new(hit.origin.x + 700.0, hit.origin.y + 100.0);
    let down = runtime.dispatch_event(&UiEvent::pointer_down(start));
    let moved = runtime.dispatch_event(&UiEvent::pointer_move(finish));
    let up = runtime.dispatch_event(&UiEvent::pointer_up(finish));
    runtime.render(&mut ctx);
    let mut copy = KeyboardEvent::new(KeyCode::C, KeyboardEventType::Down);
    copy.ctrl = true;
    let outcome = runtime.dispatch_event(&UiEvent::Keyboard(copy));
    let selection =
        root(&mut runtime).read_state(|state| format!("{:?}", state.ai_transcript.selection));
    assert!(outcome.clipboard_commands.iter().any(|command| matches!(command, crate::core::ClipboardCommand::Write(text) if text.contains("\n\n") && text.contains("已找到 Cube"))), "start={start:?} finish={finish:?} hit={hit:?} selection={selection} down={down:?} move={moved:?} up={up:?} copy={outcome:?}");
    let panel = root(&mut runtime).ai_panel_rect().unwrap();
    click(&mut runtime, input_rect(panel));
    runtime.dispatch_event(&UiEvent::Text(crate::core::TextEvent::new(
        "输入自己的草稿",
    )));
    root(&mut runtime).read_state(|state| {
        assert!(state.ai_transcript.selection.is_none());
        assert!(state.ai_input.value().contains("草稿"));
    });
}
#[test]
fn long_streamed_turn_preserves_scroll_and_complete_copy_when_thinking_is_folded() {
    let (mut runtime, mut ctx) = fixture();
    let mut model = root(&mut runtime).read_state(|state| state.ai_model.clone());
    let mut reasoning = EditorAiMessage::new(
        "thinking",
        EditorAiRole::Assistant,
        "模型已公开返回的思考。",
    );
    reasoning.reasoning = true;
    reasoning.streaming = true;
    model.messages.insert(1, reasoning);
    model.messages.last_mut().unwrap().text = "实际长输出，保留完整正文。\n\n".repeat(300);
    model.messages.last_mut().unwrap().streaming = true;
    root(&mut runtime).set_ai_model(model.clone());
    runtime.render(&mut ctx);
    let panel = root(&mut runtime).ai_panel_rect().unwrap();
    let bounds = transcript::rect(panel);
    runtime.dispatch_event(&UiEvent::Wheel(crate::core::WheelEvent {
        modifiers: Default::default(),
        delta_x: 0.0,
        delta_y: 100.0,
        wheel_type: crate::core::WheelType::Page,
        position: Point::new(bounds.x + 5.0, bounds.y + 5.0),
    }));
    runtime.render(&mut ctx);
    let top = root(&mut runtime).read_state(|state| {
        state.ai_transcript.max_offset - state.ai_transcript.offset_from_bottom
    });
    let toggle = root(&mut runtime).read_state(|state| {
        state
            .ai_transcript
            .hits
            .iter()
            .find_map(|hit| {
                matches!(&hit.action, AiPanelAction::ToggleReasoning(id) if id == "turn:question")
                    .then_some(hit.rect)
            })
            .unwrap()
    });
    click(&mut runtime, toggle);
    runtime.render(&mut ctx);
    root(&mut runtime).read_state(|state| {
        assert!(
            state
                .ai_transcript
                .workbench
                .collapsed_reasoning
                .contains("turn:question")
        )
    });
    model
        .messages
        .last_mut()
        .unwrap()
        .text
        .push_str("\n\n最终流式追加。");
    model.messages.last_mut().unwrap().revision += 1;
    root(&mut runtime).set_ai_model(model.clone());
    runtime.render(&mut ctx);
    root(&mut runtime).read_state(|state| {
        assert!(
            (state.ai_transcript.max_offset - state.ai_transcript.offset_from_bottom - top).abs()
                < 0.1
        );
        assert!(
            state
                .ai_transcript
                .markdown_hits
                .iter()
                .all(|hit| hit.viewport.y >= bounds.y && hit.viewport.bottom() <= bounds.bottom())
        );
        assert_eq!(
            source(&state.ai_model, "turn:question").unwrap(),
            text(&model, 0, false)
        );
        assert_eq!(state.ai_model.messages[1].text, "模型已公开返回的思考。");
    });
}
