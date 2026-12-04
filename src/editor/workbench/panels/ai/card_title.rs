//! 卡片标题只投影真实角色、流式状态与原审计结果。
use super::*;
pub(super) fn title(
    ctx: &UIRenderContext,
    state: &EditorWorkbenchState,
    kind: layout::CardKind,
) -> (String, Option<String>, [f32; 4]) {
    let colors = editor_colors(&ctx.theme);
    match kind {
        layout::CardKind::Turn(i) => (
            t("editor.ai_role_assistant"),
            Some(turns::key(&state.ai_model, i)),
            colors.accent,
        ),
        layout::CardKind::Message(i) => {
            let message = &state.ai_model.messages[i];
            let role_label = t(
                if message.reasoning && message.role == EditorAiRole::Assistant {
                    "editor.ai_role_reasoning"
                } else {
                    match message.role {
                        EditorAiRole::System => "editor.ai_role_system",
                        EditorAiRole::User => "editor.ai_role_user",
                        EditorAiRole::Assistant => "editor.ai_role_assistant",
                        EditorAiRole::Tool => "editor.ai_role_tool",
                    }
                },
            );
            let status = if message.streaming {
                t("editor.ai_phase_generating")
            } else if message.incomplete {
                t("editor.ai_phase_incomplete")
            } else {
                String::new()
            };
            (
                format!("{role_label} {status}"),
                Some(message.id.clone()),
                colors.accent,
            )
        }
        layout::CardKind::Proposal(i) => {
            let proposal = &state.ai_model.proposals[i];
            (
                format!(
                    "{} · {}",
                    t(if proposal.approved {
                        "editor.ai_approved"
                    } else {
                        "editor.ai_phase_approval"
                    }),
                    proposal.title
                ),
                None,
                if proposal.approved {
                    colors.muted_text
                } else {
                    colors.warning
                },
            )
        }
        layout::CardKind::Tool(i) => {
            let tool = &state.ai_model.tools[i];
            let color = if tool.historical {
                colors.muted_text
            } else {
                match tool.status {
                    EditorAiToolState::Failed => ctx.theme.colors.error,
                    EditorAiToolState::Running => colors.accent,
                    EditorAiToolState::WaitingForApproval => colors.warning,
                    _ => colors.muted_text,
                }
            };
            (
                format!("{} · {}", execution::status(tool), tool.title),
                None,
                color,
            )
        }
        layout::CardKind::Arguments(_) => (t("editor.ai_arguments"), None, colors.muted_text),
        layout::CardKind::Result(i) => (
            t("editor.ai_result"),
            execution::result(&state.ai_model.tools[i], &state.ai_model.messages)
                .map(|m| m.id.clone()),
            colors.muted_text,
        ),
    }
}
