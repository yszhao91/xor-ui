//! 通用命令面板按原职责拆分，沿同一业务状态。
use super::*;

impl CommandPalette {
    pub(super) fn dispatch_palette_event(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if !self.open {
            return EventPropagation::Continue;
        }
        if let UiEvent::Text(value) = event {
            self.query.push_str(&value.text);
            self.active_result = 0;
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        if event.is_key_down(KeyCode::Escape) {
            self.close();
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        if event.is_key_down(KeyCode::Backspace) {
            self.query.pop();
            self.active_result = 0;
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        if event.is_key_down(KeyCode::Space) {
            self.query.push(' ');
            self.active_result = 0;
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        if event.is_key_down(KeyCode::Down) {
            self.move_active(1);
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        if event.is_key_down(KeyCode::Up) {
            self.move_active(-1);
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        if event.is_key_down(KeyCode::Home) {
            self.active_result = 0;
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        if event.is_key_down(KeyCode::End) {
            self.active_result = self.matching_indices().len().saturating_sub(1);
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        if event.is_key_down(KeyCode::Enter) {
            self.invoke_active();
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        let Some(point) = self.transform.event_point_to_local(event) else {
            return EventPropagation::Continue;
        };
        if !self.panel_rect().contains(point) {
            if event.is_primary_pointer_event(PointerPhase::Click) {
                self.close();
                ctx.request_redraw();
                return EventPropagation::Stop;
            }
            return EventPropagation::Continue;
        }
        if event.pointer_phase() == Some(PointerPhase::Move) {
            if let Some(result) = self.result_at(point) {
                self.active_result = result;
                ctx.request_redraw();
            }
            return EventPropagation::Stop;
        }
        if event.is_primary_pointer_event(PointerPhase::Click) {
            if let Some(result) = self.result_at(point) {
                self.active_result = result;
                self.invoke_active();
            }
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        EventPropagation::Continue
    }
}
