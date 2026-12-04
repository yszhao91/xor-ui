//! 同一发送入口的资格只读派生原会话和Input，绘制/指针/键盘复用。
use super::EditorWorkbenchState;
pub(in crate::editor::workbench) fn can_submit(state: &EditorWorkbenchState) -> bool {
    !state.ai_model.busy
        && !state.ai_model.history_busy
        && !state.ai_input.has_ime_preedit()
        && !state.ai_input.value().trim().is_empty()
}
pub(super) fn can_add_context(state: &EditorWorkbenchState) -> bool {
    !state.ai_model.history_busy && !state.ai_input.has_ime_preedit()
}
