//! 思考折叠只改变派生布局，不修改原消息、生成进度或执行权限。
use super::*;
pub(super) fn is_reasoning(kind: layout::CardKind, state: &EditorWorkbenchState) -> bool {
    matches!(kind,layout::CardKind::Message(index) if state.ai_model.messages[index].reasoning && state.ai_model.messages[index].role==EditorAiRole::Assistant)
}
pub(super) fn is_collapsed(kind: layout::CardKind, state: &EditorWorkbenchState) -> bool {
    if let layout::CardKind::Message(index) = kind {
        is_reasoning(kind, state)
            && state
                .ai_transcript
                .workbench
                .collapsed_reasoning
                .contains(&state.ai_model.messages[index].id)
    } else {
        false
    }
}
pub(super) fn render_header(
    ctx: &mut UIRenderContext,
    rect: Rect,
    state: &mut EditorWorkbenchState,
    kind: layout::CardKind,
) -> f32 {
    if !is_reasoning(kind, state) {
        return 12.0;
    }
    let layout::CardKind::Message(index) = kind else {
        return 12.0;
    };
    let icon = if is_collapsed(kind, state) {
        crate::SemanticIcon::ChevronRight
    } else {
        crate::SemanticIcon::ChevronDown
    };
    ctx.draw_semantic_icon(
        icon,
        crate::Point::new(rect.x + 10.0, rect.y + 9.0),
        14.0,
        editor_colors(&ctx.theme).muted_text,
    );
    let hit = Rect::new(
        rect.x + 6.0,
        rect.y + 4.0,
        (rect.width - 78.0).max(0.0),
        24.0,
    );
    state.ai_transcript.hits.push(AiPanelHit {
        rect: hit,
        action: AiPanelAction::ToggleReasoning(state.ai_model.messages[index].id.clone()),
    });
    32.0
}
