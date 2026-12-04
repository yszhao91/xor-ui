//! 只显示实际计量和阶段，不生成百分比或虚构预计完成时间。
use super::*;
use crate::editor::workbench::EditorAiPhase;
pub(super) fn uses_provider_clock(phase: EditorAiPhase) -> bool {
    matches!(
        phase,
        EditorAiPhase::Connecting
            | EditorAiPhase::WaitingForResponse
            | EditorAiPhase::WaitingForResponseBody
            | EditorAiPhase::ReceivingResponse
            | EditorAiPhase::Thinking
            | EditorAiPhase::Generating
            | EditorAiPhase::ReceivingToolCalls
    )
}
pub(super) fn phase_label(phase: EditorAiPhase) -> String {
    t(match phase {
        EditorAiPhase::Idle => "editor.ai_phase_idle",
        EditorAiPhase::Connecting => "editor.ai_phase_connecting",
        EditorAiPhase::WaitingForResponse => "editor.ai_phase_waiting",
        EditorAiPhase::WaitingForResponseBody => "editor.ai_phase_waiting_body",
        EditorAiPhase::ReceivingResponse => "editor.ai_phase_receiving_response",
        EditorAiPhase::Thinking => "editor.ai_phase_thinking",
        EditorAiPhase::Generating => "editor.ai_phase_generating",
        EditorAiPhase::ReceivingToolCalls => "editor.ai_phase_receiving_tools",
        EditorAiPhase::WaitingForApproval => "editor.ai_phase_approval",
        EditorAiPhase::ExecutingTools => "editor.ai_phase_executing",
        EditorAiPhase::ReviewingTools => "editor.ai_phase_reviewing",
        EditorAiPhase::Completed => "editor.ai_phase_completed",
        EditorAiPhase::Cancelled => "editor.ai_phase_cancelled",
        EditorAiPhase::Failed => "editor.ai_phase_failed",
        EditorAiPhase::Incomplete => "editor.ai_phase_incomplete",
    })
}
