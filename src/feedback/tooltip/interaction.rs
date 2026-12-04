//! 原四种触发与统一弹层生命周期交互。
use super::*;

impl Tooltip {
    pub(super) fn is_inside_interactive_area(&self, point: Point) -> bool {
        self.trigger_rect().contains(point) || (self.open && self.tooltip_rect().contains(point))
    }

    pub(super) fn matches_focus_target(&self, focus: &FocusEvent) -> bool {
        self.config.id.is_empty() || self.config.id == focus.target_id
    }

    pub(super) fn set_hover_from_point(&mut self, point: Point) {
        self.trigger_hovered = self.trigger_rect().contains(point);
    }

    pub(super) fn open_popup(&mut self, ctx: &mut EventCtx) -> OverlayTransition {
        let bounds = self.overlay_bounds();
        self.overlay
            .open(ctx, &mut self.open, bounds, self.config.title.is_empty())
    }

    pub(super) fn close_popup(&mut self, ctx: &mut EventCtx) -> OverlayTransition {
        let outcome = self.overlay.close(ctx, &mut self.open);
        if outcome == OverlayTransition::Closed {
            self.trigger_pressed = false;
        }
        outcome
    }

    pub(super) fn toggle_popup(&mut self, ctx: &mut EventCtx) -> OverlayTransition {
        let bounds = self.overlay_bounds();
        let outcome =
            self.overlay
                .toggle(ctx, &mut self.open, bounds, self.config.title.is_empty());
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

    pub(super) fn handle_pointer_move(
        &mut self,
        ctx: &mut EventCtx,
        point: Point,
    ) -> EventPropagation {
        self.set_hover_from_point(point);
        if self.config.trigger == TooltipTrigger::Hover {
            if self.trigger_rect().contains(point) {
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
                TooltipTrigger::Click => {
                    self.toggle_popup(ctx);
                }
                TooltipTrigger::Hover => {
                    self.open_popup(ctx);
                }
                TooltipTrigger::Focus | TooltipTrigger::ContextMenu => {}
            }
            return EventPropagation::Stop;
        }

        if self.open && self.tooltip_rect().contains(point) {
            return EventPropagation::Stop;
        }

        EventPropagation::Continue
    }

    pub(super) fn handle_keyboard_key(
        &mut self,
        key: KeyCode,
        runtime_closed: bool,
    ) -> EventPropagation {
        match key {
            KeyCode::Escape => {
                if runtime_closed {
                    return EventPropagation::Stop;
                }
            }
            KeyCode::Tab => {}
            _ => {}
        }
        EventPropagation::Continue
    }
}
