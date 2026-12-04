//! 工具参数、原结果与审批分开呈现；结果只引用宿主原Tool消息全文。
use super::*;
use crate::editor::workbench::{EditorAiMessage, EditorAiToolActivity, EditorAiToolState};
pub(super) fn result<'a>(
    tool: &EditorAiToolActivity,
    messages: &'a [EditorAiMessage],
) -> Option<&'a EditorAiMessage> {
    tool.result_message_id
        .as_ref()
        .and_then(|id| messages.iter().find(|message| &message.id == id))
}
pub(super) fn status(tool: &EditorAiToolActivity) -> String {
    if tool.historical
        && matches!(
            tool.status,
            EditorAiToolState::Queued
                | EditorAiToolState::WaitingForApproval
                | EditorAiToolState::Running
        )
    {
        return t("editor.ai_history_incomplete");
    }
    t(match tool.status {
        EditorAiToolState::Queued => "editor.ai_tool_queued",
        EditorAiToolState::WaitingForApproval => "editor.ai_phase_approval",
        EditorAiToolState::Running => "editor.ai_tool_running",
        EditorAiToolState::Succeeded => "editor.ai_tool_succeeded",
        EditorAiToolState::Failed => "editor.ai_phase_failed",
        EditorAiToolState::Rejected => "editor.ai_tool_rejected",
    })
}
pub(super) fn summary(tool: &EditorAiToolActivity) -> String {
    format!("{} · {}", status(tool), tool.title)
}
pub(super) fn risk_label(risk: &str) -> String {
    let key = match risk {
        "read_only" | "ReadOnly" => "editor.ai_risk_read",
        "reversible_write" | "ReversibleWrite" => "editor.ai_risk_reversible",
        "external_write" | "ExternalWrite" => "editor.ai_risk_external",
        "destructive" | "Destructive" => "editor.ai_risk_destructive",
        "credentialed" | "Credentialed" => "editor.ai_risk_credentials",
        _ => return risk.to_string(),
    };
    t(key)
}
