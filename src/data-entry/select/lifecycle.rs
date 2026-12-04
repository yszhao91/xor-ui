//! 原Select的lifecycle职责；沿用唯一选择与弹层状态。
use super::*;

impl Select {
    pub(super) fn initialize_popup_cursor(&mut self) {
        self.popup_scroll_row = 0;
        self.hovered_index = self
            .selected_indices
            .iter()
            .copied()
            .find(|index| {
                self.config
                    .options
                    .get(*index)
                    .is_some_and(|option| !option.disabled)
            })
            .or_else(|| self.first_enabled_visible_index());
        self.ensure_hover_visible();
    }

    pub(super) fn close_popup(&mut self, ctx: &mut EventCtx) -> bool {
        let closed = self.overlay.close(ctx, &mut self.is_open) == OverlayTransition::Closed;
        self.hovered_index = None;
        self.state = SelectState::Normal;
        closed
    }

    pub(super) fn open_popup(&mut self, ctx: &mut EventCtx) -> bool {
        self.overlay.set_owner(self.component_id);
        let bounds = self.overlay_bounds();
        if self
            .overlay
            .open(ctx, &mut self.is_open, bounds, self.config.disabled)
            == OverlayTransition::Opened
        {
            self.state = SelectState::Focus;
            self.initialize_popup_cursor();
            true
        } else {
            false
        }
    }

    pub(super) fn toggle_popup(&mut self, ctx: &mut EventCtx) -> bool {
        self.overlay.set_owner(self.component_id);
        let bounds = self.overlay_bounds();
        match self
            .overlay
            .toggle(ctx, &mut self.is_open, bounds, self.config.disabled)
        {
            OverlayTransition::Opened => {
                self.state = SelectState::Focus;
                self.initialize_popup_cursor();
                true
            }
            OverlayTransition::Closed => {
                self.hovered_index = None;
                self.state = SelectState::Hover;
                true
            }
            OverlayTransition::None => false,
        }
    }

    pub(super) fn synchronize_overlay(&mut self, ctx: &EventCtx) -> bool {
        if self.overlay.synchronize(ctx, &mut self.is_open) == OverlayTransition::Closed {
            self.hovered_index = None;
            self.state = SelectState::Normal;
            true
        } else {
            false
        }
    }
}
