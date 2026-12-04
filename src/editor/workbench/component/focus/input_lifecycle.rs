//! 只补原Inspector/工具输入迁出后的真实生命周期，既有AI/Log所有权门保持原样。
use super::*;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn dispatch_runtime_input_lifecycle(
        &self,
        ctx: &mut crate::EventCtx,
        event: &UiEvent,
    ) -> bool {
        if !ctx.is_runtime_focus_lifecycle(event) {
            return false;
        }
        self.with_state(|state| {
            if state
                .selected_inspector_mut()
                .dispatch_runtime_input_lifecycle(ctx, event)
            {
                return true;
            }
            for session in state.tool_panel_sessions.values_mut() {
                if session.dispatch_runtime_input_lifecycle(
                    ctx,
                    event,
                    &mut state.tool_panel_requests,
                ) {
                    return true;
                }
            }
            false
        })
    }
}
