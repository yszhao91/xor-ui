//! 原运行时验收公开思考增量、折叠、全文保全与会话隔离。
use super::*;
use crate::core::{Point, UiEvent, UiRuntime};
use crate::{EditorAiMessage, EditorAiModel, EditorWorkbench};
fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn toggle(runtime: &mut UiRuntime) -> crate::core::RuntimeOutcome {
    let hit = root(runtime)
        .read_state(|state| {
            state.ai_transcript.hits.iter().find_map(|hit| {
                matches!(&hit.action,AiPanelAction::ToggleReasoning(id) if id=="thinking")
                    .then_some(hit.rect)
            })
        })
        .unwrap();
    let point = Point::new(hit.x + 10.0, hit.y + 10.0);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point))
}
#[test]
fn real_reasoning_stream_defaults_open_collapses_without_mutation_and_resets_per_session() {
    let mut message = EditorAiMessage::new("thinking", EditorAiRole::Assistant, "公开思考第一片。");
    message.reasoning = true;
    message.streaming = true;
    message.revision = 1;
    let mut model = EditorAiModel {
        conversation_id: "one".into(),
        busy: true,
        messages: vec![
            message,
            EditorAiMessage::new("answer", EditorAiRole::Assistant, "正文回答保持独立。"),
        ],
        ..Default::default()
    };
    let mut profile = crate::EditorWorkbenchProfile::default();
    let available = crate::editor::workbench::layout::dock_bounds_for_size(1200.0, 900.0).height;
    profile.layout.scene_ratio =
        1.0 - (444.0 + crate::core::dock::DOCK_SPLIT_GAP / 2.0) / available;
    let mut workbench = EditorWorkbench::new_with_profile(1200.0, 900.0, profile);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    assert!(workbench.activate_panel_tab("ai_assistant"));
    workbench.set_ai_model(model.clone());
    let mut runtime = UiRuntime::new(workbench);
    let mut render = UIRenderContext::new_headless(1200, 900, crate::Theme::light());
    runtime.render(&mut render);
    assert!(
        root(&mut runtime).read_state(|state| state
            .ai_transcript
            .workbench
            .collapsed_reasoning
            .is_empty())
    );
    assert!(root(&mut runtime).read_state(|state| {
        state
            .ai_transcript
            .markdown_hits
            .iter()
            .any(|hit| hit.message_id == "thinking")
    }));
    assert!(root(&mut runtime).read_state(|state| {
        state
            .ai_transcript
            .markdown_hits
            .iter()
            .any(|hit| hit.message_id == "answer")
    }));
    let title = root(&mut runtime)
        .read_state(|state| card_title::title(&render, state, layout::CardKind::Message(0)).0);
    assert!(title.contains(&t("editor.ai_role_reasoning")));
    assert!(title.contains(&t("editor.ai_phase_generating")));
    let outcome = toggle(&mut runtime);
    assert!(outcome.consumed && outcome.redraw_requested);
    runtime.render(&mut render);
    let old_count = root(&mut runtime)
        .read_state(|state| state.ai_transcript.cache["m:thinking"].stats().reflow_count);
    assert!(!root(&mut runtime).read_state(|state| {
        state
            .ai_transcript
            .markdown_hits
            .iter()
            .any(|hit| hit.message_id == "thinking")
    }));
    model.messages[0]
        .text
        .push_str(&"\n\n公开实时追加，不制造或改写思考。".repeat(80));
    model.messages[0].revision = 2;
    root(&mut runtime).set_ai_model(model.clone());
    runtime.render(&mut render);
    assert_eq!(
        root(&mut runtime)
            .read_state(|state| state.ai_transcript.cache["m:thinking"].stats().reflow_count),
        old_count
    );
    let collapsed_max = root(&mut runtime).read_state(|state| state.ai_transcript.max_offset);
    let outcome = toggle(&mut runtime);
    assert!(outcome.consumed && outcome.redraw_requested);
    runtime.render(&mut render);
    assert!(root(&mut runtime).read_state(|state| state.ai_transcript.max_offset) > collapsed_max);
    assert!(
        root(&mut runtime)
            .read_state(|state| state.ai_transcript.cache["m:thinking"].stats().reflow_count)
            > old_count
    );
    assert!(root(&mut runtime).read_state(|state| {
        state
            .ai_transcript
            .markdown_hits
            .iter()
            .any(|hit| hit.message_id == "thinking")
    }));
    assert_eq!(
        root(&mut runtime).read_state(|state| state.ai_model.messages[0].text.clone()),
        model.messages[0].text
    );
    assert_eq!(
        root(&mut runtime).read_state(|state| state.ai_model.messages[1].text.clone()),
        "正文回答保持独立。"
    );
    let copy = root(&mut runtime)
        .read_state(|state| {
            state.ai_transcript.hits.iter().find_map(|hit| {
                matches!(&hit.action,AiPanelAction::Copy(id) if id=="thinking").then_some(hit.rect)
            })
        })
        .unwrap();
    let point = Point::new(copy.x + 10.0, copy.y + 10.0);
    let outcome = runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert!(outcome.clipboard_commands.iter().any(|command|matches!(command,crate::core::ClipboardCommand::Write(text) if text==&model.messages[0].text)));
    toggle(&mut runtime);
    runtime.render(&mut render);
    assert!(root(&mut runtime).read_state(|state| {
        state
            .ai_transcript
            .workbench
            .collapsed_reasoning
            .contains("thinking")
    }));
    model.conversation_id = "two".into();
    model.messages[0].streaming = false;
    model.messages[0].revision = 3;
    root(&mut runtime).set_ai_model(model);
    runtime.render(&mut render);
    assert!(
        root(&mut runtime).read_state(|state| state
            .ai_transcript
            .workbench
            .collapsed_reasoning
            .is_empty())
    );
    assert!(
        root(&mut runtime).take_host_commands().is_empty(),
        "折叠和复制不得执行工具或产生批准"
    );
}
