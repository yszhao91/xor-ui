//! 正文选区统一先于 Dock 与全局快捷键，日志和 AI 仍持有各自的视图选区。
use super::*;
impl EditorWorkbench {
    pub(super) fn dispatch_transcript_selection(
        &self,
        ctx: &mut crate::EventCtx,
        event: &UiEvent,
    ) -> bool {
        if self.dispatch_output_log_selection(ctx, event) {
            return true;
        }
        (ctx.captured_pointer() == Some(self.read_state(|s| s.ai_transcript.edit_target_id()))
            || ctx.has_focus(self.read_state(|s| s.ai_transcript.edit_target_id())))
            && self.read_state(|s| s.ai_transcript.selection.is_some())
            && self
                .ai_panel_rect()
                .is_some_and(|panel| self.handle_ai_selection(ctx, event, panel))
    }
}
