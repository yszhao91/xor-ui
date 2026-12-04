//! 正文选择只消费正文指针，输入框继续拥有自己的选区、IME与快捷键。
use super::*;
use crate::editor::workbench::state::ai::AiTextSelection;
impl EditorWorkbench {
    pub(in crate::editor::workbench) fn handle_ai_selection(
        &self,
        ctx: &mut EventCtx,
        event: &UiEvent,
        panel: Rect,
    ) -> bool {
        // 原只读正文组件同时接收菜单、平台 Copy 和键盘动作。
        if self.with_state(|state| Component::handle_event(&mut state.ai_transcript, ctx, event))
            == EventPropagation::Stop
        {
            return true;
        }
        if event.is_primary_pointer_event(PointerPhase::Down) {
            self.with_state(|state| state.ai_transcript.suppress_selection_click = false);
        }
        if event.is_primary_pointer_event(PointerPhase::Click)
            && self.read_state(|state| state.ai_transcript.suppress_selection_click)
        {
            self.with_state(|state| state.ai_transcript.suppress_selection_click = false);
            return true;
        }
        let Some(point) = self.transform.event_point_to_local(event) else {
            return false;
        };
        if event.is_primary_pointer_event(PointerPhase::Down)
            && panels::ai::input_rect(panel).contains(point)
        {
            self.with_state(|state| state.ai_transcript.selection = None);
            return false;
        }
        if !panels::ai::transcript::rect(panel).contains(point) {
            return false;
        }
        let hit = self.read_state(|state| {
            if state
                .ai_transcript
                .hits
                .iter()
                .any(|hit| hit.rect.contains(point))
            {
                return None;
            }
            state.ai_transcript.markdown_hits.iter().find_map(|hit| {
                if !hit.viewport.contains(point) {
                    return None;
                }
                let layout = state.ai_transcript.cache.get(&hit.cache_key)?.layout()?;
                if layout.code_copy_target(point, hit.origin).is_some() {
                    return None;
                }
                layout
                    .selection_offset(point, hit.origin)
                    .map(|offset| (hit.cache_key.clone(), offset))
            })
        });
        let Some((cache_key, offset)) = hit else {
            return false;
        };
        if event.is_pointer_event(PointerPhase::Move) {
            ctx.set_cursor(crate::core::CursorIcon::Text);
            return true;
        }
        if !event.is_primary_pointer_event(PointerPhase::Down) {
            return false;
        }
        self.with_state(|state| {
            let anchor = if event.pointer_modifiers().shift {
                state
                    .ai_transcript
                    .selection
                    .as_ref()
                    .filter(|selection| selection.cache_key == cache_key)
                    .map_or(offset, |selection| selection.range.anchor)
            } else {
                offset
            };
            state.ai_transcript.selection = Some(AiTextSelection {
                cache_key,
                range: crate::data_display::MarkdownSelection {
                    anchor,
                    cursor: offset,
                },
                dragging: true,
            });
        });
        let target = self.read_state(|state| state.ai_transcript.edit_target_id());
        ctx.request_focus(target);
        ctx.capture_pointer(target);
        ctx.set_cursor(crate::core::CursorIcon::Text);
        true
    }
}
