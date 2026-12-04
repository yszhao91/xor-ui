//! 原颜色指针及键盘路由。
use super::*;
impl ColorPicker {
    pub(super) fn handle_picker_event(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let runtime_closed = self.synchronize_overlay(ctx);
        if self.config.disabled {
            self.state = ColorPickerState::Disabled;
            self.is_open = false;
            self.hovered_target = None;
            self.pressed_target = None;
            return EventPropagation::Continue;
        }

        if self.is_open && event.is_key_down(KeyCode::Escape) {
            self.finish(ctx, false);
            return EventPropagation::Stop;
        }
        if self.is_open
            && event.is_key_down(KeyCode::Enter)
            && !matches!(self.hovered_target, Some(ColorPickerTarget::Swatch(_)))
        {
            self.finish(ctx, true);
            return EventPropagation::Stop;
        }
        if self.drag.is_some() && event.is_primary_pointer_event(PointerPhase::Up) {
            self.drag = None;
            ctx.release_pointer(self.overlay.owner());
            return EventPropagation::Stop;
        }
        if event.is_pointer_event(PointerPhase::Move)
            && let Some(target) = self.drag
        {
            if let Some(p) = self.transform.event_point_to_local(event) {
                self.update_spectrum(target, p, ctx);
            }
            return EventPropagation::Stop;
        }
        if self.handle_fields(ctx, event) {
            return EventPropagation::Stop;
        }

        match event.pointer_phase() {
            Some(PointerPhase::Move) => {
                let Some(point) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };
                self.hovered_target = self.target_at(point);
                self.state = if self.control_bounds().contains(point) {
                    ColorPickerState::Hover
                } else if self.is_open {
                    ColorPickerState::Focus
                } else {
                    ColorPickerState::Normal
                };
                if self.local_bounds().contains(point) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            Some(PointerPhase::Down) if event.is_primary_pointer_event(PointerPhase::Down) => {
                let Some(point) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };
                self.pressed_target = self.target_at(point);
                if let Some(
                    target @ (ColorPickerTarget::SaturationValue
                    | ColorPickerTarget::Hue
                    | ColorPickerTarget::Alpha),
                ) = self.pressed_target
                {
                    self.drag = Some(target);
                    ctx.capture_pointer(self.overlay.owner());
                    self.update_spectrum(target, point, ctx);
                    return EventPropagation::Stop;
                }
                if self.local_bounds().contains(point) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            Some(PointerPhase::Up) if event.is_primary_pointer_event(PointerPhase::Up) => {
                self.pressed_target = None;
                EventPropagation::Continue
            }
            Some(PointerPhase::Click) if event.is_primary_pointer_event(PointerPhase::Click) => {
                let Some(point) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };
                let inside_before_close = self.control_bounds().contains(point)
                    || (self.is_open && self.popup_bounds().contains(point));
                if !inside_before_close {
                    return EventPropagation::Continue;
                }

                if let Some(target) = self.target_at(point) {
                    if matches!(
                        target,
                        ColorPickerTarget::SaturationValue
                            | ColorPickerTarget::Hue
                            | ColorPickerTarget::Alpha
                    ) {
                        self.update_spectrum(target, point, ctx);
                        return EventPropagation::Stop;
                    }
                    self.activate_target(ctx, target);
                    self.hovered_target = Some(target);
                    self.pressed_target = None;
                    return EventPropagation::Stop;
                }
                EventPropagation::Stop
            }
            Some(PointerPhase::Leave) => {
                self.hovered_target = None;
                self.pressed_target = None;
                self.state = if self.is_open {
                    ColorPickerState::Focus
                } else {
                    ColorPickerState::Normal
                };
                EventPropagation::Continue
            }
            _ => match event {
                _ if event.is_key_down(KeyCode::Enter) || event.is_key_down(KeyCode::Space) => {
                    let bounds = self.overlay_bounds();
                    if !self.is_open
                        && self
                            .overlay
                            .open(ctx, &mut self.is_open, bounds, self.config.disabled)
                            == OverlayTransition::Opened
                    {
                        self.original_color = Some(self.config.color);
                        self.result = None;
                        self.state = ColorPickerState::Focus;
                        self.hovered_target = self
                            .selected_swatch
                            .map(ColorPickerTarget::Swatch)
                            .or((!self.config.presets.is_empty())
                                .then_some(ColorPickerTarget::Swatch(0)));
                        return EventPropagation::Stop;
                    }
                    if let Some(target) = self.hovered_target
                        && self.activate_target(ctx, target)
                    {
                        return EventPropagation::Stop;
                    }
                    EventPropagation::Continue
                }
                _ if event.is_key_down(KeyCode::Escape) => {
                    if runtime_closed {
                        EventPropagation::Stop
                    } else {
                        EventPropagation::Continue
                    }
                }
                _ if event.is_key_down(KeyCode::Tab) => EventPropagation::Continue,
                _ if event.is_key_down(KeyCode::Left) => self.move_hovered_swatch(-1),
                _ if event.is_key_down(KeyCode::Right) => self.move_hovered_swatch(1),
                _ if event.is_key_down(KeyCode::Up) => {
                    self.move_hovered_swatch(-(self.swatch_columns() as isize))
                }
                _ if event.is_key_down(KeyCode::Down) => {
                    self.move_hovered_swatch(self.swatch_columns() as isize)
                }
                _ if event.is_key_down(KeyCode::Home) => self.set_hovered_edge(false),
                _ if event.is_key_down(KeyCode::End) => self.set_hovered_edge(true),
                _ => EventPropagation::Continue,
            },
        }
    }
}
