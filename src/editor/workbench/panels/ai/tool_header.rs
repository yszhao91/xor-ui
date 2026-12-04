//! 同一真实调用仅一个摘要/审批头；参数和结果沿原展开状态显示。
use super::*;
fn associated(
    kind: layout::CardKind,
    state: &EditorWorkbenchState,
) -> Option<&crate::EditorAiToolActivity> {
    match kind {
        layout::CardKind::Tool(index) => state.ai_model.tools.get(index),
        layout::CardKind::Proposal(index) => state.ai_model.proposals[index]
            .tool_call_id
            .as_ref()
            .and_then(|id| state.ai_model.tools.iter().find(|tool| &tool.id == id)),
        _ => None,
    }
}
pub(super) fn has_details(kind: layout::CardKind, state: &EditorWorkbenchState) -> bool {
    associated(kind, state).is_some()
}
pub(super) fn render(
    ctx: &mut UIRenderContext,
    rect: Rect,
    state: &mut EditorWorkbenchState,
    kind: layout::CardKind,
) {
    if let Some(tool) = associated(kind, state) {
        let id = tool.id.clone();
        let button = Rect::new(rect.right() - 124.0, rect.y + 4.0, 112.0, 24.0);
        draw_action(
            ctx,
            button,
            &format!(
                "{} {}",
                if state.ai_transcript.workbench.expanded_tools.contains(&id) {
                    "−"
                } else {
                    "+"
                },
                t("editor.ai_details")
            ),
            false,
        );
        state.ai_transcript.hits.push(AiPanelHit {
            rect: button,
            action: AiPanelAction::ExpandTool(id),
        });
    }
}
