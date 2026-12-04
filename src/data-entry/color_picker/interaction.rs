//! 原颜色预设与弹层生命周期、键盘行为。
use super::*;
impl ColorPicker {
    pub(super) fn clear_popup_transients(&mut self) {
        self.hovered_target = None;
        self.pressed_target = None;
    }

    pub(super) fn synchronize_overlay(&mut self, ctx: &EventCtx) -> bool {
        if self.overlay.synchronize(ctx, &mut self.is_open) == OverlayTransition::Closed {
            self.clear_popup_transients();
            self.state = ColorPickerState::Normal;
            self.result.get_or_insert(ColorPickerResult::Cancelled);
            self.restore_original_color();
            true
        } else {
            false
        }
    }

    pub(super) fn activate_target(
        &mut self,
        ctx: &mut EventCtx,
        target: ColorPickerTarget,
    ) -> bool {
        if self.config.disabled {
            return false;
        }
        match target {
            ColorPickerTarget::Control => {
                let bounds = self.overlay_bounds();
                match self
                    .overlay
                    .toggle(ctx, &mut self.is_open, bounds, self.config.disabled)
                {
                    OverlayTransition::Opened => {
                        self.result = None;
                        self.original_color = Some(self.config.color);
                        self.sync_fields(None);
                        self.state = ColorPickerState::Focus;
                        true
                    }
                    OverlayTransition::Closed => {
                        self.result = Some(ColorPickerResult::Cancelled);
                        self.restore_original_color();
                        self.state = ColorPickerState::Hover;
                        true
                    }
                    OverlayTransition::None => false,
                }
            }
            ColorPickerTarget::Swatch(index) => {
                let Some(color) = self.config.presets.get(index).copied() else {
                    return false;
                };
                self.set_color(color);
                self.state = ColorPickerState::Focus;
                true
            }
            ColorPickerTarget::Confirm => {
                self.finish(ctx, true);
                true
            }
            ColorPickerTarget::Cancel => {
                self.finish(ctx, false);
                true
            }
            _ => true,
        }
    }

    pub(super) fn move_hovered_swatch(&mut self, delta: isize) -> EventPropagation {
        if !self.is_open || self.config.presets.is_empty() {
            return EventPropagation::Continue;
        }
        let current = self.hovered_swatch().or(self.selected_swatch).unwrap_or(0) as isize;
        let next = (current + delta).rem_euclid(self.config.presets.len() as isize) as usize;
        self.hovered_target = Some(ColorPickerTarget::Swatch(next));
        EventPropagation::Stop
    }

    pub(super) fn set_hovered_edge(&mut self, end: bool) -> EventPropagation {
        if !self.is_open || self.config.presets.is_empty() {
            return EventPropagation::Continue;
        }
        let index = if end {
            self.config.presets.len() - 1
        } else {
            0
        };
        self.hovered_target = Some(ColorPickerTarget::Swatch(index));
        EventPropagation::Stop
    }
}
