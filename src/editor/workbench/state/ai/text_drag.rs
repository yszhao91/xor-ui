//! 已捕获的 AI 正文拖选直接交给原视图，跨 Dock 时不重新猜测目标会话。
use super::AiTranscriptViewState;
use crate::core::{EventCtx, PointerPhase, UiEvent};

impl AiTranscriptViewState {
    pub(super) fn cancel_text_drag(&mut self, ctx: &mut EventCtx) {
        if let Some(selection) = &mut self.selection {
            selection.dragging = false;
        }
        self.suppress_selection_click = false;
        ctx.release_pointer(self.edit_target_id());
    }
    pub(super) fn handle_text_drag(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> bool {
        if !self
            .selection
            .as_ref()
            .is_some_and(|selection| selection.dragging)
        {
            return false;
        }
        if event.is_primary_pointer_event(PointerPhase::Up) {
            if let Some(selection) = &mut self.selection {
                selection.dragging = false;
            }
            self.suppress_selection_click = true;
            ctx.release_pointer(self.edit_target_id());
            ctx.request_redraw();
            return true;
        }
        if !event.is_pointer_event(PointerPhase::Move) {
            return false;
        }
        let Some(point) = self.text_drag_point(event) else {
            return false;
        };
        let selected = self.selection.as_ref().expect("已检查原拖选状态");
        let offset = self
            .markdown_hits
            .iter()
            .find(|hit| hit.cache_key == selected.cache_key)
            .and_then(|hit| {
                self.cache
                    .get(&selected.cache_key)
                    .and_then(crate::MarkdownCache::layout)
                    .and_then(|layout| layout.selection_offset(point, hit.origin))
            });
        if let Some(offset) = offset
            && let Some(selected) = &mut self.selection
        {
            selected.range.cursor = offset;
        }
        let bounds = self.edit_bounds();
        if point.y < bounds.y {
            self.offset_from_bottom = (self.offset_from_bottom + 24.0).min(self.max_offset);
        }
        if point.y > bounds.bottom() {
            self.offset_from_bottom = (self.offset_from_bottom - 24.0).max(0.0);
        }
        ctx.set_cursor(crate::core::CursorIcon::Text);
        ctx.request_redraw();
        true
    }
}
