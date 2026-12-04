//! 下拉触发规则；打开后的级联、滚动、方向键、禁用项均交由同一菜单实现。
use super::*;

impl Dropdown {
    pub(super) fn handle_dropdown_event(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        self.sync_popup();
        self.popup.reconcile_runtime_state(ctx);
        self.focused = ctx.has_focus(self.component_id);
        match event {
            UiEvent::Focus(focus) if focus.target_id == self.component_id.to_string() => {
                self.focused = true;
                ctx.request_redraw();
            }
            UiEvent::Blur(blur) if blur.target_id == self.component_id.to_string() => {
                self.focused = false;
                ctx.request_redraw();
            }
            _ => {}
        }
        let in_trigger = self
            .transform
            .event_point_to_local(event)
            .is_some_and(|point| self.trigger_rect().contains(point));
        if event.is_pointer_event(PointerPhase::Move) {
            let changed = self.trigger_hovered != in_trigger;
            self.trigger_hovered = in_trigger;
            if changed {
                ctx.request_redraw();
            }
            if self.config.trigger == DropdownTrigger::Hover {
                if in_trigger {
                    self.open_popup();
                    self.popup.reconcile_runtime_state(ctx);
                    ctx.request_redraw();
                    return EventPropagation::Stop;
                }
                if self.is_open()
                    && !event
                        .pointer_position()
                        .is_some_and(|point| self.popup.interaction_contains_world_point(point))
                {
                    self.close_popup(ctx);
                    return EventPropagation::Continue;
                }
            }
        }
        if event.is_pointer_event(PointerPhase::Leave) {
            self.trigger_hovered = false;
            if self.config.trigger == DropdownTrigger::Hover {
                self.close_popup(ctx);
            }
        }
        if in_trigger && !self.items.is_empty() {
            if event.is_primary_pointer_event(PointerPhase::Down) {
                ctx.request_focus(self.component_id);
                self.focused = true;
                ctx.request_redraw();
                return EventPropagation::Stop;
            }
            let primary = event.is_primary_pointer_event(PointerPhase::Click)
                && self.config.trigger != DropdownTrigger::ContextMenu;
            let secondary = self.config.trigger == DropdownTrigger::ContextMenu
                && (event.is_pointer_button_event(PointerPhase::Down, PointerButton::Right)
                    || event.is_pointer_button_event(PointerPhase::Click, PointerButton::Right));
            if primary || secondary {
                ctx.request_focus(self.component_id);
                self.focused = true;
                if primary && self.is_open() && self.config.trigger == DropdownTrigger::Click {
                    self.close_popup(ctx);
                } else {
                    self.open_popup();
                    self.popup.reconcile_runtime_state(ctx);
                    ctx.request_redraw();
                }
                return EventPropagation::Stop;
            }
        }
        if !self.is_open()
            && ctx.has_focus(self.component_id)
            && (event.is_key_down(KeyCode::Enter)
                || event.is_key_down(KeyCode::Space)
                || event.is_key_down(KeyCode::Down))
            && !self.items.is_empty()
        {
            self.open_popup();
            self.popup.reconcile_runtime_state(ctx);
            Component::handle_event(&mut self.popup, ctx, &UiEvent::key_down(KeyCode::Home));
            return EventPropagation::Stop;
        }
        let result = Component::handle_event(&mut self.popup, ctx, event);
        if let Some(key) = self.popup.clicked_key() {
            self.selected_key = Some(key.to_string());
        }
        result
    }
}
