//! 原UiRuntime验收大面板的真实正文和角色几何。

use super::*;
use crate::core::component::Component;
use crate::core::{UiRuntime, transform::Transform2D};
use crate::editor::workbench::{EditorAiMessage, EditorAiModel, EditorWorkbench};

#[test]
fn large_real_dock_keeps_compact_status_and_role_specific_readable_cards() {
    let mut profile = crate::EditorWorkbenchProfile::default();
    let available = crate::editor::workbench::layout::dock_bounds_for_size(1920.0, 1000.0).height;
    profile.layout.scene_ratio =
        1.0 - (444.0 + crate::core::dock::DOCK_SPLIT_GAP / 2.0) / available;
    let mut workbench = EditorWorkbench::new_with_profile(1920.0, 1000.0, profile);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    assert!(workbench.activate_panel_tab("ai_assistant"));
    workbench.set_ai_model(EditorAiModel {
        messages: [
            EditorAiRole::User,
            EditorAiRole::Assistant,
            EditorAiRole::System,
            EditorAiRole::Tool,
        ]
        .into_iter()
        .enumerate()
        .map(|(index, role)| {
            EditorAiMessage::new(
                index.to_string(),
                role,
                "实际角色正文，保留原作者完整消息。".repeat(5),
            )
        })
        .collect(),
        ..Default::default()
    });
    let panel = workbench.ai_panel_rect().unwrap();
    let expected = 444.0 - crate::core::dock::DOCK_TAB_BAR_HEIGHT - 8.0;
    assert!((panel.height - expected).abs() < 0.01);
    let bounds = rect(panel);
    assert_eq!(geometry::header_height(panel), 36.0);
    assert!(bounds.height > 190.0, "大面板应将空间优先留给正文");
    let mut runtime = UiRuntime::new(workbench);
    let mut render = UIRenderContext::new_headless(1920, 1000, crate::Theme::light());
    runtime.render(&mut render);
    let workbench = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    let cards = workbench.with_state(|state| prepare(&render, bounds, state));
    let user = &cards[0];
    let assistant = &cards[1];
    assert!(user.width <= 640.0 && user.x > 0.0);
    assert!((user.x + user.width - (bounds.width - 12.0)).abs() < 0.01);
    assert!(assistant.width <= 840.0 && assistant.x == 0.0);
    assert!(cards[2].width <= 720.0);
    assert!(
        cards[3].width <= 760.0,
        "既有无索引Tool消息在同一时间线可读"
    );
    workbench.read_state(|state| {
        assert!(!state.ai_input.config.placeholder.is_empty());
        assert!(geometry::input_rect(panel).height >= 44.0);
        assert_eq!(state.ai_model.messages.len(), 4);
    });
}

#[test]
fn same_call_approval_is_single_card_then_original_tool_and_result_expand() {
    let mut workbench = EditorWorkbench::new(1200.0, 760.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    assert!(workbench.activate_panel_tab("ai_assistant"));
    let result = "完整原工具结果";
    let mut model = EditorAiModel {
        messages: vec![EditorAiMessage::new("result", EditorAiRole::Tool, result)],
        proposals: vec![crate::EditorAiProposal {
            id: "proposal".into(),
            title: "修改对象".into(),
            summary: "真实修改计划".into(),
            risk: "reversible_write".into(),
            approved: false,
            tool_call_id: Some("call".into()),
        }],
        tools: vec![crate::EditorAiToolActivity {
            id: "call".into(),
            title: "修改对象".into(),
            detail: "原审计摘要".into(),
            status: crate::EditorAiToolState::WaitingForApproval,
            arguments: "{\"entity\":\"real\"}".into(),
            result_message_id: Some("result".into()),
            risk: "reversible_write".into(),
            before_revision: None,
            after_revision: None,
            historical: false,
        }],
        ..Default::default()
    };
    workbench.set_ai_model(model.clone());
    let render = UIRenderContext::new_headless(1200, 760, crate::Theme::light());
    let bounds = rect(workbench.ai_panel_rect().unwrap());
    let cards = workbench.with_state(|state| prepare(&render, bounds, state));
    assert_eq!(cards.len(), 1);
    assert!(matches!(cards[0].kind, CardKind::Proposal(0)));
    model.proposals[0].approved = true;
    model.tools[0].status = crate::EditorAiToolState::Succeeded;
    workbench.set_ai_model(model);
    workbench.with_state(|state| {
        state
            .ai_transcript
            .workbench
            .expanded_tools
            .insert("call".into());
    });
    let cards = workbench.with_state(|state| prepare(&render, bounds, state));
    assert_eq!(cards.len(), 3);
    assert!(matches!(cards[0].kind, CardKind::Tool(0)));
    assert!(matches!(cards[1].kind, CardKind::Arguments(0)));
    assert!(matches!(cards[2].kind, CardKind::Result(0)));
    workbench
        .read_state(|state| assert_eq!(body(cards[2].kind, &state.ai_model).0.as_ref(), result));
}

#[test]
fn actual_turn_anchors_keep_tool_order_single_approval_and_legacy_results_in_one_timeline() {
    let mut anchor = EditorAiMessage::new("round-one", EditorAiRole::Assistant, "");
    anchor.tool_call_ids = vec!["first".into(), "second".into()];
    let mut next = EditorAiMessage::new("round-two", EditorAiRole::Assistant, "");
    next.tool_call_ids = vec!["pending".into()];
    let model = EditorAiModel {
        messages: vec![
            EditorAiMessage::new("question", EditorAiRole::User, "请检查场景"),
            anchor,
            EditorAiMessage::new("first-result", EditorAiRole::Tool, "第一调用原文"),
            EditorAiMessage::new("answer", EditorAiRole::Assistant, "检查完成"),
            EditorAiMessage::new("follow-up", EditorAiRole::User, "继续修改"),
            next,
            EditorAiMessage::new("old-result", EditorAiRole::Tool, "旧历史原文"),
            EditorAiMessage::new("final", EditorAiRole::Assistant, "等待授权"),
        ],
        tools: vec![
            crate::EditorAiToolActivity {
                id: "pending".into(),
                status: crate::EditorAiToolState::WaitingForApproval,
                ..Default::default()
            },
            crate::EditorAiToolActivity {
                id: "second".into(),
                status: crate::EditorAiToolState::Failed,
                ..Default::default()
            },
            crate::EditorAiToolActivity {
                id: "first".into(),
                status: crate::EditorAiToolState::Succeeded,
                result_message_id: Some("first-result".into()),
                ..Default::default()
            },
            crate::EditorAiToolActivity {
                id: "old".into(),
                status: crate::EditorAiToolState::Succeeded,
                result_message_id: Some("old-result".into()),
                historical: true,
                ..Default::default()
            },
            crate::EditorAiToolActivity {
                id: "unlocated".into(),
                status: crate::EditorAiToolState::Succeeded,
                historical: true,
                ..Default::default()
            },
        ],
        proposals: vec![crate::EditorAiProposal {
            id: "permission".into(),
            title: "修改场景".into(),
            summary: "原计划".into(),
            risk: "reversible_write".into(),
            approved: false,
            tool_call_id: Some("pending".into()),
        }],
        ..Default::default()
    };
    let mut workbench = EditorWorkbench::new(1200.0, 900.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    workbench.activate_panel_tab("ai_assistant");
    workbench.set_ai_model(model);
    let bounds = rect(workbench.ai_panel_rect().unwrap());
    let mut runtime = UiRuntime::new(workbench);
    let mut render = UIRenderContext::new_headless(1200, 900, crate::Theme::light());
    runtime.render(&mut render);
    let workbench = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    let cards = workbench.with_state(|state| prepare(&render, bounds, state));
    assert_eq!(
        cards
            .iter()
            .map(|card| card.key.as_str())
            .collect::<Vec<_>>(),
        vec![
            "m:question",
            "turn:question",
            "m:follow-up",
            "turn:follow-up",
            "p:permission",
            "t:unlocated"
        ],
        "工具必须跟随真实调用锚点，旧记录按结果位置保全，不能被搬到另一个页面"
    );
    assert!(
        cards
            .windows(2)
            .all(|pair| pair[0].y + pair[0].height < pair[1].y)
    );
    workbench.read_state(|state| {
        assert!(!state.ai_transcript.cache.contains_key("m:round-one"));
        assert!(!state.ai_transcript.cache.contains_key("m:round-two"));
        assert!(!state.ai_transcript.cache.contains_key("m:first-result"));
        assert!(!state.ai_transcript.cache.contains_key("m:old-result"));
        assert_eq!(
            execution::status(&state.ai_model.tools[1]),
            t("editor.ai_phase_failed")
        );
        assert_eq!(
            execution::status(&state.ai_model.tools[2]),
            t("editor.ai_tool_succeeded")
        );
    });
}
