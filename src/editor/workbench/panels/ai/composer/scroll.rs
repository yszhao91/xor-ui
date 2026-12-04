//! 浮层滚动条使用原workbench捕获；拖条和翻页不会选候选或提交文本。
use super::*;
impl EditorWorkbench {
    pub(super) fn cancel_ai_completion_scroll(&self, ctx: &mut EventCtx) {
        self.with_state(|s| {
            s.ai_completion_press.cancel_owned(self.component_id);
            s.ai_composer.drag = None;
            s.ai_composer.suppress_click = false;
        });
        ctx.release_pointer(self.component_id);
    }
    pub(super) fn handle_ai_completion_scroll(&self, ctx: &mut EventCtx, event: &UiEvent) -> bool {
        if let UiEvent::Keyboard(key) = event
            && key.is_down()
            && key.key == KeyCode::Escape
        {
            self.cancel_ai_completion_scroll(ctx);
            return false;
        }
        if let Some((start_y, start_offset)) = self.read_state(|s| s.ai_composer.drag) {
            if event.is_primary_pointer_event(PointerPhase::Up) {
                self.with_state(|s| s.ai_composer.drag = None);
                ctx.release_pointer(self.component_id);
                ctx.request_redraw();
                return true;
            }
            if event.is_pointer_event(PointerPhase::Move)
                && let Some(point) = self.transform.event_point_to_local(event)
            {
                self.with_state(|s| {
                    if let Some(metrics) = geometry::scrollbar(&s.ai_composer) {
                        let pixels = metrics.offset_after_drag(start_offset, point.y - start_y);
                        let max = s
                            .ai_composer
                            .candidates
                            .len()
                            .saturating_sub(s.ai_composer.row_capacity);
                        s.ai_composer.scroll_row =
                            ((pixels / geometry::ROW).round() as usize).min(max);
                        s.ai_composer.selected = s.ai_composer.scroll_row;
                    }
                });
                ctx.set_cursor(crate::core::CursorIcon::Pointer);
                ctx.request_redraw();
                return true;
            }
        }
        if event.is_primary_pointer_event(PointerPhase::Click)
            && self.with_state(|s| std::mem::take(&mut s.ai_composer.suppress_click))
        {
            return true;
        }
        if event.is_primary_pointer_event(PointerPhase::Down) {
            self.with_state(|s| s.ai_composer.suppress_click = false);
            if let Some(point) = self.transform.event_point_to_local(event) {
                let captured = self.with_state(|s| {
                    let metrics = geometry::scrollbar(&s.ai_composer)?;
                    if !metrics.track.contains(point) {
                        return None;
                    }
                    s.ai_composer.suppress_click = true;
                    if metrics.thumb.contains(point) {
                        s.ai_composer.drag =
                            Some((point.y, s.ai_composer.scroll_row as f32 * geometry::ROW));
                        Some(true)
                    } else {
                        let max = s
                            .ai_composer
                            .candidates
                            .len()
                            .saturating_sub(s.ai_composer.row_capacity);
                        let offset = if point.y < metrics.thumb.y {
                            s.ai_composer
                                .scroll_row
                                .saturating_sub(s.ai_composer.row_capacity)
                        } else {
                            (s.ai_composer.scroll_row + s.ai_composer.row_capacity).min(max)
                        };
                        s.ai_composer.scroll_row = offset;
                        s.ai_composer.selected = offset;
                        Some(false)
                    }
                });
                if let Some(capture) = captured {
                    ctx.request_focus(self.read_state(|s| s.ai_input.id()));
                    if capture {
                        ctx.capture_pointer(self.component_id);
                    }
                    ctx.set_cursor(crate::core::CursorIcon::Pointer);
                    ctx.request_redraw();
                    return true;
                }
            }
        }
        false
    }
}
