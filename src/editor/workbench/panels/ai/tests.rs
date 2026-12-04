//! 原 UiRuntime 中验收 AI 批准命中与正文滚动，不模拟模型或领域写入。
use super::*;
use crate::core::{Point, UiEvent, UiRuntime, WheelEvent, WheelType};
use crate::editor::workbench::{
    EditorAiMessage, EditorAiModel, EditorAiProposal, EditorAiRole, EditorWorkbench,
};

#[test]
fn ai_proposal_with_long_history_keeps_actual_approval_hit_and_scroll_capture() {
    let mut workbench = EditorWorkbench::new(1200.0, 760.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    assert!(workbench.activate_panel_tab("ai_assistant"));
    workbench.set_ai_model(EditorAiModel {
        messages: (0..8)
            .map(|index| {
                EditorAiMessage::new(
                    format!("m{index}"),
                    EditorAiRole::Assistant,
                    "这是一段需要换行的实际消息正文。".repeat(20),
                )
            })
            .collect(),
        proposals: (0..6)
            .map(|index| EditorAiProposal {
                id: format!("p{index}"),
                title: "创建对象".into(),
                summary: "通过原 Operation 执行".into(),
                risk: "ReversibleWrite".into(),
                approved: false,
                tool_call_id: None,
            })
            .collect(),
        ..Default::default()
    });
    // 标签可与其它面板共用Dock节点，只从真实活动标签获取几何，不能使用节点ID猜测。
    let panel = workbench
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find_map(|(key, bounds)| {
            (key == "ai_assistant").then(|| EditorWorkbench::dock_content_rect(bounds))
        })
        .expect("AI标签已在真实Dock树中激活");
    let mut runtime = UiRuntime::new(workbench);
    let mut ctx = UIRenderContext::new_headless(1200, 760, crate::Theme::light());
    runtime.render(&mut ctx);
    let bounds = transcript::rect(panel);
    runtime.dispatch_event(&UiEvent::Wheel(WheelEvent {
        modifiers: Default::default(),
        delta_x: 0.0,
        delta_y: 1.0,
        wheel_type: WheelType::Line,
        position: Point::new(bounds.x + 20.0, bounds.y + 4.0),
    }));
    let (thumb, before) = {
        let workbench = runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<EditorWorkbench>()
            .unwrap();
        workbench.read_state(|state| {
            assert!(state.ai_transcript.offset_from_bottom > 0.0);
            (
                transcript::scrollbar(state, bounds).unwrap().thumb,
                state.ai_transcript.offset_from_bottom,
            )
        })
    };
    let start = Point::new(thumb.x + 2.0, thumb.y + 2.0);
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(start))
            .pointer_capture
            .is_some()
    );
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(start.x, start.y - 20.0)));
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_up(start))
            .pointer_capture
            .is_none()
    );
    let workbench = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    assert!(workbench.read_state(|state| state.ai_transcript.offset_from_bottom) > before);
    runtime.dispatch_event(&UiEvent::Wheel(WheelEvent {
        modifiers: Default::default(),
        delta_x: 0.0,
        delta_y: -100.0,
        wheel_type: WheelType::Page,
        position: Point::new(bounds.x + 10.0, bounds.y + 4.0),
    }));
    runtime.render(&mut ctx);
    let approval = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap()
        .read_state(|state| {
            state
                .ai_transcript
                .hits
                .iter()
                .find_map(|hit| match &hit.action {
                    crate::editor::workbench::state::ai::AiPanelAction::Approve(id)
                        if id == "p5" =>
                    {
                        Some(hit.rect)
                    }
                    _ => None,
                })
                .expect("第六个实际批准卡应可滚动命中，不能take(2)")
        });
    let approval_point = Point::new(approval.x + 5.0, approval.y + 5.0);
    runtime.dispatch_event(&UiEvent::pointer_down(approval_point));
    runtime.dispatch_event(&UiEvent::pointer_up(approval_point));
    runtime.dispatch_event(&UiEvent::pointer_click(approval_point));
    let workbench = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    let commands = workbench.take_host_commands();
    let command = commands
        .iter()
        .find(|command| command.key == "ai/approve")
        .unwrap();
    assert!(command.payload.as_deref().unwrap().contains("p5"));
}

#[test]
fn ai_compact_242px_real_dock_preserves_transcript_and_last_approval() {
    let mut profile = crate::EditorWorkbenchProfile::default();
    // 产品实际底部高度为242px；通过原比例保留这棵个人Dock树，不由AI扩展停靠区。
    let available = crate::editor::workbench::layout::dock_bounds_for_size(1200.0, 760.0).height;
    profile.layout.scene_ratio =
        1.0 - (242.0 + crate::core::dock::DOCK_SPLIT_GAP / 2.0) / available;
    let mut workbench = EditorWorkbench::new_with_profile(1200.0, 760.0, profile);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    assert!(workbench.activate_panel_tab("ai_assistant"));
    let dock_rect = workbench
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find_map(|(key, rect)| (key == "ai_assistant").then_some(rect))
        .unwrap();
    assert!((dock_rect.height - 242.0).abs() < 0.01);
    let panel = EditorWorkbench::dock_content_rect(dock_rect);
    let bounds = transcript::rect(panel);
    assert!(
        bounds.height >= 64.0,
        "原默认矮面板仍应能显示短卡和完整审批按钮"
    );
    assert!(input_rect(panel).height >= 44.0, "两行20px正文加4px边距");
    assert!(send_rect(panel).width <= 88.0);
    assert!(geometry::stop_rect(panel).width <= 88.0);
    let hint = geometry::hint_rect(panel, true);
    assert!(hint.right() <= geometry::stop_rect(panel).x);
    workbench.set_ai_model(EditorAiModel {
        messages: vec![EditorAiMessage::new(
            "history",
            EditorAiRole::Assistant,
            "实际历史消息。".repeat(300),
        )],
        proposals: (0..6)
            .map(|index| EditorAiProposal {
                id: format!("compact-{index}"),
                title: "创建对象".into(),
                summary: "通过原Operation执行".into(),
                risk: "ReversibleWrite".into(),
                approved: false,
                tool_call_id: None,
            })
            .collect(),
        ..Default::default()
    });
    let mut runtime = UiRuntime::new(workbench);
    let mut render = UIRenderContext::new_headless(1200, 760, crate::Theme::light());
    runtime.render(&mut render);
    let inside = Point::new(bounds.x + 12.0, bounds.y + 8.0);
    runtime.dispatch_event(&UiEvent::Wheel(WheelEvent {
        modifiers: Default::default(),
        delta_x: 0.0,
        delta_y: 100.0,
        wheel_type: WheelType::Page,
        position: inside,
    }));
    runtime.dispatch_event(&UiEvent::Wheel(WheelEvent {
        modifiers: Default::default(),
        delta_x: 0.0,
        delta_y: -100.0,
        wheel_type: WheelType::Page,
        position: inside,
    }));
    runtime.render(&mut render);
    let workbench = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    let approval = workbench.read_state(|state| {
        state
            .ai_transcript
            .hits
            .iter()
            .find_map(|hit| match &hit.action {
                crate::editor::workbench::state::ai::AiPanelAction::Approve(id)
                    if id == "compact-5" =>
                {
                    Some(hit.rect)
                }
                _ => None,
            })
            .expect("末卡审批可通过真实滚动到达")
    });
    assert!(approval.y >= bounds.y && approval.bottom() <= bounds.bottom());
    let point = Point::new(
        approval.x + approval.width / 2.0,
        approval.y + approval.height / 2.0,
    );
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    let workbench = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    let command = workbench
        .take_host_commands()
        .into_iter()
        .find(|c| c.key == "ai/approve")
        .unwrap();
    let payload: serde_json::Value =
        serde_json::from_str(command.payload.as_deref().unwrap()).unwrap();
    assert_eq!(payload["proposal_id"], "compact-5");
}
