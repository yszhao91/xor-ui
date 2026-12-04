//! popup：复用原类型和状态，保留原执行顺序。
use super::*;

impl Cascader {
    pub(super) fn clear_popup_transients(&mut self) {
        self.hovered_target = None;
        self.pressed_target = None;
    }

    pub(super) fn open_popup(&mut self, ctx: &mut EventCtx) -> bool {
        let bounds = self.overlay_bounds();
        if self
            .overlay
            .open(ctx, &mut self.is_open, bounds, self.config.disabled)
            == OverlayTransition::Opened
        {
            self.sync_active_path_from_selection();
            self.hovered_target = self.initial_hover_target();
            self.state = CascaderState::Focus;
            true
        } else {
            false
        }
    }

    pub(super) fn close_popup(&mut self, ctx: &mut EventCtx, state: CascaderState) -> bool {
        if self.overlay.close(ctx, &mut self.is_open) == OverlayTransition::Closed {
            self.clear_popup_transients();
            self.state = state;
            true
        } else {
            false
        }
    }

    pub(super) fn toggle_popup(&mut self, ctx: &mut EventCtx) -> bool {
        let bounds = self.overlay_bounds();
        match self
            .overlay
            .toggle(ctx, &mut self.is_open, bounds, self.config.disabled)
        {
            OverlayTransition::Opened => {
                self.sync_active_path_from_selection();
                self.hovered_target = self.initial_hover_target();
                self.state = CascaderState::Focus;
                true
            }
            OverlayTransition::Closed => {
                self.clear_popup_transients();
                self.state = CascaderState::Hover;
                true
            }
            OverlayTransition::None => false,
        }
    }

    pub(super) fn synchronize_overlay(&mut self, ctx: &EventCtx) -> bool {
        if self.overlay.synchronize(ctx, &mut self.is_open) == OverlayTransition::Closed {
            self.clear_popup_transients();
            self.state = CascaderState::Normal;
            true
        } else {
            false
        }
    }

    pub(super) fn activate_option(
        &mut self,
        ctx: &mut EventCtx,
        level: usize,
        index: usize,
    ) -> bool {
        let path = self.option_path_for(level, index);
        let Some(option) = self.option_at_path(&path[..path.len().saturating_sub(1)], index) else {
            return false;
        };
        if option.disabled {
            return false;
        }
        let has_children = !option.is_leaf();
        self.active_path.truncate(level);
        self.active_path.push(index);
        self.hovered_target = Some(CascaderTarget::Option { level, index });

        if has_children && !self.config.change_on_select {
            self.state = CascaderState::Focus;
            return true;
        }

        self.selected_path = path;
        self.changed_values = Some(self.values());
        if !has_children {
            self.close_popup(ctx, CascaderState::Focus);
        }
        self.state = CascaderState::Focus;
        true
    }

    pub(super) fn activate_target(&mut self, ctx: &mut EventCtx, target: CascaderTarget) -> bool {
        if self.config.disabled {
            return false;
        }
        match target {
            CascaderTarget::Control => self.toggle_popup(ctx),
            CascaderTarget::Clear => {
                self.clear_selection();
                self.overlay.close(ctx, &mut self.is_open);
                self.state = CascaderState::Hover;
                true
            }
            CascaderTarget::Option { level, index } => self.activate_option(ctx, level, index),
        }
    }
}
