//! popover_interaction：复用原类型和状态，保留原执行顺序。
use super::*;

impl Popover {
    pub(super) fn handle_pointer_move(
        &mut self,
        ctx: &mut EventCtx,
        point: Point,
    ) -> EventPropagation {
        self.trigger_hovered = self.trigger_rect().contains(point);
        if self.config.trigger == PopoverTrigger::Hover {
            if self.trigger_hovered {
                self.open_popup(ctx);
            } else if !self.is_inside_interactive_area(point) {
                self.close_popup(ctx);
            }
        }

        if self.trigger_hovered || self.open {
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }

    pub(super) fn handle_pointer_click(
        &mut self,
        ctx: &mut EventCtx,
        point: Point,
    ) -> EventPropagation {
        if self.trigger_rect().contains(point) {
            self.trigger_pressed = true;
            match self.config.trigger {
                PopoverTrigger::Click => {
                    self.toggle_popup(ctx);
                }
                PopoverTrigger::Hover => {
                    self.open_popup(ctx);
                }
                PopoverTrigger::Focus | PopoverTrigger::ContextMenu => {}
            }
            return EventPropagation::Stop;
        }

        if self.open && self.popup_rect().contains(point) {
            return EventPropagation::Stop;
        }

        EventPropagation::Continue
    }

    pub(super) fn handle_keyboard_key(
        &mut self,
        ctx: &mut EventCtx,
        key: KeyCode,
        runtime_closed: bool,
    ) -> EventPropagation {
        match key {
            KeyCode::Escape => {
                if runtime_closed {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            KeyCode::Tab => EventPropagation::Continue,
            KeyCode::Enter if self.config.trigger == PopoverTrigger::Click => {
                self.toggle_popup(ctx);
                EventPropagation::Stop
            }
            _ => EventPropagation::Continue,
        }
    }

    pub(super) fn open_popup(&mut self, ctx: &mut EventCtx) -> OverlayTransition {
        let disabled = !self.has_popup_content();
        let bounds = self.overlay_bounds();
        self.overlay.open(ctx, &mut self.open, bounds, disabled)
    }

    pub(super) fn close_popup(&mut self, ctx: &mut EventCtx) -> OverlayTransition {
        let outcome = self.overlay.close(ctx, &mut self.open);
        if outcome == OverlayTransition::Closed {
            self.trigger_pressed = false;
        }
        outcome
    }

    pub(super) fn toggle_popup(&mut self, ctx: &mut EventCtx) -> OverlayTransition {
        let disabled = !self.has_popup_content();
        let bounds = self.overlay_bounds();
        let outcome = self.overlay.toggle(ctx, &mut self.open, bounds, disabled);
        if outcome == OverlayTransition::Closed {
            self.trigger_pressed = false;
        }
        outcome
    }

    pub(super) fn synchronize_overlay(&mut self, ctx: &EventCtx) -> bool {
        if self.overlay.synchronize(ctx, &mut self.open) == OverlayTransition::Closed {
            self.trigger_pressed = false;
            true
        } else {
            false
        }
    }
}
